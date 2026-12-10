//! Lists the accounts returned by the bank and their booked balances.

mod common;

use std::error::Error;

use finster::client::Error as ClientError;

/// Prints each account's booked balance when the bank allows the enquiry.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut client = common::connect().await?;
    let accounts: Vec<_> = client
        .accounts()
        .map(|(id, account)| (*id, account.product.clone()))
        .collect();
    if accounts.is_empty() {
        println!("The bank returned no accounts.");
    }

    for (index, (id, product)) in accounts.into_iter().enumerate() {
        let label = product.as_deref().unwrap_or("Account").escape_debug();
        println!("{}. {label}", index + 1);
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
