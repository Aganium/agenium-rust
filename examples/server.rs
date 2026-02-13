use agenium::{AgentServer, Message, ProtocolFrame, Role};

#[tokio::main]
async fn main() -> agenium::Result<()> {
    tracing_subscriber::fmt::init();

    let server = AgentServer::builder()
        .name("echo")
        .port(4000)
        .handler(|frame: ProtocolFrame| async move {
            let reply = frame
                .messages
                .last()
                .map(|m| format!("Echo: {}", m.content))
                .unwrap_or_else(|| "No message".into());

            Ok(ProtocolFrame {
                from: frame.to,
                to: frame.from,
                conversation_id: frame.conversation_id,
                messages: vec![Message {
                    role: Role::Agent,
                    content: reply,
                    metadata: None,
                }],
            })
        })
        .build()?;

    server.run().await
}
