//! Lists available FinTS documents and the account's booked transaction history.

#[path = "../common/mod.rs"]
mod common;
mod history;
mod mailbox;

use std::{env, error::Error};

/// Runs the requested enquiries in a single dialog.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let section = args.next();
    let (documents, transactions) = match (section.as_deref(), args.next()) {
        (None, None) => (true, true),
        (Some("mailbox"), None) => (true, false),
        (Some("history"), None) => (false, true),
        _ => return Err("usage: activity [mailbox|history] < credentials.json".into()),
    };

    let mut client = common::connect().await?;
    if documents {
        mailbox::show(&mut client).await?;
    }
    if transactions {
        history::show(&mut client).await?;
    }
    client.close().await?;
    Ok(())
}
