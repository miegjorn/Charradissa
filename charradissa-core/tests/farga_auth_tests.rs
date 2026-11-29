//! Charradissa#61: Farga requests carry `Authorization: Bearer <FARGA_AUTH_TOKEN>` when the env
//! var is set and carry no header otherwise. One test function: it mutates a process-wide env var,
//! so it must not run alongside other tests in this binary.

use charradissa_core::approval::PersistentApprovalQueue;
use charradissa_core::farga::{FargaWriter, HttpFargaWriter};
use charradissa_core::types::ProjectId;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn auth_headers(mock: &MockServer) -> Vec<Option<String>> {
    mock.received_requests().await.unwrap().iter()
        .map(|r| r.headers.get("authorization").map(|v| v.to_str().unwrap().to_string()))
        .collect()
}

async fn call_everything(url: &str) {
    let writer = HttpFargaWriter::new(url.to_string());
    let _ = writer.write_signals(&ProjectId::new("occitan"), vec![]).await; // POST /signals
    let queue = PersistentApprovalQueue::new(url.to_string());
    let _ = queue.get("some-id").await; // GET /kv/approval/{id}
    let _ = queue.list_all().await; // GET /kv/approval
    let _ = queue.approve("some-id").await; // GET then (404) no PUT
}

#[tokio::test]
async fn farga_requests_send_bearer_only_when_token_is_set() {
    let mock = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(&mock)
        .await;

    // Unset, then blank: no Authorization header on any request.
    std::env::remove_var("FARGA_AUTH_TOKEN");
    call_everything(&mock.uri()).await;
    std::env::set_var("FARGA_AUTH_TOKEN", "  \n");
    call_everything(&mock.uri()).await;
    let none = auth_headers(&mock).await;
    assert!(!none.is_empty());
    assert!(none.iter().all(|h| h.is_none()), "no header expected, got {none:?}");

    // Set: every request carries the bearer.
    mock.reset().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(&mock)
        .await;
    std::env::set_var("FARGA_AUTH_TOKEN", " tok-123 ");
    call_everything(&mock.uri()).await;
    let with = auth_headers(&mock).await;
    assert!(with.len() >= 3, "expected several Farga requests, got {with:?}");
    assert!(
        with.iter().all(|h| h.as_deref() == Some("Bearer tok-123")),
        "every request must carry the bearer, got {with:?}"
    );
    std::env::remove_var("FARGA_AUTH_TOKEN");
}
