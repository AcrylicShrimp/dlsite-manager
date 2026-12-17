//! Interactive, isolated login experiment. See docs/designs/2026-12-17.00-webview-login.md.
use cookie_store::{CookieStore, RawCookie};
use dm_api::{
    DlsiteClient, DlsiteClientConfig, DownloadByteRange, SessionSnapshot, SessionStatus, WorkId,
};
use std::{
    io::{self, Read, Write},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use tauri::{webview::NewWindowResponse, Url, WebviewUrl, WebviewWindowBuilder};

const START: &str = "https://www.dlsite.com/home/login/=/skip_register/1";
const HOSTS: [&str; 3] = ["www.dlsite.com", "login.dlsite.com", "play.dlsite.com"];
type Check<T> = Result<T, &'static str>;

fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url
            .host_str()
            .is_some_and(|host| HOSTS.contains(&host) || host == "challenges.cloudflare.com")
}

// WKWebView's URL-specific lookup can miss parent-domain cookies. Read only
// the private window's jar, then restrict domains before constructing a client.
fn snapshot(cookies: Vec<RawCookie<'static>>) -> Check<SessionSnapshot> {
    let mut jar = CookieStore::default();
    for mut cookie in cookies {
        let Some(domain) = cookie.domain() else {
            continue;
        };
        if domain != "dlsite.com" && !HOSTS.contains(&domain) {
            continue;
        }
        if cookie.name().starts_with("cf_") || cookie.name().starts_with("__cf") {
            continue;
        }
        let origin = Url::parse(&format!("https://{domain}/")).map_err(|_| "cookie origin")?;
        // WebView APIs lose host-only metadata. Never expand a host cookie to subdomains.
        if domain != "dlsite.com" {
            cookie.unset_domain();
        }
        cookie.set_secure(true);
        jar.insert_raw(&cookie, &origin)
            .map_err(|_| "cookie conversion")?;
    }
    // Include session-only cookies in memory. Test production persistence separately.
    let cookies_json = serde_json::to_string(&jar.iter_unexpired().collect::<Vec<_>>())
        .map_err(|_| "cookie serialization")?;
    Ok(SessionSnapshot { cookies_json })
}

async fn authorized(session: SessionSnapshot) -> Check<DlsiteClient> {
    let client = DlsiteClient::new(DlsiteClientConfig::default()).map_err(|_| "client")?;
    client
        .import_session(&session)
        .map_err(|_| "session import")?;
    match client.validate_session().await {
        Ok(SessionStatus::Authorized) => Ok(client),
        Ok(SessionStatus::Unauthorized) => Err("unauthorized (401)"),
        Err(dm_api::DmApiError::UnexpectedStatus { status, .. }) if status.as_u16() == 403 => {
            Err("count forbidden (403)")
        }
        Err(_) => Err("count request or response"),
    }
}

fn in_fresh_process(session: SessionSnapshot) -> io::Result<bool> {
    let mut child = Command::new(std::env::current_exe()?)
        .arg("--restore")
        .stdin(Stdio::piped())
        .spawn()?;
    let sent = child
        .stdin
        .take()
        .unwrap()
        .write_all(session.cookies_json.as_bytes());
    let status = child.wait()?;
    sent?;
    Ok(status.success())
}

async fn probe(session: SessionSnapshot, work: Option<WorkId>) -> Check<()> {
    let client = authorized(session).await?;
    println!("PASS session");
    client
        .sales(Default::default())
        .await
        .map_err(|_| "purchases")?;
    println!("PASS purchases");
    let saved = client.export_session().map_err(|_| "export")?;
    let restored = tokio::task::spawn_blocking(move || in_fresh_process(saved))
        .await
        .map_err(|_| "restore task")?
        .map_err(|_| "restore process")?;
    if restored {
        println!("PASS restore");
    } else {
        println!("FAIL restore");
    }

    if let Some(work) = work {
        let plan = client
            .download_plan(&work)
            .await
            .map_err(|_| "download plan")?;
        let file = plan.files.first().ok_or("no download file")?;
        let mut stream = client
            .open_download_stream(&file.stream_request, Some(DownloadByteRange::first_byte()))
            .await
            .map_err(|_| "download request")?;
        if stream.status().as_u16() != 206
            || !stream
                .headers()
                .get("content-range")
                .is_some_and(|v| v.starts_with("bytes 0-0/"))
            || !stream
                .next_chunk()
                .await
                .map_err(|_| "download read")?
                .is_some_and(|b| b.len() == 1)
        {
            return Err("expected a one-byte partial response");
        }
        println!("PASS download");
    } else {
        println!("SKIP download (pass a purchased work ID to enable)");
    }
    if !restored {
        return Err("persistent session");
    }
    Ok(())
}

