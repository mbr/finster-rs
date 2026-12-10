//! Connects examples using JSON credentials from standard input.

use std::{error::Error, io};

use finster::{client::Client, transport::https::HttpsTransport};

#[path = "../../src/cli/headless.rs"]
mod headless;

/// Reads connection details from stdin and never requests interactive input.
pub async fn connect() -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    let creds = serde_json::from_reader(io::stdin().lock())
        .map_err(|_| "expected JSON with endpoint, bank_code, user_id and pin on stdin")?;
    headless::connect(creds).await
}
