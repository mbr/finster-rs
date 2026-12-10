//! Connects examples using JSON credentials from standard input.

use std::{error::Error, io};

use finster::{client::Client, transport::https::HttpsTransport};

#[path = "../../src/cli/terminal.rs"]
mod terminal;

/// Reads connection details from stdin and authorizes on the terminal.
pub async fn connect() -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    let creds = serde_json::from_reader(io::stdin().lock())
        .map_err(|_| "expected JSON with endpoint, bank_code, user_id and pin on stdin")?;
    terminal::connect(creds).await
}
