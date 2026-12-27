//! Converts each booked CAMT entry into one unclassified journal transaction.

use std::error::Error;

use buchfink_export::{
    camt::{self, AccountId, CreditDebit, DateChoice, Entry, PartyChoice, Status},
    hledger::{Posting, Record, Transaction, Writer, amount::Amount},
};
use jiff::civil::Date;

#[cfg(test)]
mod tests;

/// Validates the whole account before creating a file. Keep the bank's order
/// within each booking day, including otherwise identical entries.
pub(super) fn render(documents: Vec<Vec<u8>>) -> Result<(Vec<u8>, usize), Box<dyn Error>> {
    let mut account = None;
    let mut transactions = Vec::new();
    for document in documents {
        let mut reader = camt::Reader::new(document.as_slice())?;
        for record in reader.records() {
            match record? {
                camt::Record::Report(report) => {
                    let AccountId::Iban(iban) = report.account.id else {
                        return Err("hledger export requires a report IBAN".into());
                    };
                    if account.as_ref().is_some_and(|known| known != &iban) {
                        return Err("conflicting CAMT report accounts".into());
                    }
                    account = Some(iban);
                }
                camt::Record::Entry(entry) => match entry.status {
                    Status::Booked => {
                        let iban = account.as_deref().ok_or("missing report account")?;
                        transactions.push(transaction(iban, &entry)?);
                    }
                    Status::Pending | Status::Information => (),
                    Status::Other(_) | Status::Proprietary(_) => {
                        return Err("unknown CAMT booking status".into());
                    }
                },
                camt::Record::EndReport(_) | camt::Record::Supplementary(_) => (),
            }
        }
    }
    transactions.sort_by_key(|tx| tx.date);
    let count = transactions.len();
    let mut writer = Writer::new(Vec::new());
    for tx in transactions {
        writer.write_record(&Record::Transaction(tx))?;
        writer.write_record(&Record::Blank)?;
    }
    Ok((writer.finish()?, count))
}

/// Keeps the calendar day reported by the bank, regardless of UTC offset.
fn day(date: DateChoice) -> Date {
    match date {
        DateChoice::Date(date) => date,
        DateChoice::DateTime(time) => time.local.date(),
    }
}

/// Keeps bank text on one line, escaping journal delimiters in descriptions.
fn text(value: &str) -> String {
    let mut result = String::new();
    for c in value.trim().chars() {
        match c {
            ';' => result.push_str("\\x3b"),
            '|' => result.push_str("\\x7c"),
            '\'' | '"' => result.push(c),
            _ => result.extend(c.escape_debug()),
        }
    }
    result
}

/// Prevents a bank-supplied value from introducing additional hledger tags.
fn tag(key: &str, value: &str) -> String {
    format!("{key}: {}", text(value).replace(':', "\\x3a"))
}

/// Uses only the entry amount. A reversal already has its own direction.
fn transaction(iban: &str, entry: &Entry) -> Result<Transaction, Box<dyn Error>> {
    let date = day(entry
        .booking_date
        .ok_or("booked CAMT entry has no booking date")?);
    let quantity = match entry.direction {
        CreditDebit::Credit => entry.amount.value,
        CreditDebit::Debit => -entry.amount.value,
    };
    let amount = Amount::with_commodity(quantity, entry.amount.currency.as_str())?;
    let postings = vec![
        Posting::with_amount(format!("assets:bank:{iban}"), amount)?,
        Posting::new("equity:unclassified")?,
    ];
    let mut tx = Transaction::new(date, "", postings);
    let comments = &mut tx.comments.continuation;
    if let Some(reference) = &entry.reference {
        comments.push(tag("entry-reference", reference));
    }
    if let Some(reference) = &entry.servicer_reference {
        comments.push(tag("bank-reference", reference));
    }
    if let Some(value) = entry.value_date {
        comments.push(format!("value-date: {}", day(value)));
    }
    if entry.reversal == Some(true) {
        comments.push("reversal: yes".into());
    }

    let payments = entry.details.iter().flat_map(|d| &d.transactions);
    let batch = payments.clone().nth(1).is_some()
        || entry.details.iter().any(|d| {
            d.batch
                .as_ref()
                .and_then(|b| b.count)
                .is_some_and(|n| n > 1)
        });
    if batch {
        tx.description = "Batch payment".into();
    }
    for payment in payments {
        let (name, other_iban) = counterparty(payment, entry.direction, iban);
        let description = describe(name, payment);
        if batch {
            comments.push(format!("payment: {}", description.replace(':', "\\x3a")));
            // In camt.052.001.02 the transaction amount lives under AmtDtls.
            if let Some(amount) = payment.amount.as_ref().or_else(|| {
                let details = payment.amount_details.as_ref()?;
                Some(&details.transaction.as_ref()?.amount)
            }) {
                comments.push(format!(
                    "payment-amount: {} {}",
                    amount.value, amount.currency
                ));
            }
        } else {
            tx.description = description;
        }
        if let Some(iban) = other_iban {
            comments.push(format!("counterparty-iban: {iban}"));
        }
        references(comments, payment);
    }
    if let Some(info) = &entry.additional_info {
        if tx.description.is_empty() {
            tx.description = text(info);
        } else {
            comments.push(tag("entry-info", info));
        }
    }
    if tx.description.is_empty() {
        tx.description = "Bank transaction".into();
    } else if tx.description.starts_with(['!', '*', '(']) {
        tx.description.insert(0, '\\');
    }
    Ok(tx)
}

