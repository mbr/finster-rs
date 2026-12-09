//! Prints the booked balance of the first account returned by the bank.

use std::{error::Error, io};

use finster::{client::Client, dialog::DialogConfig, transport::https::HttpsTransport};
use sec::Secret;
use serde::Deserialize;

/// Connection details supplied as JSON on standard input.
#[derive(Deserialize)]
struct Credentials {
    /// Bank's FinTS HTTPS endpoint.
    endpoint: String,
    /// German bank code (BLZ).
    bank_code: String,
    /// FinTS user identifier.
    user_id: String,
    /// FinTS PIN.
    pin: Secret<String>,
}

/// Prints the first account's booked balance, if the bank returned an account.
async fn print_balance(endpoint: &str, config: DialogConfig) -> Result<(), Box<dyn Error>> {
    let mut client = Client::new(HttpsTransport::new(endpoint)?, config);
    client.login().await?;
    let id = client.accounts().next().map(|(id, _)| *id);
    if let Some(id) = id {
        let balance = client.balance(&id).await?;
        println!("Booked: {}", balance.booked);
    } else {
        println!("No accounts returned.");
    }
    client.close().await?;
    Ok(())
}

/// Reads connection details from standard input and runs the example.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let creds: Credentials = serde_json::from_reader(io::stdin().lock())
        .map_err(|_| "expected JSON with endpoint, bank_code, user_id and pin on stdin")?;
    let config = DialogConfig {
        bank_code: creds.bank_code,
        user_id: creds.user_id,
        pin: creds.pin,
        system_id: None,
    };
    print_balance(&creds.endpoint, config).await
}