fn main() {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("--restore") {
        let mut cookies_json = String::new();
        io::stdin().read_to_string(&mut cookies_json).unwrap();
        let result = tauri::async_runtime::block_on(async {
            tokio::time::timeout(
                Duration::from_secs(25),
                authorized(SessionSnapshot { cookies_json }),
            )
            .await
        });
        if !matches!(result, Ok(Ok(_))) {
            std::process::exit(1);
        }
        return;
    }
    let work = arg.map(WorkId::new);
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    // macOS can return zero from the event loop even on handle.exit(1).
    let success = Arc::new(AtomicBool::new(false));
    let result = Arc::clone(&success);
    let app = tauri::Builder::default()
        .setup(move |app| open_login(app, work, result))
        .build(context)
        .expect("WebView startup failed");
    app.run_return(|_, _| {});
    if !success.load(Ordering::Acquire) {
        std::process::exit(1);
    }
}

fn open_login(
    app: &mut tauri::App,
    work: Option<WorkId>,
    success: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    let window =
        WebviewWindowBuilder::new(app, "login-probe", WebviewUrl::External(START.parse()?))
            .title("DLsite login test")
            .incognito(true)
            .on_navigation(allowed)
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .on_download(|_, _| false)
            .build()?;
    let handle = app.handle().clone();
    std::thread::spawn(move || {
        println!(
            "Sign in on DLsite, then press Enter in this terminal. Close the window to cancel."
        );
        let mut line = String::new();
        if !matches!(io::stdin().read_line(&mut line), Ok(1..)) {
            handle.exit(1);
            return;
        }
        let result = tauri::async_runtime::block_on(async {
            let session = snapshot(window.cookies().map_err(|_| "WebView cookies")?)?;
            tokio::time::timeout(Duration::from_secs(90), probe(session, work))
                .await
                .map_err(|_| "timeout")?
        });
        match result {
            Ok(()) => {
                success.store(true, Ordering::Release);
                handle.exit(0);
            }
            Err(stage) => {
                eprintln!("FAIL {stage}");
                handle.exit(1);
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restrict_navigation() {
        assert!(allowed(&START.parse().unwrap()));
        for url in [
            "http://www.dlsite.com",
            "https://login.dlsite.com.example.org",
            "https://www.dlsite.com:9443",
            "https://www.dlsite.com@evil.example",
        ] {
            assert!(!allowed(&url.parse().unwrap()));
        }
    }

    #[test]
    fn filter_and_restore() {
        let session = snapshot(
            [
                "shared=1; Domain=.dlsite.com; Path=/; HttpOnly; Max-Age=600",
                "local=2; Domain=play.dlsite.com; Path=/api",
                "cf_clearance=3; Domain=dlsite.com",
                "__cf_bm=4; Domain=.dlsite.com",
                "foreign=5; Domain=other.example",
                "unknown=6",
            ]
            .into_iter()
            .map(|s| RawCookie::parse(s).unwrap())
            .collect(),
        )
        .unwrap();
        let jar = cookie_store::serde::json::load(session.cookies_json.as_bytes()).unwrap();
        let count = |url: &str| jar.matches(&url.parse().unwrap()).len();
        assert_eq!(count("https://play.dlsite.com/api/v3/content/count"), 2);
        assert_eq!(count("https://play.dlsite.com/"), 1);
        assert_eq!(count("https://sub.play.dlsite.com/api"), 1);
        assert_eq!(count("http://play.dlsite.com/api"), 0);
        assert_eq!(count("https://other.example/"), 0);

        let client = DlsiteClient::new(Default::default()).unwrap();
        client.import_session(&session).unwrap();
        let saved = client.export_session().unwrap();
        let restored = cookie_store::serde::json::load(saved.cookies_json.as_bytes()).unwrap();
        assert_eq!(restored.iter_unexpired().count(), 1);
        assert_eq!(restored.iter_unexpired().next().unwrap().name(), "shared");
    }
}
