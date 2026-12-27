//! Test verifier shared by the framework tests.
#![allow(dead_code)]

use hitechcloud_core::{find_header, WebhookError, WebhookVerifier};
use serde_json::Value;

/// Accepts a delivery when `X-Test-Signature` equals `sig-<body length>`; an empty secret is "not configured".
pub struct TestVerifier {
    pub secret: String,
}

impl TestVerifier {
    pub fn new(secret: &str) -> Self {
        Self {
            secret: secret.to_string(),
        }
    }

    pub fn signature(body: &str) -> String {
        format!("sig-{}", body.len())
    }
}

impl WebhookVerifier for TestVerifier {
    type Event = Value;

    fn verify(&self, payload: &[u8], headers: &[(&str, &str)]) -> Result<Value, WebhookError> {
        if self.secret.is_empty() {
            return Err(WebhookError::NotConfigured);
        }
        let sig = find_header(headers, "X-Test-Signature")
            .ok_or_else(|| WebhookError::invalid("missing signature header"))?;
        if sig != format!("sig-{}", payload.len()) {
            return Err(WebhookError::invalid("signature mismatch"));
        }
        serde_json::from_slice(payload)
            .map_err(|_| WebhookError::invalid("payload is not valid JSON"))
    }
}

/// Stand-in for a product SDK client.
pub struct FakeClient {
    pub name: &'static str,
}

pub const BODY: &str = r#"{"event":"test.event","data":{"id":1}}"#;
