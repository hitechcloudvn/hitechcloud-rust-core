<p align="center"><img src="images/banner-en.png" alt="HiTechCloud Rust Core"></p>

# HiTechCloud Rust Core: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

Configuration, webhook verification and shared clients for axum and actix-web.

Download: [PowerPoint](hitechcloud-rust-core-en.pptx) · [PDF](hitechcloud-rust-core-en.pdf)

## Let the type system hold the check

| Before | With this project |
| --- | --- |
| A handler may forget to verify the signature | VerifiedWebhook<V> exists only after a successful check |
| Settings come partly from a file and partly from the environment | One loader merges both in a fixed order |
| Debug output shows keys in the log | Debug of Config leaves secrets out |

## Building blocks of the crate

<img src="images/features-en.png" alt="Config loader; WebhookVerifier trait; axum feature; actix feature; SharedClient; WebhookError">

## From request to typed event

<img src="images/flow-en.png" alt="Request arrives → Verifier runs → Event is built → Handler or error">

## Modules in the crate

| Part | What it does |
| --- | --- |
| Config, ConfigLoader, ConfigSource | Settings from a file and from <PREFIX>_* variables |
| WebhookVerifier, WebhookError | Trait for the check and the answer when it fails |
| axum | VerifiedWebhook, SharedClient, webhook_layer, client_layer |
| actix | VerifiedWebhook, SharedClient, webhook_data, client_data |
| examples/ | config, axum_webhook and actix_webhook |

## Try the examples

1. Clone the repository and run the config example
2. Start the axum or actix webhook example
3. Implement WebhookVerifier for your own webhook

```bash
# in your project
cargo add hitechcloud-core --features axum   # or actix

# from a clone of this repository
cargo run --example config
export EXAMPLE_WEBHOOK_SECRET=change-me
cargo run --example axum_webhook --features axum
cargo run --example actix_webhook --features actix
```

## Good to know

- **Prefer a product crate.** Pay Connect, Registrar, Sender and Status Page have ready web crates
- **No framework by default.** Enable the axum or actix feature; both can be enabled together
- **Body limits are yours.** The limit comes from DefaultBodyLimit in axum and PayloadConfig in actix-web

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](hitechcloud-rust-core-en.pdf)
