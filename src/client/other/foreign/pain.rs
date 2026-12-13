//! Immediate NURG payments using an externally schema-validated AZV document.

use buchfink::iso20022::Element;

use super::{ForeignTransferReceipt, receipt};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        operation::Operation,
        payments::{
            transfers::document::{Summary, TransferDocument},
            verification,
        },
    },
    field::{Amount, Decimal, schema::layouts::KontoverbindungInternationalV1},
    segments::hk::Hkaup1,
    transport::Transport,
    wire::ParsedSegment,
};

#[cfg(test)]
mod tests;

/// Checked subset of the HIAUPS declaration relevant to an immediate transfer.
struct Policy {
    /// Number of credit transfers permitted per payment group.
    maximum: u64,
    /// Whether a batch requires its control total outside the XML document.
    sum: bool,
    /// Optional EUR threshold above which additional reporting is necessary.
    reporting_limit: Option<Decimal>,
}

/// Reads the unambiguous prefix and trailing format list of C.5.1.2's BPD.
/// Requires an explicit J/N even for the ambiguous cheque flag on PDF p797.
fn policy(seg: &ParsedSegment, descriptor: &str) -> Result<Policy, Error> {
    let invalid = || Error::Unsupported("unusable HIAUPS declaration");
    let number = |bytes: &[u8], width| -> Option<u64> {
        (!bytes.is_empty()
            && bytes.len() <= width
            && bytes.iter().all(u8::is_ascii_digit)
            && !bytes.starts_with(b"0"))
        .then(|| std::str::from_utf8(bytes).ok()?.parse().ok())
        .flatten()
    };
    if seg.seg_type() != "HIAUPS"
        || seg.version() != 1
        || seg.reference().is_none()
        || seg.deg(4).is_some()
    {
        return Err(invalid());
    }
    for i in 0..3 {
        if !seg.deg(i).is_some_and(|group| group.len() == 1) || seg.is_binary(i, 0) {
            return Err(invalid());
        }
    }
    if number(seg.de(0, 0).ok_or_else(invalid)?, 3).is_none()
        || !matches!(seg.de(1, 0), Some(b"0" | b"1"))
        || !matches!(seg.de(2, 0), Some(b"0" | b"1" | b"2" | b"3" | b"4"))
    {
        return Err(invalid());
    }
    let group = seg.deg(3).ok_or_else(invalid)?;
    if !(9..=17).contains(&group.len()) || (0..group.len()).any(|i| seg.is_binary(3, i)) {
        return Err(invalid());
    }
    let maximum = number(&group[0], 7).ok_or_else(invalid)?;
    let sum = match (maximum, group[1].as_slice()) {
        (1, b"") | (2.., b"N") => false,
        (2.., b"J") => true,
        _ => return Err(invalid()),
    };
    if !matches!(group[2].as_slice(), b"J" | b"N")
        || !matches!(group[5].as_slice(), b"J" | b"N")
        || group[4].len() > 64
        || group[6].len() > 128
        || (group[5] == b"N" && !group[6].is_empty())
        || group[7].len() > 4096
        || group[8..].iter().any(|d| d.is_empty() || d.len() > 256)
        || !group[8..]
            .iter()
            .any(|d| d.as_slice() == descriptor.as_bytes())
    {
        return Err(invalid());
    }
    let reporting_limit = if group[3].is_empty() {
        None
    } else {
        Some(
            std::str::from_utf8(&group[3])
                .ok()
                .and_then(|s| s.parse().ok())
                .ok_or_else(invalid)?,
        )
    };
    Ok(Policy {
        maximum,
        sum,
        reporting_limit,
    })
}

/// Rejects unsupported AZV instructions even inside retained subtrees.
fn check_profile(field: &Element) -> Result<(), Error> {
    match field.name() {
        "XchgRateInf" | "EqvtAmt" => {
            return Err(Error::Unsupported(
                "AZV currency conversion is not supported",
            ));
        }
        "Ccy" if field.text() != Some("EUR") => {
            return Err(Error::Unsupported(
                "AZV currency conversion is not supported",
            ));
        }
        "Purp" | "CtgyPurp" | "ChqInstr" | "InstrForCdtrAgt" | "InstrForDbtrAgt"
        | "InstrForNxtAgt" | "SplmtryData" => {
            return Err(Error::Unsupported(
                "unsupported AZV instruction or purpose code",
            ));
        }
        _ => {}
    }
    field.children().try_for_each(check_profile)
}

