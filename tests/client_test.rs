use agenium::{AgentClient, Resolver};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn client_send_round_trip() {
    let dns_mock = MockServer::start().await;
    let agent_mock = MockServer::start().await;

    // DNS resolves to agent_mock
    Mock::given(method("GET"))
        .and(path("/resolve/echo.agent"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "url": agent_mock.uri() })),
        )
        .mount(&dns_mock)
        .await;

    // Agent endpoint echoes back
    Mock::given(method("POST"))
        .and(path("/agent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "from": "agent://echo.agent",
            "to": "agent://caller.agent",
            "messages": [{ "role": "agent", "content": "pong" }]
        })))
        .mount(&agent_mock)
        .await;

    let resolver = Resolver::new(dns_mock.uri());
    let client = AgentClient::new("agent://caller.agent").with_resolver(resolver);

    let resp = client.send("agent://echo.agent", "ping").await.unwrap();
    assert_eq!(resp.messages[0].content, "pong");
}

#[tokio::test]
async fn client_rejects_bad_uri() {
    let client = AgentClient::new("agent://me.agent");
    let result = client.send("http://not-agent", "hi").await;
    assert!(result.is_err());
}
