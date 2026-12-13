//! Reads the payment terms of a single SEPA standing transfer.

use jiff::civil::Date;

use super::StandingOrder;
use crate::{
    client::{
        Error,
        payments::transfers::document::{Summary, TransferDocument},
    },
    field::{Iban, schema::layouts::KontoverbindungInternationalV1},
};

#[cfg(test)]
mod tests;

/// The transfer executed on each regular execution date.
pub struct PaymentTerms {
    /// Bank-reported recipient name.
    pub recipient: String,
    /// Creditor account for this payment.
    pub recipient_iban: Iban,
    /// Requested execution date inside the XML, not the FinTS recurrence.
    pub document_date: Date,
    /// Instructed amount in euro cents.
    pub cents: u64,
    /// Unstructured remittance lines. The original XML retains structured data.
    pub remittance: Vec<String>,
    /// Whether the original document also has structured remittance information.
    pub structured_remittance: bool,
}

/// Reads creditor identity and validates the ordinary SEPA credit transfer profile.
pub(super) fn read(
    doc: TransferDocument<'_>,
    account: &KontoverbindungInternationalV1,
) -> Result<PaymentTerms, Error> {
    let (header, group) = doc.parse()?;
    let summary = Summary::check(
        &header,
        &group,
        account
            .iban
            .as_ref()
            .ok_or(Error::Protocol("missing standing order IBAN"))?
            .as_str(),
        account.bic.as_ref().map(|b| b.as_str()),
    )?;
    if summary.count != 1
        || summary.instrument.is_some()
        || !matches!(summary.service.as_deref(), None | Some("SEPA"))
    {
        return Err(Error::Unsupported(
            "standing order requires an ordinary SEPA single transfer",
        ));
    }
    let tx = group
        .transactions
        .into_iter()
        .next()
        .ok_or(Error::Protocol("missing standing transfer"))?;
    let recipient = tx
        .creditor
        .and_then(|party| party.name)
        .ok_or(Error::Protocol("missing standing order creditor name"))?;
    let recipient_iban = tx
        .creditor_account
        .as_ref()
        .and_then(|a| a.iban())
        .ok_or(Error::Protocol("missing standing order creditor IBAN"))?
        .parse()
        .map_err(|_| Error::Protocol("invalid standing order creditor IBAN"))?;
    let remittance = tx.remittance.unwrap_or_default();
    Ok(PaymentTerms {
        recipient,
        recipient_iban,
        document_date: summary.date,
        cents: summary.cents,
        remittance: remittance.unstructured,
        structured_remittance: !remittance.structured.is_empty(),
    })
}

impl StandingOrder {
    /// Decodes the original transfer's creditor, amount and unstructured remittance.
    pub fn payment_terms(&self) -> Result<PaymentTerms, Error> {
        read(
            TransferDocument::new(&self.descriptor, &self.payment)?,
            &self.debtor,
        )
    }
}
