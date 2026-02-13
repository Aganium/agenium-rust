use std::time::{Duration, Instant};

use dashmap::DashMap;

use crate::error::{AgeniumError, Result};
use crate::types::DnsResponse;

/// Default DNS server endpoint.
pub const DEFAULT_DNS_SERVER: &str = "https://dns.agenium.net";

/// A cached DNS entry.
#[derive(Debug, Clone)]
struct CacheEntry {
    url: String,
    expires: Instant,
}

/// DNS resolver with TTL-based caching.
#[derive(Debug)]
pub struct Resolver {
    dns_server: String,
    cache: DashMap<String, CacheEntry>,
    default_ttl: Duration,
}

impl Default for Resolver {
    fn default() -> Self {
        Self::new(DEFAULT_DNS_SERVER)
    }
}

impl Resolver {
    /// Create a resolver pointing at the given DNS server URL.
    pub fn new(dns_server: impl Into<String>) -> Self {
        Self {
            dns_server: dns_server.into(),
            cache: DashMap::new(),
            default_ttl: Duration::from_secs(300),
        }
    }

    /// Set the default TTL for cache entries.
    pub fn with_ttl(mut self, ttl: Duration) -> Self {
        self.default_ttl = ttl;
        self
    }

    /// Resolve an agent domain to its HTTP endpoint URL.
    ///
    /// Returns a cached result if available and not expired.
    pub async fn resolve(&self, domain: &str) -> Result<String> {
        // Check cache first.
        if let Some(entry) = self.cache.get(domain) {
            if entry.expires > Instant::now() {
                return Ok(entry.url.clone());
            }
        }

        // Query DNS server.
        let url = format!("{}/resolve/{}", self.dns_server.trim_end_matches('/'), domain);

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| AgeniumError::ResolutionFailed {
                domain: domain.to_string(),
                reason: e.to_string(),
            })?;
        let resp = client.get(&url)
            .send()
            .await
            .map_err(|e| AgeniumError::ResolutionFailed {
                domain: domain.to_string(),
                reason: e.to_string(),
            })?;

        if !resp.status().is_success() {
            return Err(AgeniumError::ResolutionFailed {
                domain: domain.to_string(),
                reason: format!("HTTP {}", resp.status()),
            });
        }

        let dns: DnsResponse =
            resp.json()
                .await
                .map_err(|e| AgeniumError::ResolutionFailed {
                    domain: domain.to_string(),
                    reason: e.to_string(),
                })?;

        // Extract endpoint URL from response (flat or records array).
        let (endpoint, ttl) = if let Some(url) = dns.url {
            (url, self.default_ttl)
        } else if let Some(rec) = dns.records.first() {
            let ttl = if rec.ttl > 0 {
                Duration::from_secs(rec.ttl)
            } else {
                self.default_ttl
            };
            (rec.url.clone(), ttl)
        } else {
            return Err(AgeniumError::ResolutionFailed {
                domain: domain.to_string(),
                reason: "empty DNS response".into(),
            });
        };

        // Cache it.
        self.cache.insert(
            domain.to_string(),
            CacheEntry {
                url: endpoint.clone(),
                expires: Instant::now() + ttl,
            },
        );

        Ok(endpoint)
    }

    /// Clear the entire cache.
    pub fn clear_cache(&self) {
        self.cache.clear();
    }

    /// Evict expired entries.
    pub fn evict_expired(&self) {
        let now = Instant::now();
        self.cache.retain(|_, v| v.expires > now);
    }
}
