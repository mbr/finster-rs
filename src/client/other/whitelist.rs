//! Manages the user's trusted beneficiaries (FinTS C.11.4).

use super::{acknowledge, dtazv, next_page, records};
use crate::{
    client::Error,
    dialog::request::ResponseSegments,
    field::{
        BankId, Bic, Iban,
        schema::layouts::{
            KontoverbindungInternationalV1, ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
        },
    },
    segments::{hi, hk},
};

/// Identifies the beneficiary and determines whether BIC is mandatory.
#[derive(Clone, Debug)]
pub enum AllowlistBeneficiary {
    /// A consumer's beneficiary account, optionally qualified by BIC.
    Consumer {
        /// International account number.
        iban: Iban,
        /// Bank identifier.
        bic: Option<Bic>,
    },
    /// A non-consumer's beneficiary account, including the required BIC.
    NonConsumer {
        /// International account number.
        iban: Iban,
        /// Bank identifier.
        bic: Bic,
    },
}

impl AllowlistBeneficiary {
    /// Forms the international beneficiary account without domestic identifiers.
    fn account(&self) -> Result<KontoverbindungInternationalV1, Error> {
        let (iban, bic) = match self {
            Self::Consumer { iban, bic } => (iban, bic.clone()),
            Self::NonConsumer { iban, bic } => (iban, Some(bic.clone())),
        };
        if !dtazv::iban(iban.as_str().as_bytes())
            || bic
                .as_ref()
                .is_some_and(|b| !dtazv::bic(b.as_str().as_bytes()))
        {
            return Err(Error::Protocol("invalid allowlist beneficiary IBAN or BIC"));
        }
        Ok(KontoverbindungInternationalV1 {
            iban: Some(iban.clone()),
            bic,
            konto_depotnummer: None,
            unterkontomerkmal: None,
            kreditinstitutskennung: None,
        })
    }
}

/// Preserves the international and optional domestic bank identifiers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllowlistAccount {
    /// Bank-reported IBAN.
    pub iban: Option<Iban>,
    /// Bank-reported BIC.
    pub bic: Option<Bic>,
    /// Domestic account number.
    pub number: Option<String>,
    /// Domestic subaccount identifier.
    pub subaccount: Option<String>,
    /// Domestic institution identifier.
    pub bank: Option<BankId>,
}

impl From<KontoverbindungInternationalV1> for AllowlistAccount {
    fn from(a: KontoverbindungInternationalV1) -> Self {
        Self {
            iban: a.iban,
            bic: a.bic,
            number: a.konto_depotnummer,
            subaccount: a.unterkontomerkmal,
            bank: a.kreditinstitutskennung,
        }
    }
}

impl From<AllowlistAccount> for KontoverbindungInternationalV1 {
    fn from(a: AllowlistAccount) -> Self {
        Self {
            iban: a.iban,
            bic: a.bic,
            konto_depotnummer: a.number,
            unterkontomerkmal: a.subaccount,
            kreditinstitutskennung: a.bank,
        }
    }
}

/// Describes one entry returned by the bank, including its opaque identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllowlistEntry {
    /// Technical identifier required for amendment and deletion.
    pub id: String,
    /// Display name, when supplied.
    pub name: Option<String>,
    /// Beneficiary's SEPA name, when supplied.
    pub beneficiary_name: Option<String>,
    /// Complete beneficiary account as returned, including domestic identifiers.
    pub account: Option<AllowlistAccount>,
}

impl From<hi::Hipwb1> for AllowlistEntry {
    fn from(value: hi::Hipwb1) -> Self {
        Self {
            id: value.technische_kennung,
            name: value.name_whitelisteintrag,
            beneficiary_name: value.sepaname_beguenstigter,
            account: value
                .kontoverbindung_international_beguenstigter
                .map(Into::into),
        }
    }
}

impl From<hi::Hipwb2> for AllowlistEntry {
    fn from(value: hi::Hipwb2) -> Self {
        Self {
            id: value.technische_kennung,
            name: Some(value.name_whitelisteintrag),
            beneficiary_name: Some(value.sepaname_beguenstigter),
            account: Some(value.kontoverbindung_international_beguenstigter.into()),
        }
    }
}

