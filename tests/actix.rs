#![cfg(feature = "actix")]

mod common;

use actix_web::http::StatusCode;
use actix_web::{test, web, App};
use common::{FakeClient, TestVerifier, BODY};
use hitechcloud_core::actix::{client_data, webhook_data, SharedClient, VerifiedWebhook};
use serde_json::Value;

async fn handle(VerifiedWebhook(event): VerifiedWebhook<TestVerifier>) -> String {
    event["event"].as_str().unwrap_or_default().to_string()
}

async fn client_name(client: SharedClient<FakeClient>) -> &'static str {
    client.name
}

fn error_code(body: &[u8]) -> String {
    let v: Value = serde_json::from_slice(body).unwrap();
    assert_eq!(v["ok"], Value::Bool(false));
    v["error"].as_str().unwrap().to_string()
}

fn request(signature: Option<&str>) -> test::TestRequest {
    let mut req = test::TestRequest::post()
        .uri("/webhook")
        .insert_header(("content-type", "application/json"))
        .set_payload(BODY);
    if let Some(sig) = signature {
        req = req.insert_header(("X-Test-Signature", sig.to_string()));
    }
    req
}

#[actix_web::test]
async fn accepts_valid_delivery() {
    let app = test::init_service(
        App::new()
            .app_data(webhook_data(TestVerifier::new("whsec_test")))
            .route("/webhook", web::post().to(handle)),
    )
    .await;
    let sig = TestVerifier::signature(BODY);
    let resp = test::call_service(&app, request(Some(&sig)).to_request()).await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(test::read_body(resp).await, "test.event");
}

#[actix_web::test]
async fn rejects_bad_signature_with_401_json() {
    let app = test::init_service(
        App::new()
            .app_data(webhook_data(TestVerifier::new("whsec_test")))
            .route("/webhook", web::post().to(handle)),
    )
    .await;
    for req in [request(Some("sig-0")), request(None)] {
        let resp = test::call_service(&app, req.to_request()).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            resp.headers().get("content-type").unwrap(),
            "application/json"
        );
        assert_eq!(
            error_code(&test::read_body(resp).await),
            "invalid_signature"
        );
    }
}

#[actix_web::test]
async fn missing_secret_and_verifier_are_500() {
    let sig = TestVerifier::signature(BODY);
    let app = test::init_service(
        App::new()
            .app_data(webhook_data(TestVerifier::new("")))
            .route("/webhook", web::post().to(handle)),
    )
    .await;
    let resp = test::call_service(&app, request(Some(&sig)).to_request()).await;
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        error_code(&test::read_body(resp).await),
        "webhook_secret_not_configured"
    );

    let app = test::init_service(App::new().route("/webhook", web::post().to(handle))).await;
    let resp = test::call_service(&app, request(Some(&sig)).to_request()).await;
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        error_code(&test::read_body(resp).await),
        "webhook_verifier_missing"
    );
}

#[actix_web::test]
async fn body_limit_is_413() {
    let sig = TestVerifier::signature(BODY);
    let app = test::init_service(
        App::new()
            .app_data(webhook_data(TestVerifier::new("whsec_test")))
            .app_data(web::PayloadConfig::new(8))
            .route("/webhook", web::post().to(handle)),
    )
    .await;
    let resp = test::call_service(&app, request(Some(&sig)).to_request()).await;
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(error_code(&test::read_body(resp).await), "invalid_body");
}

#[actix_web::test]
async fn shared_client() {
    let app = test::init_service(
        App::new()
            .app_data(client_data(FakeClient { name: "fake" }))
            .route("/client", web::post().to(client_name)),
    )
    .await;
    let resp =
        test::call_service(&app, test::TestRequest::post().uri("/client").to_request()).await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(test::read_body(resp).await, "fake");

    let app = test::init_service(App::new().route("/client", web::post().to(client_name))).await;
    let resp =
        test::call_service(&app, test::TestRequest::post().uri("/client").to_request()).await;
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        error_code(&test::read_body(resp).await),
        "client_not_registered"
    );
}
