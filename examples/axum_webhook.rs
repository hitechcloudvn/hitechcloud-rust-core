//! Minimal axum server verifying webhooks with a custom verifier.
//!
//! `EXAMPLE_WEBHOOK_SECRET=change-me cargo run --example axum_webhook --features axum`
//! then POST a JSON body to http://localhost:8080/webhooks with the header X-Example-Token set to the same value.
//! Product crates (`hitechcloud-<product>-web`) ship real signature verifiers; this one compares a shared token.

use axum::{routing::post, Json, Router};
use hitechcloud_core::axum::{webhook_layer, VerifiedWebhook};
use hitechcloud_core::{find_header, WebhookError, WebhookVerifier};
use serde_json::{json, Value};

struct TokenVerifier {
    token: String,
}

impl WebhookVerifier for TokenVerifier {
    type Event = Value;

    fn verify(&self, payload: &[u8], headers: &[(&str, &str)]) -> Result<Value, WebhookError> {
        if self.token.is_empty() {
            return Err(WebhookError::NotConfigured);
        }
        match find_header(headers, "X-Example-Token") {
            Some(t) if t == self.token => serde_json::from_slice(payload)
                .map_err(|_| WebhookError::invalid("payload is not valid JSON")),
            _ => Err(WebhookError::invalid("token mismatch")),
        }
    }
}

async fn webhook(VerifiedWebhook(event): VerifiedWebhook<TokenVerifier>) -> Json<Value> {
    println!("received {event}");
    Json(json!({ "ok": true }))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let token = std::env::var("EXAMPLE_WEBHOOK_SECRET").unwrap_or_default();
    let app = Router::new()
        .route("/webhooks", post(webhook))
        .layer(webhook_layer(TokenVerifier { token }));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).await
}
