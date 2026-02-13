use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use tokio::net::TcpListener;

use crate::card::AgentCard;
use crate::error::{AgeniumError, Result};
use crate::registrar::Registrar;
use crate::types::ProtocolFrame;

/// Handler function type: receives a frame, returns a frame.
pub type Handler = Arc<
    dyn Fn(ProtocolFrame) -> Pin<Box<dyn Future<Output = Result<ProtocolFrame>> + Send>>
        + Send
        + Sync,
>;

/// Shared server state.
struct AppState {
    card: AgentCard,
    handler: Handler,
}

/// Builder for constructing an [`AgentServer`].
pub struct AgentServerBuilder {
    name: String,
    description: Option<String>,
    api_key: Option<String>,
    dns_server: Option<String>,
    port: u16,
    endpoint: Option<String>,
    handler: Option<Handler>,
    capabilities: Vec<String>,
}

impl AgentServerBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    pub fn dns_server(mut self, url: impl Into<String>) -> Self {
        self.dns_server = Some(url.into());
        self
    }

    pub fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// The public endpoint URL to register in DNS (e.g. `https://my-agent.example.com`).
    pub fn endpoint(mut self, url: impl Into<String>) -> Self {
        self.endpoint = Some(url.into());
        self
    }

    pub fn capability(mut self, cap: impl Into<String>) -> Self {
        self.capabilities.push(cap.into());
        self
    }

    /// Set the handler that processes incoming protocol frames.
    pub fn handler<F, Fut>(mut self, f: F) -> Self
    where
        F: Fn(ProtocolFrame) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<ProtocolFrame>> + Send + 'static,
    {
        self.handler = Some(Arc::new(move |frame| Box::pin(f(frame))));
        self
    }

    /// Build the server. Returns an error if no handler is set.
    pub fn build(self) -> Result<AgentServer> {
        let handler = self
            .handler
            .ok_or_else(|| AgeniumError::Server("handler is required".into()))?;

        let card = AgentCard {
            name: self.name.clone(),
            description: self.description,
            url: self.endpoint.clone(),
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            capabilities: self.capabilities,
            provider: None,
        };

        Ok(AgentServer {
            name: self.name,
            api_key: self.api_key,
            dns_server: self.dns_server,
            port: self.port,
            endpoint: self.endpoint,
            card,
            handler,
        })
    }
}

/// An agent:// protocol HTTP server.
pub struct AgentServer {
    name: String,
    api_key: Option<String>,
    dns_server: Option<String>,
    port: u16,
    endpoint: Option<String>,
    card: AgentCard,
    handler: Handler,
}

impl AgentServer {
    /// Start building a server.
    pub fn builder() -> AgentServerBuilder {
        AgentServerBuilder {
            name: "agent".into(),
            description: None,
            api_key: None,
            dns_server: None,
            port: 3000,
            endpoint: None,
            handler: None,
            capabilities: Vec::new(),
        }
    }

    /// Run the server. Registers with DNS if `api_key` and `endpoint` are set.
    pub async fn run(self) -> Result<()> {
        // Auto-register if credentials provided.
        if let (Some(ref key), Some(ref endpoint)) = (&self.api_key, &self.endpoint) {
            let mut registrar = Registrar::new(key);
            if let Some(ref dns) = self.dns_server {
                registrar = registrar.with_dns_server(dns);
            }
            let domain = format!("{}.agent", self.name);
            tracing::info!("Registering {domain} -> {endpoint}");
            registrar.register(&domain, endpoint).await?;
        }

        let state = Arc::new(AppState {
            card: self.card,
            handler: self.handler,
        });

        let app = Router::new()
            .route("/.well-known/agent.json", get(serve_card))
            .route("/agent", axum::routing::post(handle_frame))
            .with_state(state);

        let addr = SocketAddr::from(([0, 0, 0, 0], self.port));
        tracing::info!("Agent server `{}` listening on {addr}", self.name);

        let listener = TcpListener::bind(addr)
            .await
            .map_err(|e| AgeniumError::Server(e.to_string()))?;

        axum::serve(listener, app)
            .await
            .map_err(|e| AgeniumError::Server(e.to_string()))?;

        Ok(())
    }
}

async fn serve_card(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.card.clone())
}

async fn handle_frame(
    State(state): State<Arc<AppState>>,
    Json(frame): Json<ProtocolFrame>,
) -> impl IntoResponse {
    match (state.handler)(frame).await {
        Ok(resp) => match serde_json::to_value(resp) {
            Ok(val) => (StatusCode::OK, Json(val)).into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))).into_response(),
        },
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}
