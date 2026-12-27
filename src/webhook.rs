//! The verifier trait implemented by every product integration.

use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::error::WebhookError;

/// Verifies one webhook delivery and turns it into an event.
///
/// Product crates implement it with their SDK's `verify_webhook`. The framework extractors pass the raw body
/// exactly as received and the request headers as `(name, value)` pairs (names in any case; use
/// [`find_header`] for a case-insensitive lookup). Return [`WebhookError::NotConfigured`] when the secret is
/// missing and [`WebhookError::Invalid`] for any other failure.
pub trait WebhookVerifier: Send + Sync + 'static {
    /// Event produced by a successful verification.
    type Event: Send + 'static;

    /// Verify the delivery.
    fn verify(&self, payload: &[u8], headers: &[(&str, &str)])
        -> Result<Self::Event, WebhookError>;
}

impl<V: WebhookVerifier + ?Sized> WebhookVerifier for Arc<V> {
    type Event = V::Event;

    fn verify(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<Self::Event, WebhookError> {
        (**self).verify(payload, headers)
    }
}

impl<V: WebhookVerifier + ?Sized> WebhookVerifier for Box<V> {
    type Event = V::Event;

    fn verify(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<Self::Event, WebhookError> {
        (**self).verify(payload, headers)
    }
}

/// Case-insensitive header lookup over `(name, value)` pairs.
pub fn find_header<'a>(headers: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| *v)
}

/// Verifier built from a closure (see [`verifier_fn`]).
pub struct FnVerifier<F, E> {
    f: F,
    _event: PhantomData<fn() -> E>,
}

impl<F, E> fmt::Debug for FnVerifier<F, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FnVerifier").finish_non_exhaustive()
    }
}

impl<F: Clone, E> Clone for FnVerifier<F, E> {
    fn clone(&self) -> Self {
        Self {
            f: self.f.clone(),
            _event: PhantomData,
        }
    }
}

impl<F, E> WebhookVerifier for FnVerifier<F, E>
where
    F: Fn(&[u8], &[(&str, &str)]) -> Result<E, WebhookError> + Send + Sync + 'static,
    E: Send + 'static,
{
    type Event = E;

    fn verify(&self, payload: &[u8], headers: &[(&str, &str)]) -> Result<E, WebhookError> {
        (self.f)(payload, headers)
    }
}

/// Wrap a closure `Fn(&[u8], &[(&str, &str)]) -> Result<E, WebhookError>` as a [`WebhookVerifier`].
pub fn verifier_fn<F, E>(f: F) -> FnVerifier<F, E>
where
    F: Fn(&[u8], &[(&str, &str)]) -> Result<E, WebhookError> + Send + Sync + 'static,
    E: Send + 'static,
{
    FnVerifier {
        f,
        _event: PhantomData,
    }
}
