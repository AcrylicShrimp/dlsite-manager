use crate::{DlsiteClient, DmApiError, Result, SessionSnapshot, SessionStatus};
use cookie_store::{CookieStore, RawCookie};
use serde_json::Value;
use url::Url;

pub const SIGN_IN_URL: &str = "https://www.dlsite.com/home/login/=/skip_register/1";
const HOSTS: [&str; 3] = ["www.dlsite.com", "login.dlsite.com", "play.dlsite.com"];

pub fn allowed_navigation(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url
            .host_str()
            .is_some_and(|host| HOSTS.contains(&host) || host == "challenges.cloudflare.com")
}

pub fn is_return_page(url: &Url) -> bool {
    allowed_navigation(url)
        && matches!(url.host_str(), Some("www.dlsite.com" | "play.dlsite.com"))
        && url.path() != "/home/login/=/skip_register/1"
}

// WKWebView's URL-specific lookup omits parent-domain cookies. Limit the
// private jar to DLsite and never widen host-scoped cookies to subdomains.
fn snapshot(cookies: Vec<RawCookie<'static>>) -> Result<SessionSnapshot> {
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
        let origin = Url::parse(&format!("https://{domain}/"))?;
        if domain != "dlsite.com" {
            cookie.unset_domain();
        }
        cookie.set_secure(true);
        jar.insert_raw(&cookie, &origin)
            .map_err(|_| DmApiError::CookieStore("invalid browser cookie".into()))?;
    }
    Ok(SessionSnapshot {
        cookies_json: serde_json::to_string(&jar.iter_unexpired().collect::<Vec<_>>())?,
    })
}

pub struct WebSession {
    pub customer_id: String,
    pub snapshot: SessionSnapshot,
}

pub async fn sign_in(cookies: Vec<RawCookie<'static>>) -> Result<Option<WebSession>> {
    let client = DlsiteClient::new(Default::default())?;
    client.import_session(&snapshot(cookies)?)?;
    if client.validate_session().await? == SessionStatus::Unauthorized {
        return Ok(None);
    }
    // Validate the exact persistent subset that future jobs will receive.
    let snapshot = client.export_session()?;
    client.import_session(&snapshot)?;
    let customer_id = client
        .customer_id()
        .await?
        .ok_or(DmApiError::MissingCustomerId)?;
    Ok(Some(WebSession {
        customer_id,
        snapshot,
    }))
}

pub(super) fn customer_id(value: Value) -> Result<Option<String>> {
    if value.as_array().is_some_and(Vec::is_empty)
        || value.as_object().is_some_and(serde_json::Map::is_empty)
    {
        return Ok(None);
    }
    let id = match &value["customer_id"] {
        Value::String(id) if !id.trim().is_empty() && id != "0" => id.clone(),
        Value::Number(n) if n.as_u64().is_some_and(|v| v > 0) => n.to_string(),
        _ => return Err(DmApiError::MissingCustomerId),
    };
    Ok(Some(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn requires_explicit_customer_identity() {
        for v in [json!([]), json!({})] {
            assert_eq!(customer_id(v).unwrap(), None);
        }
        for v in [json!({"customer_id":123}), json!({"customer_id":"123"})] {
            assert_eq!(customer_id(v).unwrap().as_deref(), Some("123"));
        }
        for v in [
            json!({"production_id":5}),
            json!({"admin_id":1}),
            json!({"customer_id":null}),
            json!({"customer_id":0}),
        ] {
            assert!(customer_id(v).is_err());
        }
    }

    #[test]
    fn detects_only_dlsite_return_pages() {
        for url in [
            "https://www.dlsite.com/home/login/finish?code=unused",
            "https://play.dlsite.com/",
        ] {
            assert!(is_return_page(&url.parse().unwrap()));
        }
        for url in [
            SIGN_IN_URL,
            "https://login.dlsite.com/login/two-factor",
            "https://challenges.cloudflare.com/",
            "http://www.dlsite.com/",
        ] {
            assert!(!is_return_page(&url.parse().unwrap()));
        }
    }
    #[test]
    fn restrict_navigation() {
        assert!(allowed_navigation(&SIGN_IN_URL.parse().unwrap()));
        for url in [
            "http://www.dlsite.com",
            "https://login.dlsite.com.example.org",
            "https://www.dlsite.com:9443",
            "https://www.dlsite.com@evil.example",
        ] {
            assert!(!allowed_navigation(&url.parse().unwrap()));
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
