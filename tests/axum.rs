#![cfg(feature = "axum")]

mod common;

use axum::body::Body;
use axum::extract::DefaultBodyLimit;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use axum::Router;
use common::{FakeClient, TestVerifier, BODY};
use hitechcloud_core::axum::{client_layer, webhook_layer, SharedClient, VerifiedWebhook};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn handle(VerifiedWebhook(event): VerifiedWebhook<TestVerifier>) -> String {
    event["event"].as_str().unwrap_or_default().to_string()
}

async fn client_name(client: SharedClient<FakeClient>) -> &'static str {
    client.name
}

fn app(secret: &str) -> Router {
    Router::new()
        .route("/webhook", post(handle))
        .layer(webhook_layer(TestVerifier::new(secret)))
}

fn request(body: &str, signature: Option<&str>) -> Request<Body> {
    let mut builder = Request::post("/webhook").header("content-type", "application/json");
    if let Some(sig) = signature {
        builder = builder.header("X-Test-Signature", sig);
    }
    builder.body(Body::from(body.to_string())).unwrap()
}

async fn send(app: Router, req: Request<Body>) -> (StatusCode, String) {
    let response = app.oneshot(req).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn error_code(body: &str) -> String {
    let v: Value = serde_json::from_str(body).unwrap();
    assert_eq!(v["ok"], Value::Bool(false));
    v["error"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn accepts_valid_delivery() {
    let sig = TestVerifier::signature(BODY);
    let (status, body) = send(app("whsec_test"), request(BODY, Some(&sig))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "test.event");
}

#[tokio::test]
async fn rejects_bad_signature_with_401_json() {
    let (status, body) = send(app("whsec_test"), request(BODY, Some("sig-0"))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&body), "invalid_signature");

    let (status, body) = send(app("whsec_test"), request(BODY, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&body), "invalid_signature");
}

#[tokio::test]
async fn missing_secret_is_500() {
    let sig = TestVerifier::signature(BODY);
    let (status, body) = send(app(""), request(BODY, Some(&sig))).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error_code(&body), "webhook_secret_not_configured");
}

#[tokio::test]
async fn missing_verifier_is_500() {
    let app = Router::new().route("/webhook", post(handle));
    let sig = TestVerifier::signature(BODY);
    let (status, body) = send(app, request(BODY, Some(&sig))).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error_code(&body), "webhook_verifier_missing");
}

#[tokio::test]
async fn body_limit_is_413() {
    let app = app("whsec_test").layer(DefaultBodyLimit::max(8));
    let sig = TestVerifier::signature(BODY);
    let (status, body) = send(app, request(BODY, Some(&sig))).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(error_code(&body), "invalid_body");
}

#[tokio::test]
async fn shared_client() {
    let app = Router::new()
        .route("/client", post(client_name))
        .layer(client_layer(FakeClient { name: "fake" }));
    let req = Request::post("/client").body(Body::empty()).unwrap();
    let (status, body) = send(app, req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "fake");

    let app = Router::new().route("/client", post(client_name));
    let req = Request::post("/client").body(Body::empty()).unwrap();
    let (status, body) = send(app, req).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error_code(&body), "client_not_registered");
}
