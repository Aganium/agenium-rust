use serde::{Deserialize, Serialize};

/// A message in the agent:// protocol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

/// Message role.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Agent,
    System,
}

/// A protocol frame sent between agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolFrame {
    /// The agent:// URI of the sender.
    pub from: String,
    /// The agent:// URI of the recipient.
    pub to: String,
    /// Conversation/session identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// The messages in this frame.
    pub messages: Vec<Message>,
}

/// DNS record returned by the agent DNS server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    pub domain: String,
    #[serde(alias = "endpoint")]
    pub url: String,
    #[serde(default)]
    pub ttl: u64,
}

/// Response from DNS lookup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsResponse {
    #[serde(default)]
    pub records: Vec<DnsRecord>,
    /// Single-record responses may use a flat shape.
    #[serde(default, alias = "endpoint")]
    pub url: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
}
