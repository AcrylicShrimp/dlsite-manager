//! DNS-over-HTTPS resolution with system DNS fallback.
//!
//! Some networks intercept plain DNS and return block-page addresses for
//! DLsite (issue #54). Browsers avoid this with encrypted DNS, so the app
//! resolves through DoH first and only falls back to the system resolver
//! when DoH is unreachable. DoH endpoints are IP literals, so resolving
//! them never needs DNS itself. When a proxy is configured, reqwest lets
//! the proxy resolve hostnames and this resolver is not consulted.

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

const DOH_QUERY_TIMEOUT: Duration = Duration::from_millis(1500);
const CACHE_TTL: Duration = Duration::from_secs(300);
const DOH_ENDPOINTS: [&str; 2] = ["https://1.1.1.1/dns-query", "https://8.8.8.8/resolve"];

pub struct DohResolver {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, (Instant, Vec<SocketAddr>)>>,
}

/// Shared resolver so the DoH connection and cache are reused app-wide.
pub fn doh_resolver() -> Arc<DohResolver> {
    static RESOLVER: OnceLock<Arc<DohResolver>> = OnceLock::new();
    RESOLVER
        .get_or_init(|| Arc::new(DohResolver::new()))
        .clone()
}

impl DohResolver {
    fn new() -> Self {
        let client = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .connect_timeout(DOH_QUERY_TIMEOUT)
            .timeout(DOH_QUERY_TIMEOUT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn cached(&self, name: &str) -> Option<Vec<SocketAddr>> {
        let cache = self.cache.lock().ok()?;
        let (at, addrs) = cache.get(name)?;
        (at.elapsed() < CACHE_TTL).then(|| addrs.clone())
    }

    fn store(&self, name: &str, addrs: &[SocketAddr]) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(name.to_owned(), (Instant::now(), addrs.to_vec()));
        }
    }

    async fn doh_lookup(&self, name: &str) -> Vec<SocketAddr> {
        for endpoint in DOH_ENDPOINTS {
            let mut addrs = Vec::new();
            for record_type in ["A", "AAAA"] {
                if let Some(found) = self.doh_query(endpoint, name, record_type).await {
                    addrs.extend(found);
                }
            }
            if !addrs.is_empty() {
                return addrs;
            }
        }
        Vec::new()
    }

    async fn doh_query(
        &self,
        endpoint: &str,
        name: &str,
        record_type: &str,
    ) -> Option<Vec<SocketAddr>> {
        let response = self
            .client
            .get(endpoint)
            .query(&[("name", name), ("type", record_type)])
            .header(reqwest::header::ACCEPT, "application/dns-json")
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        let body: serde_json::Value = response.json().await.ok()?;
        Some(parse_doh_answers(&body))
    }
}

fn parse_doh_answers(body: &serde_json::Value) -> Vec<SocketAddr> {
    let Some(answers) = body.get("Answer").and_then(|value| value.as_array()) else {
        return Vec::new();
    };
    answers
        .iter()
        .filter(|answer| matches!(answer.get("type").and_then(|t| t.as_u64()), Some(1 | 28)))
        .filter_map(|answer| answer.get("data")?.as_str()?.parse::<IpAddr>().ok())
        .map(|ip| SocketAddr::new(ip, 0))
        .collect()
}

impl Resolve for DohResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let resolver = doh_resolver();
        Box::pin(async move {
            let host = name.as_str().to_owned();
            if let Some(addrs) = resolver.cached(&host) {
                let addrs: Addrs = Box::new(addrs.into_iter());
                return Ok(addrs);
            }
            let doh_addrs = resolver.doh_lookup(&host).await;
            if !doh_addrs.is_empty() {
                tracing::info!(
                    target: "dm_diagnostic",
                    phase = "dns",
                    kind = "doh",
                    count = doh_addrs.len(),
                    "resolved via DNS-over-HTTPS"
                );
                resolver.store(&host, &doh_addrs);
                let addrs: Addrs = Box::new(doh_addrs.into_iter());
                return Ok(addrs);
            }
            tracing::info!(
                target: "dm_diagnostic",
                phase = "dns",
                kind = "system-fallback",
                "DoH unavailable, falling back to system DNS"
            );
            let addrs: Vec<SocketAddr> =
                tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            let addrs: Addrs = Box::new(addrs.into_iter());
            Ok(addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_and_aaaa_answers_and_skips_cname() {
        let body = serde_json::json!({
            "Answer": [
                {"name": "play.dlsite.com", "type": 5, "TTL": 300, "data": "alias.example."},
                {"name": "play.dlsite.com", "type": 1, "TTL": 300, "data": "104.18.14.9"},
                {"name": "play.dlsite.com", "type": 28, "TTL": 300, "data": "2606:4700::6812:e09"}
            ]
        });
        let addrs = parse_doh_answers(&body);
        assert_eq!(addrs.len(), 2);
        assert_eq!(addrs[0].ip().to_string(), "104.18.14.9");
        assert_eq!(addrs[1].ip().to_string(), "2606:4700::6812:e09");
    }

    #[tokio::test]
    #[ignore = "live network check"]
    async fn live_doh_resolves_play_dlsite() {
        let resolver = DohResolver::new();
        let addrs = resolver.doh_lookup("play.dlsite.com").await;
        assert!(!addrs.is_empty(), "DoH returned no addresses");
        println!("live DoH addrs: {addrs:?}");
    }

    #[test]
    fn empty_or_missing_answers_yield_no_addrs() {
        assert!(parse_doh_answers(&serde_json::json!({})).is_empty());
        assert!(parse_doh_answers(&serde_json::json!({"Answer": []})).is_empty());
    }
}
