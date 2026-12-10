//! Opens a headless session from an explicitly named TOML file.

use std::{error::Error, path::Path};

use finster::{client::Client, transport::https::HttpsTransport};
use sec::Secret;

#[path = "headless.rs"]
mod headless;

/// Loads the given configuration without including secret input in errors.
async fn credentials(path: &Path) -> Result<headless::Credentials, Box<dyn Error>> {
    let input = Secret::new(tokio::fs::read_to_string(path).await?);
    toml::from_str(input.reveal()).map_err(|_| {
        "expected TOML with endpoint, bank_code, user_id and pin in the configuration file".into()
    })
}

/// Logs in without prompting using the named configuration.
pub(super) async fn connect(path: &Path) -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    headless::connect(credentials(path).await?).await
}
