//! axum 0.8 integration (feature `axum`).
//!
//! ```
//! use axum::{routing::post, Router};
//! use hitechcloud_core::axum::{webhook_layer, VerifiedWebhook};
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
//! let app: Router = Router::new()
//!     .route("/webhooks", post(handle))
//!     .layer(webhook_layer(JsonVerifier));
//! ```

use std::ops::Deref;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::{header, request::Parts, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Extension;
use bytes::Bytes;

use crate::error::{MissingClient, WebhookError};
use crate::webhook::WebhookVerifier;

fn json_response(status: u16, body: serde_json::Value) -> Response {
    let mut response = Response::new(Body::from(body.to_string()));
    *response.status_mut() =
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

impl IntoResponse for WebhookError {
    fn into_response(self) -> Response {
        json_response(self.status(), self.to_json())
    }
}

impl IntoResponse for MissingClient {
    fn into_response(self) -> Response {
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

/// Layer registering a verifier for [`VerifiedWebhook`] (stored as `Arc<V>` in the request extensions).
pub fn webhook_layer<V: WebhookVerifier>(verifier: V) -> Extension<Arc<V>> {
    Extension(Arc::new(verifier))
}

/// Extractor that reads the raw body, verifies it with the registered `V` and yields the event.
///
/// Rejections answer JSON: 401 `invalid_signature`, 500 `webhook_secret_not_configured` /
/// `webhook_verifier_missing`, or the framework status (e.g. 413) with `invalid_body`.
/// The body size limit is axum's `DefaultBodyLimit` (2 MiB unless changed). Must be the last extractor.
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

impl<S, V> FromRequest<S> for VerifiedWebhook<V>
where
    S: Send + Sync,
    V: WebhookVerifier,
{
    type Rejection = WebhookError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let verifier = req
            .extensions()
            .get::<Arc<V>>()
            .cloned()
            .ok_or(WebhookError::VerifierMissing)?;
        let headers = req.headers().clone();
        let body = Bytes::from_request(req, state).await.map_err(|rejection| {
            let status = rejection.status().as_u16();
            WebhookError::Body {
                status,
                message: rejection.body_text(),
            }
        })?;
        verifier
            .verify(&body, &header_pairs(&headers))
            .map(VerifiedWebhook)
    }
}

/// Layer sharing one client (any type, typically a product SDK client) with every handler.
pub fn client_layer<C: Send + Sync + 'static>(client: C) -> Extension<Arc<C>> {
    Extension(Arc::new(client))
}

/// Extractor for the client registered with [`client_layer`]; 500 JSON `client_not_registered` otherwise.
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

impl<S, C> FromRequestParts<S> for SharedClient<C>
where
    S: Send + Sync,
    C: Send + Sync + 'static,
{
    type Rejection = MissingClient;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Arc<C>>()
            .cloned()
            .map(SharedClient)
            .ok_or(MissingClient)
    }
}
