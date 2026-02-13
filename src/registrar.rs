use crate::error::{AgeniumError, Result};
use crate::resolver::DEFAULT_DNS_SERVER;

/// Register (or update) an agent domain in the DNS system.
#[derive(Debug)]
pub struct Registrar {
    dns_server: String,
    api_key: String,
}

impl Registrar {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            dns_server: DEFAULT_DNS_SERVER.to_string(),
            api_key: api_key.into(),
        }
    }

    pub fn with_dns_server(mut self, url: impl Into<String>) -> Self {
        self.dns_server = url.into();
        self
    }

    /// Register `domain` pointing to `endpoint`.
    pub async fn register(&self, domain: &str, endpoint: &str) -> Result<()> {
        let url = format!("{}/register", self.dns_server.trim_end_matches('/'));

        let body = serde_json::json!({
            "domain": domain,
            "endpoint": endpoint,
        });

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| AgeniumError::RegistrationFailed(e.to_string()))?;
        let resp = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| AgeniumError::RegistrationFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AgeniumError::RegistrationFailed(format!(
                "HTTP {status}: {text}"
            )));
        }

        Ok(())
    }
}
