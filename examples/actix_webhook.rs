//! Minimal actix-web server verifying webhooks with a custom verifier.
//!
//! `EXAMPLE_WEBHOOK_SECRET=change-me cargo run --example actix_webhook --features actix`
//! then POST a JSON body to http://localhost:8080/webhooks with the header X-Example-Token set to the same value.

use actix_web::{web, App, HttpResponse, HttpServer};
use hitechcloud_core::actix::{webhook_data, VerifiedWebhook};
use hitechcloud_core::{find_header, WebhookError, WebhookVerifier};
use serde_json::Value;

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

async fn webhook(VerifiedWebhook(event): VerifiedWebhook<TokenVerifier>) -> HttpResponse {
    println!("received {event}");
    HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let verifier = webhook_data(TokenVerifier {
        token: std::env::var("EXAMPLE_WEBHOOK_SECRET").unwrap_or_default(),
    });
    HttpServer::new(move || {
        App::new()
            .app_data(verifier.clone())
            .route("/webhooks", web::post().to(webhook))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
