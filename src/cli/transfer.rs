//! Previews or submits one immediate SEPA credit transfer.

use std::{
    error::Error,
    io::{self, Write},
    path::Path,
    time::Instant,
};

use clap::Args;
use finster::{
    client::{
        Client, Error as ClientError,
        capabilities::AccountId,
        payments::transfers::{
            TransferReceipt,
            euro::{EuroTransfer, Outcome},
        },
    },
    field::{Iban, administration::feedback::FeedbackMessage, extensions::vop::result::ResultCode},
    transport::Transport,
};

use super::session;

/// One payment. No command-line option permits overriding a payee mismatch.
#[derive(Args)]
pub(super) struct Transfer {
    /// Account to pay from. Required if the login has multiple accounts.
    #[arg(long, value_name = "IBAN")]
    from: Option<String>,
    /// Recipient's IBAN, with or without spaces.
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
    /// Require SEPA Instant. Never fall back to a regular transfer.
    ///
    /// If the bank requests a status check (3045), Finster waits as
    /// instructed and checks once without resending the payment. The
    /// result may still be pending.
    #[arg(long, verbatim_doc_comment)]
    instant: bool,
    /// Submit a new payment instead of previewing it.
    ///
    /// The bank may execute the transfer without app approval or a payee
    /// check. If it waives verification, Finster warns and exits with a
    /// nonzero status. That doesn't mean the payment failed.
    ///
    /// The bank may reject a confirmation if it already sent the money.
    /// If in doubt, check your bank records. Don't repeat --send: each
    /// invocation starts a new payment.
    #[arg(long, verbatim_doc_comment)]
    send: bool,
    /// Show status notices (3982) and rejection messages (9210) on stderr.
    ///
    /// Requires --send. Bank messages may contain private information.
    #[arg(long, requires = "send", verbatim_doc_comment)]
    show_bank_messages: bool,
    /// Confirm an exact payee match after reviewing the bank's notices.
    ///
    /// Use only if Finster reports that the bank invalidated the initial
    /// approval. Review the disclosure and all report notices on stderr.
    /// These may contain private information.
    ///
    /// On a new --send, pass --confirm-match with the disclosure first
    /// (use --confirm-match '' if absent). Repeat the flag for each report
    /// notice in order, including duplicates. Use the exact text without
    /// the surrounding display quotes.
    ///
    /// Finster won't confirm changed notices, a mismatch or a missing result.
    #[arg(long, requires = "send", value_name = "NOTICE", verbatim_doc_comment)]
    confirm_match: Vec<String>,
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

/// Displays notices as inert text, never as instructions to proceed.
fn review(
    mut output: impl Write,
    status: Option<ResultCode>,
    disclosure: Option<&str>,
    group_notices: &[String],
) -> io::Result<()> {
    let status = match status {
        Some(ResultCode::Match) => "match reported by the bank",
        Some(ResultCode::CloseMatch) => "close match only",
        Some(ResultCode::NoMatch) => "name does not match",
        Some(ResultCode::NotApplicable) => "verification unavailable",
        Some(ResultCode::Pending) => "verification pending",
        None => "no unambiguous result available",
    };
    writeln!(output, "Payee check: {status}.")?;
    if let Some(text) = disclosure {
        writeln!(output, "Bank disclosure: {text:?}")?;
    }
    for (index, text) in group_notices.iter().enumerate() {
        writeln!(output, "Bank report notice {}: {text:?}", index + 1)?;
    }
    Ok(())
}

/// Performs local checks before opening the dialog and never retries a submission.
pub(super) async fn run(path: &Path, args: Transfer) -> Result<(), Box<dyn Error>> {
    let from = args.from.as_deref().map(iban).transpose()?;
    let to = iban(&args.to)?;
    let amount = cents(&args.amount)
        .ok_or("expected 0.01 to 999999999.99 EUR with at most two decimal places")?;
    let payment = EuroTransfer::new(&to, &args.name, amount, args.purpose.as_deref())?;
    let payment = if args.instant {
        payment.instant()
    } else {
        payment
    };
    if !args.send {
        println!("Preview only. No payment sent.");
        if args.instant {
            println!("Type: SEPA Instant (no fallback)");
        }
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
    let failure = |error| {
        format!(
            "{}; check bank status before sending another transfer",
            describe_error(error, args.show_bank_messages)
        )
    };
    let receipt = match session::headless::run(client.send_euro_transfer(&id, payment))
        .await
        .map_err(failure)?
    {
        Outcome::Accepted(receipt) => receipt,
        Outcome::Unverified(_) => {
            let _ = client.close().await;
            return Err("bank waived verification and may already have executed the payment without a payee check; check bank status, do not resubmit".into());
        }
        Outcome::Review(pending) => {
            review(
                io::stderr().lock(),
                Some(ResultCode::Match),
                pending.disclosure(),
                pending.group_notices(),
            )?;
            let Some((disclosure, notices)) = args.confirm_match.split_first() else {
                return Err("bank invalidated the initial approval; no confirmation sent. Review the disclosure and all report notices before using --confirm-match on a new transfer".into());
            };
            let disclosure = (!disclosure.is_empty()).then_some(disclosure.as_str());
            session::headless::run(pending.confirm_after_review(disclosure, notices))
                .await
                .map_err(failure)?
        }
    };
    let result = if args.instant {
        instant_result(&mut client, &id, &receipt, args.show_bank_messages).await
    } else {
        Ok("Bank accepted the transfer. Settlement is not confirmed.")
    };
    if let Err(error) = client.close().await {
        eprintln!("finster: dialog close failed after submission: {error}; do not resubmit");
    }
    println!("{}", result?);
    Ok(())
}

/// Reports a single payment status. `3045` permits an inquiry, not a retry.
async fn instant_result<T: Transport>(
    client: &mut Client<T>,
    account: &AccountId,
    receipt: &TransferReceipt,
    show_bank_messages: bool,
) -> Result<&'static str, Box<dyn Error>> {
    let has = |code: &str| receipt.feedback.iter().any(|c| c.message.code() == code);
    let order = match receipt.orders.as_slice() {
        [] => None,
        [order] => Some(order),
        _ => {
            return Err(
                "ambiguous instant transfer receipt; check bank status, do not resubmit".into(),
            );
        }
    };
    if has("3046") {
        return Err("bank requests a transaction history check; do not resubmit".into());
    }
    if has("3045") {
        let reference = order
            .and_then(|r| r.order_id.as_deref())
            .ok_or("missing instant order ID; do not resubmit")?;
        if show_bank_messages {
            for code in &receipt.feedback {
                display_message(&code.message);
            }
        }
        let inquiry_failed = |error| {
            format!(
                "instant status inquiry failed: {}; payment outcome unknown, do not resubmit",
                describe_error(error, show_bank_messages)
            )
        };
        let since = Instant::now();
        let delay = client
            .instant_transfer_status_delay()
            .map_err(inquiry_failed)?;
        tokio::time::sleep(delay).await;
        let status =
            session::headless::run(client.instant_transfer_status(account, reference, since))
                .await
                .map_err(inquiry_failed)?;
        if status
            .feedback
            .iter()
            .any(|c| !matches!(c.message.code(), "0010" | "0020" | "3070"))
        {
            return Err("instant status unresolved; check bank status, do not resubmit".into());
        }
        return describe_instant(
            status
                .details
                .as_ref()
                .and_then(|r| r.status_sepaauftrag.as_deref()),
            false,
        )
        .map_err(Into::into);
    }
    describe_instant(order.and_then(|r| r.status.as_deref()), has("0020")).map_err(Into::into)
}

/// Only status 7 explicitly confirms availability to the recipient.
fn describe_instant(status: Option<&str>, executed: bool) -> Result<&'static str, &'static str> {
    match status {
        Some("7") => Ok("Bank reports the instant transfer is available to the recipient."),
        Some("2" | "6" | "8" | "9") => Err(
            "bank reports instant transfer failed or rejected; check bank status before resubmitting",
        ),
        Some("5") => Err("bank reports a return transaction; check bank status, do not resubmit"),
        None if executed => {
            Ok("Bank reports instant transfer executed. Recipient availability is not confirmed.")
        }
        _ => Err("instant transfer outcome pending or unknown; check bank status, do not resubmit"),
    }
}

/// Shows only requested bank prose, escaping controls and excluding parameters.
fn display_message(message: &FeedbackMessage) {
    if matches!(message.code(), "3982" | "9210")
        && let Some(text) = message.text()
    {
        eprintln!("Bank ({}): {text:?}", message.code());
    }
}

/// Keeps bank prose out of error strings even when explicitly displayed.
fn describe_error(error: ClientError, show_bank_messages: bool) -> String {
    match &error {
        ClientError::PayeeReview {
            status,
            disclosure,
            group_notices,
        } => {
            let _ = review(
                io::stderr().lock(),
                *status,
                disclosure.as_ref().map(|t| t.reveal().as_str()),
                group_notices.reveal(),
            );
        }
        ClientError::BankRejected { explanations, .. } if show_bank_messages => {
            for message in explanations {
                display_message(message);
            }
        }
        _ => (),
    }
    error.to_string()
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{cents, describe_instant, iban, review};
    use crate::{Cli, Command};

    /// Bank text cannot create a separate prompt or emit terminal escapes.
    #[test]
    fn notice_output_escapes_bank_text() {
        let mut output = Vec::new();
        review(
            &mut output,
            None,
            Some("Notice\nPrompt"),
            &["\x1b[2J".into(), "Last".into()],
        )
        .expect("in-memory review");
        let rendered = String::from_utf8(output).expect("UTF-8");
        assert_eq!(rendered.lines().count(), 4);
        assert!(rendered.contains("Notice\\nPrompt"));
        assert!(!rendered.contains('\x1b'));
        assert!(rendered.contains("Bank report notice 2: \"Last\""));
    }

    /// Separate arguments preserve notice boundaries, order and duplicates.
    #[test]
    fn confirmation_keeps_every_notice() {
        let cli = Cli::try_parse_from([
            "finster",
            "bank.toml",
            "transfer",
            "--send",
            "--to",
            "DE09000000000000000001",
            "--amount",
            "1",
            "--name",
            "Example",
            "--confirm-match",
            "",
            "--confirm-match",
            "First, second",
            "--confirm-match",
            " Last ",
            "--confirm-match",
            " Last ",
        ])
        .expect("repeatable consent");
        let Command::Transfer(args) = cli.command else {
            panic!("expected a transfer");
        };
        assert_eq!(
            args.confirm_match,
            ["", "First, second", " Last ", " Last "]
        );
    }

    /// A bank response to the request is not necessarily a successful payment.
    #[test]
    fn instant_execution_and_availability_are_distinct() {
        assert!(
            describe_instant(Some("7"), true)
                .expect("settled")
                .contains("available")
        );
        assert!(
            describe_instant(None, true)
                .expect("executed")
                .contains("not confirmed")
        );
        assert!(describe_instant(None, false).is_err());
        for status in ["1", "2", "3", "4", "5", "6", "8", "9"] {
            assert!(describe_instant(Some(status), true).is_err());
        }
    }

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
