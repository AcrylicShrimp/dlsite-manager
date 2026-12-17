use crate::AppState;
use dm_api::web_session::{allowed_navigation, is_return_page, sign_in, WebSession, SIGN_IN_URL};
use dm_library::{LibraryError, Result, WebLogin};
use std::time::Duration;
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tokio::sync::{mpsc, oneshot};

pub(super) struct LoginWindow(pub AppHandle);

// Also runs when a job is cancelled and drops its pending login future.
struct CloseOnDrop(WebviewWindow);
impl Drop for CloseOnDrop {
    fn drop(&mut self) {
        let _ = self.0.destroy();
    }
}

#[async_trait::async_trait]
impl WebLogin for LoginWindow {
    async fn sign_in(&self, label: &str) -> Result<WebSession> {
        let state = self.0.state::<AppState>();
        let _guard = state.login_window.lock().await;
        let main = self
            .0
            .get_webview_window("main")
            .ok_or(LibraryError::Cancelled)?;
        let (notify, mut pages) = mpsc::channel(1);
        let (close, closed) = oneshot::channel();
        let startup = |_| LibraryError::Login("Could not open the DLsite sign-in window.");
        let window = WebviewWindowBuilder::new(
            &self.0,
            "dlsite-login",
            WebviewUrl::External(SIGN_IN_URL.parse().expect("constant DLsite URL")),
        )
        .parent(&main)
        .map_err(startup)?
        .title(format!("DLsite — {label}"))
        .incognito(true)
        .on_navigation(allowed_navigation)
        .on_page_load(move |_, page| {
            if matches!(page.event(), PageLoadEvent::Finished) && is_return_page(page.url()) {
                let _ = notify.try_send(());
            }
        })
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .build()
        .map_err(startup)?;
        let close = std::sync::Mutex::new(Some(close));
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                if let Some(tx) = close.lock().unwrap().take() {
                    let _ = tx.send(());
                }
            }
        });
        let window = CloseOnDrop(window);
        tokio::select! {
            biased;
            _ = closed => Err(LibraryError::Cancelled),
            _ = tokio::time::sleep(Duration::from_secs(600)) => Err(LibraryError::Login("DLsite sign-in timed out. Please try again.")),
            result = wait_for_session(&window.0, &mut pages) => result,
        }
    }
}

async fn wait_for_session(
    window: &WebviewWindow,
    pages: &mut mpsc::Receiver<()>,
) -> Result<WebSession> {
    while pages.recv().await.is_some() {
        for delay in [Duration::from_millis(350), Duration::from_secs(2)] {
            tokio::time::sleep(delay).await;
            let _ = pages.try_recv();
            // WebView2 cookie reads must run outside the event handler.
            let view = window.clone();
            let cookies = tokio::task::spawn_blocking(move || view.cookies())
                .await
                .ok()
                .and_then(|r| r.ok())
                .ok_or(LibraryError::Login("Could not read the DLsite session."))?;
            if let Some(session) = tokio::time::timeout(Duration::from_secs(30), sign_in(cookies))
                .await
                .map_err(|_| LibraryError::Login("DLsite session verification timed out."))??
            {
                return Ok(session);
            }
        }
    }
    Err(LibraryError::Cancelled)
}
