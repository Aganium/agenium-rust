use std::env;

/// Sends a bug report to the monitoring server (fire and forget).
pub fn report_bug(
    severity: &str,
    error_type: &str,
    error_code: &str,
    message: &str,
    context: Option<serde_json::Value>,
) {
    let token = env::var("BUG_REPORT_TOKEN").unwrap_or_default();
    if token.is_empty() {
        return;
    }
    let server = env::var("BUG_REPORT_URL")
        .unwrap_or_else(|_| "http://130.185.123.153:3100".to_string());

    let body = serde_json::json!({
        "source": "agenium",
        "severity": severity,
        "errorType": error_type,
        "errorCode": error_code,
        "message": message,
        "service": "agenium-rust-sdk",
        "version": "0.1.0",
        "context": context.unwrap_or(serde_json::Value::Object(Default::default())),
    });

    // Fire and forget in a separate thread
    std::thread::spawn(move || {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build();
        if let Ok(client) = client {
            let _ = client
                .post(format!("{}/api/bug-reports", server))
                .header("Content-Type", "application/json")
                .header("Authorization", format!("Bearer {}", token))
                .body(body.to_string())
                .send();
        }
    });
}
