use thiserror::Error;

/// Errors produced by the agenium SDK.
#[derive(Debug, Error)]
pub enum AgeniumError {
    #[error("DNS resolution failed for `{domain}`: {reason}")]
    ResolutionFailed { domain: String, reason: String },

    #[error("Registration failed: {0}")]
    RegistrationFailed(String),

    #[error("HTTP error: {0}")]
    Http(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid agent URI: {0}")]
    InvalidUri(String),

    #[error("Server error: {0}")]
    Server(String),

    #[cfg(feature = "client")]
    #[error("Request error: {0}")]
    Request(#[from] reqwest::Error),
}

pub type Result<T> = std::result::Result<T, AgeniumError>;
