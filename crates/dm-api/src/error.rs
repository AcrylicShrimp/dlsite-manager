use reqwest::StatusCode;
use url::Url;

pub type Result<T> = std::result::Result<T, DmApiError>;

#[derive(Debug, thiserror::Error)]
pub enum DmApiError {
    #[error("DLsite did not return a customer ID for the saved session")]
    MissingCustomerId,
    #[error("not authorized")]
    NotAuthorized,
    #[error("Location header not found for {endpoint}")]
    LocationHeaderMissing { endpoint: Url },
    #[error("invalid Location header for {endpoint}: {location}")]
    InvalidLocationHeader {
        endpoint: Url,
        location: String,
        #[source]
        source: url::ParseError,
    },
    #[error("unexpected status {status} from {endpoint}: {body_snippet:?}")]
    UnexpectedStatus {
        endpoint: Url,
        status: StatusCode,
        body_snippet: Option<String>,
    },
    #[error("unexpected API response from {endpoint}")]
    UnexpectedResponse {
        endpoint: Url,
        #[source]
        source: reqwest::Error,
    },
    #[error("unexpected JSON shape from {endpoint} at {path}")]
    UnexpectedJson {
        endpoint: Url,
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("redirect limit exceeded while requesting {endpoint}; limit: {limit}")]
    RedirectLimitExceeded { endpoint: Url, limit: usize },
    #[error("{kind} download page link not found at {page}")]
    DownloadPageLinkNotFound { page: Url, kind: &'static str },
    #[error("download is unavailable for {work_id}: {reason:?}")]
    DownloadUnavailable {
        work_id: crate::WorkId,
        reason: crate::DownloadUnavailableReason,
    },
    #[error("unknown download redirect for {work_id}: {location}")]
    DownloadUnknownRedirect {
        work_id: crate::WorkId,
        location: Url,
    },
    #[error("works batch limit exceeded; detected limit: {limit}")]
    BatchLimitExceeded {
        limit: usize,
        body_snippet: Option<String>,
    },
    #[error("cookie store error: {0}")]
    CookieStore(String),
    #[error("HTTP request failed")]
    Request(#[from] reqwest::Error),
    #[error("URL parse failed")]
    Url(#[from] url::ParseError),
    #[error("JSON operation failed")]
    Json(#[from] serde_json::Error),
}

pub fn request_os_error_code(error: &reqwest::Error) -> Option<i32> {
    let mut current: Option<&(dyn std::error::Error + 'static)> = std::error::Error::source(error);
    for _ in 0..8 {
        let err = current?;
        if let Some(io_err) = err.downcast_ref::<std::io::Error>() {
            if let Some(code) = io_err.raw_os_error() {
                return Some(code);
            }
        }
        current = err.source();
    }
    None
}

pub fn request_error_causes(error: &reqwest::Error) -> Vec<String> {
    let mut causes = Vec::new();
    let mut current: Option<&(dyn std::error::Error + 'static)> = std::error::Error::source(error);
    for _ in 0..8 {
        let Some(err) = current else {
            break;
        };
        let text = err.to_string();
        let trimmed = text.trim();
        if !trimmed.is_empty() && causes.last().map(String::as_str) != Some(trimmed) {
            causes.push(trimmed.to_owned());
        }
        current = err.source();
    }
    causes
}
