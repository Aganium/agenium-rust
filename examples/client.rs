use agenium::AgentClient;

#[tokio::main]
async fn main() -> agenium::Result<()> {
    let client = AgentClient::new("agent://my-client.agent");
    let response = client.send("agent://echo.agent", "Hello!").await?;

    for msg in &response.messages {
        println!("[{:?}] {}", msg.role, msg.content);
    }

    Ok(())
}
