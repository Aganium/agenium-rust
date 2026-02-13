use agenium::Registrar;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn register_sends_auth_header() {
    let mock = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/register"))
        .and(header("Authorization", "Bearer dom_testkey123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "ok": true })))
        .expect(1)
        .mount(&mock)
        .await;

    let registrar = Registrar::new("dom_testkey123").with_dns_server(mock.uri());
    registrar
        .register("mybot.agent", "http://localhost:4000")
        .await
        .unwrap();
}

#[tokio::test]
async fn register_returns_error_on_failure() {
    let mock = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/register"))
        .respond_with(ResponseTemplate::new(403).set_body_string("forbidden"))
        .mount(&mock)
        .await;

    let registrar = Registrar::new("bad_key").with_dns_server(mock.uri());
    let result = registrar
        .register("mybot.agent", "http://localhost:4000")
        .await;
    assert!(result.is_err());
}
