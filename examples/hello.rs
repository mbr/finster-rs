//! Lists the accounts returned by the bank and their booked balances.

use std::{error::Error, io};

use finster::{
    client::{Client, Error as ClientError, auth::integration::Authorization},
    dialog::DialogConfig,
    transport::https::HttpsTransport,
};
use sec::Secret;
use serde::Deserialize;
use tracing_subscriber::{
    EnvFilter, filter::filter_fn, fmt, layer::SubscriberExt, util::SubscriberInitExt,
};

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
    /// Bank-registered device name when a TAN medium must be selected.
    tan_medium: Option<Secret<String>>,
}

/// Prints each account's booked balance when the bank allows the enquiry.
async fn print_balances(
    endpoint: &str,
    config: DialogConfig,
    medium: Option<Secret<String>>,
) -> Result<(), Box<dyn Error>> {
    let mut client = Client::new(HttpsTransport::new(endpoint)?, config);
    if let Some(name) = medium {
        client.set_authorization(Authorization::default().with_medium(name))?;
    }
    client.login().await?;

    let accounts: Vec<_> = client
        .accounts()
        .map(|(id, account)| (*id, account.product.clone()))
        .collect();
    if accounts.is_empty() {
        println!("The bank returned no accounts.");
    }

    for (index, (id, product)) in accounts.into_iter().enumerate() {
        println!("{}. {}", index + 1, product.as_deref().unwrap_or("Account"));
        match client.balance(&id).await {
            Ok(balance) => println!("   Booked balance: {}", balance.booked),
            Err(ClientError::NotAllowed { .. } | ClientError::NotSupported { .. }) => {
                println!("   Balance unavailable for this account.");
            }
            Err(error) => return Err(error.into()),
        }
        println!();
    }

    client.close().await?;
    Ok(())
}

/// Emits library diagnostics on stderr without enabling HTTP or TLS logs.
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter_fn(|metadata| {
            metadata.target() == "finster" || metadata.target().starts_with("finster::")
        }))
        .with(filter)
        .with(fmt::layer().with_writer(io::stderr))
        .init();
}

/// Reads connection details from standard input and runs the example.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    init_tracing();
    let creds: Credentials = serde_json::from_reader(io::stdin().lock())
        .map_err(|_| "expected JSON with endpoint, bank_code, user_id and pin on stdin")?;
    let config = DialogConfig {
        bank_code: creds.bank_code,
        user_id: creds.user_id,
        pin: creds.pin,
        system_id: None,
    };

    print_balances(&creds.endpoint, config, creds.tan_medium).await
}
