//! # agenium
//!
//! Rust SDK for the `agent://` protocol.
//!
//! ## Features
//!
//! - **client** — `AgentClient` for sending messages to agents.
//! - **server** — `AgentServer` (axum-based) for receiving messages.

pub mod bug_reporter;
pub mod card;
pub mod error;
pub mod types;

#[cfg(feature = "client")]
pub mod resolver;

#[cfg(feature = "client")]
pub mod registrar;

#[cfg(feature = "client")]
pub mod client;

#[cfg(feature = "server")]
pub mod server;

// Re-exports for convenience.
pub use card::AgentCard;
pub use error::{AgeniumError, Result};
pub use types::*;

#[cfg(feature = "client")]
pub use client::AgentClient;

#[cfg(feature = "client")]
pub use resolver::Resolver;

#[cfg(feature = "client")]
pub use registrar::Registrar;

#[cfg(feature = "server")]
pub use server::AgentServer;
