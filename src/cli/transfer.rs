//! Previews or submits one immediate SEPA credit transfer.

use std::{error::Error, path::Path};

use clap::Args;
use finster::{
    client::{
        Client, Error as ClientError,
        capabilities::AccountId,
        payments::transfers::euro::{EuroTransfer, Outcome},
    },
    field::{Iban, extensions::vop::result::ResultCode},
    transport::Transport,
};

use super::session;

/// One payment. No command-line option permits overriding a payee mismatch.
#[derive(Args)]
pub(super) struct Transfer {
    /// Debtor IBAN. Required if the login has more than one account.
    #[arg(long, value_name = "IBAN")]
    from: Option<String>,
    /// Creditor IBAN, optionally grouped with spaces.
    #[arg(long, value_name = "IBAN")]
    to: String,
    /// Recipient's account holder name.
    #[arg(long)]
    name: String,
    /// Amount in euros, for example 12.34.
    #[arg(long, value_name = "EUR")]
    amount: String,
    /// Optional remittance information, up to 140 characters.
    #[arg(long)]
    purpose: Option<String>,
    /// Submit the transfer. Without this flag, preview locally without logging in.
    #[arg(long)]
    send: bool,
    /// Confirm only a verified exact match with this previously reviewed bank notice.
    #[arg(long, requires = "send", value_name = "NOTICE")]
    confirm_match: Option<String>,
}

/// Accepts decimal EUR without grouping, signs, rounding or floating point.
fn cents(amount: &str) -> Option<u64> {
    let (whole, fraction) = match amount.split_once('.') {
        None => (amount, 0),
        Some((whole, part)) if part.bytes().all(|b| b.is_ascii_digit()) => {
            let fraction = match part.len() {
                1 => part.parse::<u64>().ok()? * 10,
                2 => part.parse().ok()?,
                _ => return None,
            };
            (whole, fraction)
        }
        _ => return None,
    };
    if !whole.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let cents = whole
        .parse::<u64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(fraction)?;
    (1..=99_999_999_999).contains(&cents).then_some(cents)
}

/// Accepts both the printed and electronic spelling of an IBAN.
fn iban(value: &str) -> Result<Iban, &'static str> {
    value
        .replace(' ', "")
        .to_ascii_uppercase()
        .parse::<Iban>()
        .ok()
        .filter(Iban::has_valid_checksum)
        .ok_or("invalid IBAN or checksum")
}

/// Never selects a debtor by list order or by a guess about permissions.
fn source<T: Transport>(
    client: &Client<T>,
    from: Option<&Iban>,
) -> Result<AccountId, &'static str> {
    let mut accounts = client
        .accounts()
        .filter(|(_, row)| from.is_none_or(|i| row.iban.as_ref() == Some(i)));
    let (id, row) = accounts.next().ok_or("no matching debtor account")?;
    if accounts.next().is_some() {
        return Err("ambiguous debtor account; specify a unique --from IBAN");
    }
    if row.currency.as_ref().is_none_or(|c| c.as_str() != "EUR") {
        return Err("expected a EUR debtor account");
    }
    Ok(*id)
}

/// Displays the bank's disclosure as inert text, never an instruction to proceed.
fn review(status: Option<ResultCode>, disclosure: Option<&str>) {
    let status = match status {
        Some(ResultCode::Match) => "match reported by the bank",
        Some(ResultCode::CloseMatch) => "close match only",
        Some(ResultCode::NoMatch) => "name does not match",
        Some(ResultCode::NotApplicable) => "verification unavailable",
        Some(ResultCode::Pending) => "verification pending",
        None => "no unambiguous result available",
    };
    eprintln!("Payee check: {status}.");
    if let Some(text) = disclosure {
        eprintln!("Bank disclosure: {text:?}");
    }
}

/// Performs local checks before opening the dialog and never retries a submission.
pub(super) async fn run(path: &Path, args: Transfer) -> Result<(), Box<dyn Error>> {
    let from = args.from.as_deref().map(iban).transpose()?;
    let to = iban(&args.to)?;
    let amount = cents(&args.amount)
        .ok_or("expected 0.01 to 999999999.99 EUR with at most two decimal places")?;
    let payment = EuroTransfer::new(&to, &args.name, amount, args.purpose.as_deref())?;
    if !args.send {
        println!("Preview only. No payment sent.");
        println!(
            "From: {}",
            from.as_ref()
                .map_or("single account for this login", Iban::as_str)
        );
        println!("To: {} ({to})", args.name);
        println!("Amount: {}.{:02} EUR", amount / 100, amount % 100);
        if let Some(purpose) = args.purpose {
            println!("Purpose: {purpose}");
        }
        return Ok(());
    }
    let mut client = session::connect(path).await?;
    let id = match source(&client, from.as_ref()) {
        Ok(id) => id,
        Err(error) => {
            let _ = client.close().await;
            return Err(error.into());
        }
    };
    match session::headless::run(client.send_euro_transfer(&id, payment))
        .await
        .map_err(failure)?
    {
        Outcome::Accepted(_) => (),
        Outcome::Review(pending) => {
            review(Some(ResultCode::Match), pending.disclosure());
            if args.confirm_match.as_deref() != Some(pending.disclosure().unwrap_or_default()) {
                return Err("bank invalidated the initial approval; no confirmation sent. Review the notice before using --confirm-match <NOTICE> on a new transfer".into());
            }
            session::headless::run(pending.confirm_after_review())
                .await
                .map_err(failure)?;
        }
    }
    println!("Bank accepted the transfer. Settlement is not confirmed.");
    if let Err(error) = client.close().await {
        eprintln!("finster: dialog close failed after acceptance: {error}; do not resubmit");
    }
    Ok(())
}

/// Reports uncertain outcomes without advising a retry.
fn failure(error: ClientError) -> String {
    if let ClientError::PayeeReview { status, disclosure } = &error {
        review(*status, disclosure.as_ref().map(|t| t.reveal().as_str()));
    }
    format!("{error}; check bank status before sending another transfer")
}

#[cfg(test)]
mod tests {
    use super::{cents, iban};

    /// Neither extra precision nor an overflowing amount can change the payment.
    #[test]
    fn exact_euro_amount() {
        for (text, value) in [
            ("0.01", 1),
            ("1", 100),
            ("02.3", 230),
            ("999999999.99", 99_999_999_999),
        ] {
            assert_eq!(cents(text), Some(value));
        }
        for text in [
            "0",
            "-1",
            "+1",
            "1,20",
            ".5",
            "1.",
            "0.001",
            "1.000",
            "1e2",
            "1.2.3",
            "1000000000",
            "18446744073709551615",
        ] {
            assert_eq!(cents(text), None);
        }
    }

    /// Normalization preserves account digits and never repairs a checksum.
    #[test]
    fn printed_iban() {
        assert_eq!(
            iban("de09 0000 0000 0000 0000 01")
                .expect("valid IBAN")
                .as_str(),
            "DE09000000000000000001"
        );
        assert!(iban("DE09000000000000000002").is_err());
    }
}