/// Binds a bank-reported entry to its account and dialog for later mutations.
#[derive(Clone, Debug)]
pub struct ListedBeneficiary {
    /// Immutable data as received.
    data: AllowlistEntry,
    /// Snapshot in which the technical identifier was observed.
    snapshot: u128,
    /// Account sent on the inventory request, if any.
    scope: Option<crate::client::capabilities::AccountId>,
}

impl ListedBeneficiary {
    /// Borrows the reported details without altering the bank's deletion echo.
    pub fn entry(&self) -> &AllowlistEntry {
        &self.data
    }
}

/// Supplies replacement values for fields permitted by the bank.
#[derive(Clone, Debug, Default)]
pub struct AllowlistChanges {
    /// New entry name.
    pub name: Option<String>,
    /// New SEPA beneficiary name.
    pub beneficiary_name: Option<String>,
    /// New beneficiary account.
    pub beneficiary: Option<AllowlistBeneficiary>,
}

/// Distinguishes receipt of an instruction from confirmation of its execution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllowlistStatus {
    /// Bank accepted the instruction without confirming execution.
    Accepted,
    /// Bank confirmed the change or deletion.
    Executed,
}

/// Requires an unambiguous acknowledgement for a feedback-only operation.
fn status(response: &ResponseSegments) -> Result<AllowlistStatus, Error> {
    if !response.data.is_empty() {
        return Err(Error::Protocol(
            "unexpected allowlist mutation data; do not resubmit",
        ));
    }
    acknowledge(response)?;
    if response.codes.iter().any(|r| r.message.code() == "0020") {
        Ok(AllowlistStatus::Executed)
    } else if response.codes.iter().any(|r| r.message.code() == "0010") {
        Ok(AllowlistStatus::Accepted)
    } else {
        Err(Error::Protocol("missing allowlist instruction status"))
    }
}

/// Collects one bank page, distinguishing an empty inventory from missing data.
fn entries(response: &ResponseSegments, version: u16) -> Result<Vec<AllowlistEntry>, Error> {
    let rows: Vec<AllowlistEntry> = match version {
        1 => records::<hi::Hipwb1>(response)?
            .into_iter()
            .map(Into::into)
            .collect(),
        2 => records::<hi::Hipwb2>(response)?
            .into_iter()
            .map(Into::into)
            .collect(),
        _ => return Err(Error::Unsupported("unsupported allowlist version")),
    };
    if rows.is_empty() != response.codes.iter().any(|r| r.message.code() == "3010") {
        return Err(Error::Protocol("inconsistent allowlist inventory response"));
    }
    Ok(rows)
}

/// Dispatches requests whose versioned codecs have identical field names.
macro_rules! exchange_versioned {
    ($client:ident, $version:expr, $one:ident, $two:ident, {$($field:ident: $value:expr),* $(,)?}) => {
        match $version {
            1 => $client.exchange(hk::$one { $($field: $value),* }).await,
            2 => $client.exchange(hk::$two { $($field: $value),* }).await,
            _ => Err(Error::Unsupported("unsupported allowlist version")),
        }
    };
}

mod methods;
#[cfg(test)]
mod tests;

/// Builds a single-entry deletion; never substitutes a bulk delete.
fn deletion(
    parameters: &ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
    own: Option<KontoverbindungInternationalV1>,
    entry: &AllowlistEntry,
) -> Option<hk::Hkpwl1> {
    let (name, beneficiary, account) = if parameters.senden_der_whitelistdaten_erforderlich {
        (
            Some(entry.name.clone()?),
            Some(entry.beneficiary_name.clone()?),
            Some(entry.account.clone()?.into()),
        )
    } else {
        (None, None, None)
    };
    Some(hk::Hkpwl1 {
        kontoverbindung_international_auftraggeber: own,
        technische_kennung: entry.id.clone(),
        name_whitelisteintrag: name,
        sepaname_beguenstigter: beneficiary,
        kontoverbindung_international_beguenstigter: account,
        alle_eintraege: (parameters.alle_eintraege_loeschen_erlaubt
            && !parameters.senden_der_whitelistdaten_erforderlich)
            .then_some(false),
    })
}
