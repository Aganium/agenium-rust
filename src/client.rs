use crate::error::{AgeniumError, Result};
use crate::resolver::Resolver;
use crate::types::{Message, ProtocolFrame, Role};

/// Client for sending messages to agents via the agent:// protocol.
#[derive(Debug)]
pub struct AgentClient {
    resolver: Resolver,
    http: reqwest::Client,
    /// The sender identity (e.g. `agent://my-bot.agent`).
    identity: String,
}

impl AgentClient {
    /// Create a new client with the given sender identity.
    ///
    /// ```no_run
    /// let client = agenium::AgentClient::new("agent://caller.agent");
    /// ```
    pub fn new(identity: impl Into<String>) -> Self {
        Self {
            resolver: Resolver::default(),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("failed to build HTTP client"),
            identity: identity.into(),
        }
    }

    /// Use a custom resolver.
    pub fn with_resolver(mut self, resolver: Resolver) -> Self {
        self.resolver = resolver;
        self
    }

    /// Parse `agent://domain/path` into (domain, path).
    fn parse_uri(uri: &str) -> Result<(&str, &str)> {
        let rest = uri
            .strip_prefix("agent://")
            .ok_or_else(|| AgeniumError::InvalidUri(uri.to_string()))?;
        let (domain, path) = rest.split_once('/').unwrap_or((rest, ""));
        Ok((domain, path))
    }

    /// Send a text message to an agent URI and return the response frame.
    pub async fn send(&self, to: &str, text: &str) -> Result<ProtocolFrame> {
        self.send_frame(to, vec![Message {
            role: Role::User,
            content: text.to_string(),
            metadata: None,
        }])
        .await
    }

    /// Send a full frame of messages to an agent URI.
    pub async fn send_frame(&self, to: &str, messages: Vec<Message>) -> Result<ProtocolFrame> {
        let (domain, path) = Self::parse_uri(to)?;

        let base_url = self.resolver.resolve(domain).await?;
        let url = if path.is_empty() {
            format!("{}/agent", base_url.trim_end_matches('/'))
        } else {
            format!("{}/{}", base_url.trim_end_matches('/'), path)
        };

        let frame = ProtocolFrame {
            from: self.identity.clone(),
            to: to.to_string(),
            conversation_id: None,
            messages,
        };

        let resp = self
            .http
            .post(&url)
            .json(&frame)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(AgeniumError::Http(format!("HTTP {status}: {body}")));
        }

        let response_frame: ProtocolFrame = resp.json().await?;
        Ok(response_frame)
    }
}
