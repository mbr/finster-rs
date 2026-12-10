//! Opens a terminal-authorized session from an explicitly named TOML file.

use std::{error::Error, path::Path};

use finster::{client::Client, transport::https::HttpsTransport};
use sec::Secret;

#[path = "terminal.rs"]
mod terminal;

/// Loads the given configuration without including secret input in errors.
async fn credentials(path: &Path) -> Result<terminal::Credentials, Box<dyn Error>> {
    let input = Secret::new(tokio::fs::read_to_string(path).await?);
    toml::from_str(input.reveal()).map_err(|_| {
        "expected TOML with endpoint, bank_code, user_id and pin in the configuration file".into()
    })
}

/// Logs in using the named configuration and the controlling terminal.
pub(super) async fn connect(path: &Path) -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    terminal::connect(credentials(path).await?).await
}
