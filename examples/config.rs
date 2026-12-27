//! Print the resolved configuration of a product (secrets are redacted).
//!
//! `HITECHCLOUD_SENDER_KEY=... cargo run --example config`

fn main() -> Result<(), hitechcloud_core::Error> {
    let config = hitechcloud_core::Config::loader(hitechcloud_core::env_prefix_for("sender"))
        .default_base_url("https://api-sender.hitechcloud.vn/v1")
        .ote_base_url(None)
        .load()?;
    println!("{config:#?}");
    Ok(())
}