/// A return may name the parties of the original payment, so prefer an
/// explicit match on the report IBAN over the direction of funds.
fn counterparty<'a>(
    payment: &'a camt::Transaction,
    direction: CreditDebit,
    own: &str,
) -> (Option<&'a str>, Option<&'a str>) {
    let Some(parties) = &payment.parties else {
        return (None, None);
    };
    let debtor = parties.debtor_account.as_ref().and_then(iban);
    let creditor = parties.creditor_account.as_ref().and_then(iban);
    let (party, account) = match (debtor, creditor) {
        (Some(id), _) if id == own => (&parties.creditor, creditor),
        (_, Some(id)) if id == own => (&parties.debtor, debtor),
        _ => match payment.direction.unwrap_or(direction) {
            CreditDebit::Credit => (&parties.debtor, debtor),
            CreditDebit::Debit => (&parties.creditor, creditor),
        },
    };
    let name = party.as_ref().and_then(|party| match party {
        PartyChoice::Party(p) => p.name.as_deref(),
        PartyChoice::Agent(a) => a.institution.name.as_deref(),
    });
    (name, account)
}

/// Extracts an IBAN without interpreting other identification schemes.
fn iban(account: &camt::Account) -> Option<&str> {
    match &account.id {
        AccountId::Iban(iban) => Some(iban.as_str()),
        AccountId::Other(_) => None,
    }
}

/// Builds the journal's payee and note from the payment, not the account holder.
fn describe(name: Option<&str>, payment: &camt::Transaction) -> String {
    let name = name.map(text).unwrap_or_default();
    let note = payment
        .remittance
        .iter()
        .flat_map(|r| &r.unstructured)
        .map(|line| text(line))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    match (name.is_empty(), note.is_empty()) {
        (true, _) => note,
        (_, true) => name,
        _ => format!("{name} | {note}"),
    }
}

/// Carries reconciliation hints on the transaction without creating more postings.
fn references(comments: &mut Vec<String>, payment: &camt::Transaction) {
    if let Some(r) = &payment.references {
        for (key, value) in [
            ("payment-reference", &r.servicer_reference),
            ("end-to-end-id", &r.end_to_end_id),
            ("transaction-id", &r.transaction_id),
            ("mandate-id", &r.mandate_id),
        ] {
            if let Some(value) = value {
                comments.push(tag(key, value));
            }
        }
    }
    if let Some(remittance) = &payment.remittance {
        for item in &remittance.structured {
            if let Some(reference) = item
                .creditor_reference
                .as_ref()
                .and_then(|r| r.reference.as_ref())
            {
                comments.push(tag("creditor-reference", reference));
            }
            for info in &item.additional_info {
                comments.push(tag("remittance", info));
            }
        }
    }
    if let Some(info) = &payment.additional_info {
        comments.push(tag("payment-info", info));
    }
}