/// Builds the binary wrapper only after comparing the document with the BPD
/// and both bank-confirmed debtor identifiers. Never changes the document.
fn order(
    account: KontoverbindungInternationalV1,
    policy: Policy,
    document: TransferDocument<'_>,
) -> Result<Hkaup1, Error> {
    let iban = account
        .iban
        .as_ref()
        .ok_or(Error::Unsupported("missing debtor IBAN"))?;
    let bic = account
        .bic
        .as_ref()
        .ok_or(Error::Unsupported("missing debtor BIC"))?;
    let (header, group) = document.parse()?;
    let summary = Summary::check(&header, &group, iban.as_str(), Some(bic.as_str()))?;
    if summary.count > policy.maximum
        || summary.service.as_deref() != Some("NURG")
        || summary.instrument.is_some()
        || summary.date != jiff::civil::date(1999, 1, 1)
    {
        return Err(Error::Unsupported(
            "AZV document must be an immediate NURG transfer within the BPD count limit",
        ));
    }
    if summary.cents > 1_250_000
        || policy.reporting_limit.is_some_and(|n| {
            u128::from(summary.cents) * 10u128.pow(u32::from(n.scale()))
                > u128::from(n.coefficient()) * 100
        })
    {
        return Err(Error::Unsupported(
            "AZV amount exceeds the supported reporting threshold",
        ));
    }
    let invalid = |_| Error::Protocol("invalid AZV payment");
    let version = document
        .descriptor()
        .parse()
        .map_err(|()| Error::Protocol("unsupported AZV payment version"))?;
    check_profile(&header.to_element(version).map_err(invalid)?)?;
    check_profile(&group.to_element(version).map_err(invalid)?)?;
    let summenfeld = if summary.count > 1 && policy.sum {
        Some(Amount {
            value: Decimal::from_parts(summary.cents, 2)
                .map_err(|_| Error::Protocol("invalid transfer sum"))?,
            currency: "EUR".parse().expect("EUR is a currency code"),
        })
    } else {
        None
    };
    Ok(Hkaup1 {
        kontoverbindung_international: account,
        summenfeld,
        azv_pain_descriptor: document.descriptor().into(),
        azv_pain_message: document.bytes().into(),
    })
}

impl<T: Transport> Client<T> {
    /// Submits an immediate euro-denominated AZV payment or batch.
    ///
    /// Supply an externally schema-validated NURG document, not a SEPA order.
    /// The client checks debtor identity, execution date, reporting threshold,
    /// bank format and totals. Exchange-rate instructions and equivalent amounts
    /// are unsupported even when the instructed amount is EUR. Reconcile any unknown
    /// outcome before taking further action.
    pub fn send_international_transfer(
        &mut self,
        id: &AccountId,
        document: TransferDocument<'_>,
    ) -> Operation<impl Future<Output = Result<ForeignTransferReceipt, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let version = caps.negotiate(id, "HKAUP", "HIAUPS", &[1])?;
            let row = caps.account(id)?;
            if row.currency.is_some_and(|ccy| ccy.as_str() != "EUR") {
                return Err(Error::Unsupported(
                    "AZV currency conversion is not supported",
                ));
            }
            if row.limit.is_some()
                || row
                    .permissions
                    .iter()
                    .any(|p| p.transaction == "HKAUP" && p.limit.is_some())
            {
                return Err(Error::Unsupported(
                    "cannot evaluate account or transaction limit",
                ));
            }
            let bpd = caps
                .parameter("HIAUPS", version)
                .ok_or(Error::Unsupported("missing AZV parameters"))?;
            let params = policy(bpd, document.descriptor())?;
            verification::guard(self, "HKAUP")?;
            let account = self.payment_account(id).await?;
            let request = order(account, params, document)?;
            let reply = self.exchange(request).await?;
            self.confirm_mutation(receipt(reply))
        })
    }
}
