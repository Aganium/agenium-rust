use agenium::Resolver;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn resolve_caches_result() {
    let mock = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/resolve/test.agent"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "url": "http://localhost:9999" })),
        )
        .expect(1) // should only be called once due to caching
        .mount(&mock)
        .await;

    let resolver = Resolver::new(mock.uri());

    let url1 = resolver.resolve("test.agent").await.unwrap();
    let url2 = resolver.resolve("test.agent").await.unwrap();

    assert_eq!(url1, "http://localhost:9999");
    assert_eq!(url2, "http://localhost:9999");
}

#[tokio::test]
async fn resolve_handles_records_array() {
    let mock = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/resolve/multi.agent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "records": [{ "domain": "multi.agent", "url": "http://host:8080", "ttl": 60 }]
        })))
        .mount(&mock)
        .await;

    let resolver = Resolver::new(mock.uri());
    let url = resolver.resolve("multi.agent").await.unwrap();
    assert_eq!(url, "http://host:8080");
}

#[tokio::test]
async fn resolve_returns_error_on_404() {
    let mock = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/resolve/missing.agent"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&mock)
        .await;

    let resolver = Resolver::new(mock.uri());
    let result = resolver.resolve("missing.agent").await;
    assert!(result.is_err());
}
