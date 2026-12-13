//! Foreign payments without a reporting part (FinTS C.5.3).

use crate::{
    client::{
        Client, Error, capabilities::AccountId, operation::Operation, payments::verification,
    },
    dialog::request::ResponseSegments,
    field::{Amount, CountryCode, Iban, NationalAccount},
    transport::Transport,
};

mod pain;
#[cfg(test)]
mod tests;
use crate::segments::{hi::Hiaoms2, hk::Hkaom2};

/// Positive job-level receipt; acceptance is not evidence of settlement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ForeignTransferReceipt {
    /// Bank returned 3710: notify the payer of Bundesbank reporting obligations.
    pub reporting_notice: bool,
}

/// Requires a referenced receipt in addition to any reporting warning.
fn receipt(mut reply: ResponseSegments) -> Result<ForeignTransferReceipt, Error> {
    if !reply.data.is_empty() {
        return Err(Error::Protocol(
            "unexpected foreign transfer data; do not resubmit",
        ));
    }
    let mut reporting_notice = false;
    reply.codes.retain(|entry| {
        let notice = entry.message.code() == "3710";
        reporting_notice |= notice;
        !notice
    });
    super::acknowledge(&reply)?;
    Ok(ForeignTransferReceipt { reporting_notice })
}

impl<T: Transport> Client<T> {
    /// Sends one IBAN-addressed euro payment using the legacy HKAOM workflow.
    ///
    /// Requires an identified German EUR account and explicit destination terms.
    /// No fallback to a different payment format or retry is attempted. If a
    /// submitted order is not acknowledged, reconcile it with the bank first.
    pub fn send_foreign_transfer_without_report(
        &mut self,
        id: &AccountId,
        transfer: ForeignTransfer,
    ) -> Operation<impl Future<Output = Result<ForeignTransferReceipt, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let v = caps.negotiate(id, "HKAOM", "HIAOMS", &[2])?;
            let bpd = caps
                .parameter("HIAOMS", v)
                .ok_or(Error::Unsupported("missing foreign transfer parameters"))?
                .decode_as::<Hiaoms2>()
                .map_err(Error::Decode)?;
            let row = caps.account(id)?;
            if row.limit.is_some()
                || row
                    .permissions
                    .iter()
                    .any(|p| p.transaction == "HKAOM" && p.limit.is_some())
            {
                return Err(Error::Unsupported(
                    "cannot evaluate account or transaction limit",
                ));
            }
            if !row.currency.is_some_and(|c| c.as_str() == "EUR") {
                return Err(Error::Unsupported(
                    "ordering account must be denominated in EUR",
                ));
            }
            let account = row
                .account
                .as_ref()
                .filter(|a| {
                    a.bank.country == CountryCode::GERMANY && a.bank.validate_german_blz().is_ok()
                })
                .ok_or(Error::Unsupported("missing German ordering account"))?;
            verification::guard(self, "HKAOM")?;
            let order = transfer
                .order(account.clone(), &bpd)
                .map_err(Error::Unsupported)?;
            let reply = self.exchange(order).await?;
            self.confirm_mutation(receipt(reply))
        })
    }
}

/// A shared-fee euro payment without a Bundesbank reporting part.
#[derive(Clone, Debug)]
pub struct ForeignTransfer {
    /// Ordering customer's name and address.
    pub sender: String,
    /// Beneficiary's unspaced IBAN.
    pub iban: Iban,
    /// Beneficiary bank name and address.
    pub bank: String,
    /// Beneficiary name and address.
    pub beneficiary: String,
    /// Positive euro amount within the supported reporting threshold.
    pub amount: Amount,
    /// Optional remittance information.
    pub purpose: Option<String>,
}

/// Maps a checked IBAN to the numeric destination used in HIAOMS.
fn destination(iban: &str) -> Option<&'static str> {
    let (country, length) = match iban.get(..2)? {
        "AT" => ("040", 20),
        "BE" => ("056", 16),
        "ES" => ("724", 24),
        "FI" => ("246", 18),
        "FR" => ("250", 27),
        "GR" => ("300", 27),
        "IE" => ("372", 22),
        "IT" => ("380", 27),
        "LU" => ("442", 20),
        "NL" => ("528", 18),
        "PT" => ("620", 25),
        _ => return None,
    };
    if iban.len() != length || !iban.as_bytes()[2..4].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let bytes = iban.as_bytes();
    let mut remainder = 0u32;
    for &byte in bytes[4..].iter().chain(&bytes[..4]) {
        remainder = match byte {
            b'0'..=b'9' => remainder * 10 + u32::from(byte - b'0'),
            b'A'..=b'Z' => remainder * 100 + u32::from(byte - b'A' + 10),
            _ => return None,
        } % 97;
    }
    (remainder == 1).then_some(country)
}

impl ForeignTransfer {
    /// Checks the country-specific HIAOMS restrictions before building an order.
    fn order(self, account: NationalAccount, bpd: &Hiaoms2) -> Result<Hkaom2, &'static str> {
        if bpd.maximale_anzahl_auftraege == 0 || bpd.anzahl_signaturen_mindestens > 1 {
            return Err("bank does not permit a single-signature foreign transfer");
        }
        let params = &bpd.parameter_auslandsueberweisung_ohne_meldeteil;
        let country = destination(self.iban.as_str()).ok_or("unsupported destination IBAN")?;
        if !params.ibanangabe_moeglich {
            return Err("bank does not accept a beneficiary IBAN");
        }
        let value = self.amount.value;
        if self.amount.currency.as_str() != "EUR"
            || value.scale() > 2
            || value.coefficient() == 0
            || value.coefficient() > 12_500 * 10u64.pow(u32::from(value.scale()))
        {
            return Err("foreign transfer requires a positive euro amount at or below 12500 EUR");
        }
        let mut rows = params
            .laenderinformation_auslandsueberweisung_ohne_meldeteil
            .iter()
            .map(|row| row.split(';'))
            .filter(|fields| fields.clone().next() == Some(country));
        let mut limits = rows.next().ok_or("destination not advertised")?.skip(1);
        if rows.next().is_some() {
            return Err("ambiguous destination parameters");
        }
        for text in [
            Some(self.sender.as_str()),
            Some(self.bank.as_str()),
            Some(self.beneficiary.as_str()),
            self.purpose.as_deref(),
        ] {
            let limit = limits
                .next()
                .filter(|s| !s.is_empty() && s.len() <= 3 && s.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or("invalid destination length limit")?;
            if text.is_some_and(|s| {
                s.trim().is_empty()
                    || s.len() > limit.min(140)
                    || !s
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b" /-?:().,'+".contains(&b))
            }) {
                return Err("foreign transfer text outside permitted length or repertoire");
            }
        }
        // Optional amount groups in this subformat are not FinTS wire groups.
        // Do not infer their encoding or ignore a bank-imposed maximum.
        if limits.enumerate().any(|(i, s)| i >= 2 || !s.is_empty()) {
            return Err("unsupported destination amount restriction");
        }
        Ok(Hkaom2 {
            kontoverbindung_auftraggeber: account,
            auftraggebername_azv: self.sender,
            kontoverbindung_empfaenger: None,
            iban_empfaenger: Some(self.iban),
            institutsname_empfaenger_azv: self.bank,
            empfaengername_azv: self.beneficiary,
            betrag: self.amount,
            kostentraeger: "2".into(),
            verwendungszweck_azv: self.purpose,
        })
    }
}
