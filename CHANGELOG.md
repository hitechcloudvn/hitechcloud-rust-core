# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-27

### Added
- `Config` / `ConfigLoader`: base URL, API key/secret, webhook secret, timeout, retries and environment (`production` or `ote`) from a configuration source and `<PREFIX>_*` environment variables; User API and OTE default base URLs.
- `WebhookVerifier` trait shared by every product integration, `verifier_fn` closure adapter, `find_header`.
- `WebhookError` with HTTP status and stable error codes (401 `invalid_signature`, 500 `webhook_secret_not_configured`).
- Feature `axum` (axum 0.8): `VerifiedWebhook<V>` extractor, `webhook_layer`, `SharedClient<C>` and `client_layer`.
- Feature `actix` (actix-web 4): `VerifiedWebhook<V>` extractor, `webhook_data`, `SharedClient<C>` and `client_data`.
