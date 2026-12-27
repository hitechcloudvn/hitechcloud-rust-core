//! actix-web 4 integration (feature `actix`).
//!
//! ```
//! use actix_web::{web, App};
//! use hitechcloud_core::actix::{webhook_data, VerifiedWebhook};
//! use hitechcloud_core::{WebhookError, WebhookVerifier};
//!
//! struct JsonVerifier;
//!
//! impl WebhookVerifier for JsonVerifier {
//!     type Event = serde_json::Value;
//!     fn verify(&self, body: &[u8], _headers: &[(&str, &str)]) -> Result<Self::Event, WebhookError> {
//!         serde_json::from_slice(body).map_err(|_| WebhookError::invalid("bad JSON"))
//!     }
//! }
//!
//! async fn handle(VerifiedWebhook(event): VerifiedWebhook<JsonVerifier>) -> String {
//!     event.to_string()
//! }
//!
//! let _app = App::new()
//!     .app_data(webhook_data(JsonVerifier))
//!     .route("/webhooks", web::post().to(handle));
//! ```

use std::future::Future;
use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;

use actix_web::dev::Payload;
use actix_web::http::header::HeaderMap;
use actix_web::http::StatusCode;
use actix_web::{web, FromRequest, HttpRequest, HttpResponse, ResponseError};

use crate::error::{MissingClient, WebhookError};
use crate::webhook::WebhookVerifier;

fn json_response(status: u16, body: serde_json::Value) -> HttpResponse {
    HttpResponse::build(StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR))
        .content_type("application/json")
        .body(body.to_string())
}

impl ResponseError for WebhookError {
    fn status_code(&self) -> StatusCode {
        StatusCode::from_u16(self.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
    }

    fn error_response(&self) -> HttpResponse {
        json_response(self.status(), self.to_json())
    }
}

impl ResponseError for MissingClient {
    fn status_code(&self) -> StatusCode {
        StatusCode::INTERNAL_SERVER_ERROR
    }

    fn error_response(&self) -> HttpResponse {
        json_response(self.status(), self.to_json())
    }
}

/// Header pairs for [`WebhookVerifier::verify`] (values that are not visible ASCII are skipped).
pub fn header_pairs(headers: &HeaderMap) -> Vec<(&str, &str)> {
    headers
        .iter()
        .filter_map(|(k, v)| v.to_str().ok().map(|v| (k.as_str(), v)))
        .collect()
}

/// Application data registering a verifier for [`VerifiedWebhook`]: `App::new().app_data(webhook_data(v))`.
pub fn webhook_data<V: WebhookVerifier>(verifier: V) -> web::Data<V> {
    web::Data::new(verifier)
}

/// Extractor that reads the raw body, verifies it with the registered `V` (`web::Data<V>`) and yields the event.
///
/// Rejections answer JSON: 401 `invalid_signature`, 500 `webhook_secret_not_configured` /
/// `webhook_verifier_missing`, or the framework status (e.g. 413) with `invalid_body`.
/// The body size limit is the `web::PayloadConfig` of the route (256 KiB unless changed).
pub struct VerifiedWebhook<V: WebhookVerifier>(pub V::Event);

impl<V: WebhookVerifier> VerifiedWebhook<V> {
    /// The verified event.
    pub fn into_inner(self) -> V::Event {
        self.0
    }
}

impl<V: WebhookVerifier> Deref for VerifiedWebhook<V> {
    type Target = V::Event;

    fn deref(&self) -> &V::Event {
        &self.0
    }
}

impl<V: WebhookVerifier> std::fmt::Debug for VerifiedWebhook<V>
where
    V::Event: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VerifiedWebhook").field(&self.0).finish()
    }
}

impl<V: WebhookVerifier> FromRequest for VerifiedWebhook<V> {
    type Error = WebhookError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        let verifier = req.app_data::<web::Data<V>>().cloned();
        let body = web::Bytes::from_request(&req, payload);
        Box::pin(async move {
            let verifier = verifier.ok_or(WebhookError::VerifierMissing)?;
            let body = body.await.map_err(|err| WebhookError::Body {
                status: err.as_response_error().status_code().as_u16(),
                message: err.to_string(),
            })?;
            verifier
                .verify(&body, &header_pairs(req.headers()))
                .map(VerifiedWebhook)
        })
    }
}

/// Application data sharing one client (typically a product SDK client): `App::new().app_data(client_data(c))`.
pub fn client_data<C: Send + Sync + 'static>(client: C) -> web::Data<C> {
    web::Data::new(client)
}

/// Extractor for the client registered with [`client_data`]; 500 JSON `client_not_registered` otherwise.
pub struct SharedClient<C>(pub Arc<C>);

impl<C> Clone for SharedClient<C> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<C> Deref for SharedClient<C> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.0
    }
}

impl<C: Send + Sync + 'static> FromRequest for SharedClient<C> {
    type Error = MissingClient;
    type Future = std::future::Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        std::future::ready(
            req.app_data::<web::Data<C>>()
                .map(|data| SharedClient(data.clone().into_inner()))
                .ok_or(MissingClient),
        )
    }
}
