//! Lists accounts and their booked balances on standard output.

use finster::{
    client::{Client, Error},
    transport::Transport,
};

/// Prints the product and account identifier even when balances are unavailable.
pub(super) async fn run<T: Transport>(client: &mut Client<T>) -> Result<(), Error> {
    let accounts: Vec<_> = client
        .accounts()
        .map(|(id, account)| {
            let identifier = account
                .iban
                .as_ref()
                .map(|iban| iban.as_str().to_owned())
                .or_else(|| {
                    account
                        .account
                        .as_ref()
                        .map(|national| match &national.subaccount {
                            Some(subaccount) => format!("{}/{}", national.number, subaccount),
                            None => national.number.clone(),
                        })
                });
            (*id, account.product.clone(), identifier)
        })
        .collect();
    if accounts.is_empty() {
        println!("The bank returned no accounts.");
    }
    for (index, (id, product, identifier)) in accounts.into_iter().enumerate() {
        print!(
            "{}. {}",
            index + 1,
            product.as_deref().unwrap_or("Account").escape_debug()
        );
        if let Some(identifier) = identifier {
            print!(" ({})", identifier.escape_debug());
        }
        println!();
        match super::session::headless::run(client.balance(&id)).await {
            Ok(balance) => println!("   Booked balance: {}", balance.booked),
            Err(Error::NotAllowed { .. }) => println!("   Balance unavailable: not permitted."),
            Err(Error::NotSupported { .. }) => println!("   Balance unavailable: not supported."),
            Err(error) => return Err(error),
        }
        println!();
    }
    Ok(())
}
