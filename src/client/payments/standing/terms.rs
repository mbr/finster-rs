//! Reads the payment terms of a single SEPA standing transfer.

use jiff::civil::Date;
use roxmltree::Node;

use super::StandingOrder;
use crate::{
    client::{Error, payments::transfers::document::TransferDocument},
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
    /// Unstructured remittance lines, if any. The original XML retains structured remittance.
    pub remittance: Vec<String>,
    /// Whether the original document also has structured remittance information.
    pub structured_remittance: bool,
}

/// Finds an unambiguous element along a direct, namespace-bound XML path.
fn path<'a, 'b>(mut node: Node<'a, 'b>, names: &[&str]) -> Result<Node<'a, 'b>, Error> {
    for &name in names {
        let mut matches = node
            .children()
            .filter(|n| n.has_tag_name((node.tag_name().namespace().unwrap_or(""), name)));
        let child = matches
            .next()
            .ok_or(Error::Protocol("missing standing transfer field"))?;
        if matches.next().is_some() {
            return Err(Error::Protocol("duplicate standing transfer field"));
        }
        node = child;
    }
    Ok(node)
}

/// Requires an unmixed scalar without accepting truncated or nested names.
fn text<'a>(n: Node<'a, '_>) -> Result<&'a str, Error> {
    if n.children().count() != 1 {
        return Err(Error::Protocol("invalid standing transfer field"));
    }
    n.text()
        .ok_or(Error::Protocol("empty standing transfer field"))
}

/// Reads creditor identity and validates the ordinary SEPA credit transfer profile.
pub(super) fn read(
    doc: TransferDocument<'_>,
    account: &KontoverbindungInternationalV1,
) -> Result<PaymentTerms, Error> {
    let summary = doc.inspect(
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
    let xml = doc.parse()?;
    let tx = path(
        xml.root_element(),
        &["CstmrCdtTrfInitn", "PmtInf", "CdtTrfTxInf"],
    )?;
    let recipient = text(path(tx, &["Cdtr", "Nm"])?)?.to_owned();
    let recipient_iban = text(path(tx, &["CdtrAcct", "Id", "IBAN"])?)?
        .parse()
        .map_err(|_| Error::Protocol("invalid standing order creditor IBAN"))?;
    let mut remittance = Vec::new();
    let mut structured_remittance = false;
    for r in tx
        .children()
        .filter(|n| n.has_tag_name((doc.descriptor(), "RmtInf")))
    {
        for n in r.children().filter(|n| n.is_element()) {
            if n.has_tag_name((doc.descriptor(), "Ustrd")) {
                remittance.push(text(n)?.to_owned());
            } else {
                structured_remittance = true;
            }
        }
    }
    Ok(PaymentTerms {
        recipient,
        recipient_iban,
        document_date: summary.date,
        cents: summary.cents,
        remittance,
        structured_remittance,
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
