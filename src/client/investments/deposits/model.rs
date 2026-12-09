//! Term deposit selections, instructions, and bank-assigned identifiers.

use crate::{
    client::capabilities::AccountId,
    field::{
        Amount, CurrencyCode, Decimal, NationalAccount,
        schema::{
            codes::MaturityInstruction,
            layouts::{FestgeldkonditionV3, ProlongationV2, VersionDerKonditionenV1},
        },
    },
    segments::{
        hi::{Hifgas4, Hifgb4, Hifgns4},
        hk::{Hkfga4, Hkfgn4, Hkfgp4, Hkfgw4, Hkfpw4},
    },
};

/// Restricts a holdings query to one contract, an account, or all accounts.
#[derive(Clone, Debug)]
pub enum DepositScope {
    /// All contracts under the given investment account.
    Account(AccountId),
    /// One contract under the given investment account.
    Contract(AccountId, String),
    /// All holdings; supply a current account if no deposit account is known.
    All(AccountId),
}

/// One selectable bank offer, inseparable from its quotation version.
pub struct Offer {
    /// Currency requested from the bank.
    pub(super) currency: CurrencyCode,
    /// Quotation version delivered alongside this tier.
    pub(super) version: VersionDerKonditionenV1,
    /// Terms of this tier, including amount bounds and dates.
    pub(super) tier: FestgeldkonditionV3,
}

impl Offer {
    /// Returns the currency for the quoted terms.
    pub fn currency(&self) -> CurrencyCode {
        self.currency
    }

    /// Returns the bank's terms for the selected tier.
    pub fn terms(&self) -> &FestgeldkonditionV3 {
        &self.tier
    }
    /// Returns the quotation version corresponding to these terms.
    pub fn version(&self) -> &VersionDerKonditionenV1 {
        &self.version
    }
}

/// Disposition of principal at maturity.
#[derive(Clone, Copy, Debug)]
pub enum Maturity {
    /// Pay out principal.
    PayOut,
    /// Reinvest principal.
    Renew,
}

impl From<Maturity> for MaturityInstruction {
    fn from(value: Maturity) -> Self {
        match value {
            Maturity::PayOut => Self::PayOut,
            Maturity::Renew => Self::Renew,
        }
    }
}

/// Delivery of account statements.
#[derive(Clone, Copy, Debug)]
pub enum Delivery {
    /// Postal delivery.
    Mail,
    /// Collection by the customer.
    Collection,
}
impl Delivery {
    /// Returns the FinTS delivery code.
    fn code(self) -> String {
        match self {
            Self::Mail => "1",
            Self::Collection => "2",
        }
        .into()
    }
}

/// Funding and settlement instructions for a new investment.
pub struct Opening {
    /// Principal to invest.
    pub amount: Amount,
    /// Declaration that the customer is acting on their own account.
    pub own_account: bool,
    /// Disposition of principal at maturity.
    pub maturity: Maturity,
    /// Existing account for an additional tranche.
    pub existing_account: Option<NationalAccount>,
    /// Contract reference, if assigned.
    pub reference: Option<String>,
    /// Statement delivery preference.
    pub statements: Option<Delivery>,
    /// Separate account for principal at maturity.
    pub payout: Option<NationalAccount>,
    /// Separate account for interest.
    pub interest: Option<NationalAccount>,
}

/// Compares exact decimal magnitudes without rounding to currency minor units.
fn magnitude(d: Decimal) -> u128 {
    u128::from(d.coefficient()) * 10u128.pow(13 - u32::from(d.scale()))
}

impl Opening {
    /// Applies bank permissions and the quoted amount tier before submission.
    pub(super) fn request(
        self,
        debit: NationalAccount,
        offer: Offer,
        params: Hifgns4,
    ) -> Result<Hkfgn4, &'static str> {
        let p = params.parameter_festgeldneuanlage;
        let delivery = self.statements.map(Delivery::code);
        if self.existing_account.is_some() && !p.bestehendes_anlagekonto_erlaubt
            || self.payout.is_some() && !p.abweichendes_ausbuchungskonto_erlaubt
            || self.interest.is_some() && !p.abweichendes_zinsgutschriftkonto_erlaubt
            || delivery
                .as_ref()
                .is_some_and(|d| !p.kontoauszugskennzeichen.contains(d))
        {
            return Err("unsupported deposit account or delivery instruction");
        }
        if self.amount.currency != offer.currency
            || self.amount.value.coefficient() == 0
            || offer.tier.anlagebetrag_von.is_some_and(|v| {
                v.currency != self.amount.currency
                    || magnitude(v.value) > magnitude(self.amount.value)
            })
            || offer.tier.anlagebetrag_bis.is_some_and(|v| {
                v.currency != self.amount.currency
                    || magnitude(v.value) < magnitude(self.amount.value)
            })
        {
            return Err("deposit amount outside quoted tier");
        }
        Ok(Hkfgn4 {
            anlagekonto: self.existing_account,
            kontraktreferenz: self.reference,
            anlagebetrag: self.amount,
            festgeldkondition: offer.tier,
            belastungskonto: debit,
            eigene_rechnung: self.own_account,
            wiederanlagekennzeichen: self.maturity.into(),
            kontoauszugskennzeichen: delivery,
            ausbuchungskonto: self.payout,
            zinsgutschriftkonto: self.interest,
            version_der_konditionen: offer.version,
        })
    }
}

/// Next-period instructions, not a guarantee of the future interest rate.
pub struct Renewal {
    /// Requested next investment term in bank quotation units.
    pub term: u16,
    /// Principal in the next period.
    pub amount: Amount,
    /// Disposition at the end of the next period.
    pub maturity: Maturity,
}

/// Changes to settlement instructions; amount and term cannot be amended.
#[derive(Default)]
pub struct Amendment {
    /// Replacement funding account.
    pub debit: Option<NationalAccount>,
    /// Replacement maturity instruction.
    pub maturity: Option<Maturity>,
    /// Keep, clear, or replace the delivery preference.
    pub delivery: Option<Option<Delivery>>,
    /// Keep, clear, or replace the principal settlement account.
    pub payout: Option<Option<NationalAccount>>,
    /// Keep, clear, or replace the interest settlement account.
    pub interest: Option<Option<NationalAccount>>,
}

/// A bank-reported holding; mutations reuse its unmodified identifying data.
pub struct Deposit(pub(super) Hifgb4, pub(super) AccountId);
impl Deposit {
    /// Returns the bank-assigned investment account.
    pub fn account(&self) -> &NationalAccount {
        &self.0.anlagekonto
    }

    /// Returns the contract identifier within the investment account, if assigned.
    pub fn reference(&self) -> Option<&str> {
        self.0.kontraktreferenz.as_deref()
    }

    /// Returns the principal of the current investment period.
    pub fn principal(&self) -> Amount {
        self.0.anlagebetrag
    }

    /// Returns whether the bank reports a pending opening rather than an active holding.
    pub fn opening_pending(&self) -> bool {
        self.0.festgeldstatus == "2"
    }

    /// Returns instructions pending for the next period, if reported.
    pub fn pending_renewal(&self) -> Option<&ProlongationV2> {
        self.0.prolongation.as_ref()
    }

    /// Returns all current bank-reported holding details.
    pub fn details(&self) -> &Hifgb4 {
        &self.0
    }
    /// Builds an amendment, emitting unchanged values only for changeable fields.
    pub(super) fn amend(self, change: Amendment, p: Hifgas4) -> Result<Hkfga4, &'static str> {
        let h = self.0;
        if h.festgeldstatus != "1" {
            return Err("only active deposits can be amended");
        }
        if h.festgeldkondition.anlagebetrag_von.is_some_and(|minimum| {
            minimum.currency != h.anlagebetrag.currency
                || magnitude(minimum.value) > magnitude(h.anlagebetrag.value)
        }) {
            return Err("existing principal below quoted minimum");
        }
        if change.debit.is_none()
            && change.maturity.is_none()
            && change.delivery.is_none()
            && change.interest.is_none()
            && change.payout.is_none()
        {
            return Err("no changes requested");
        }
        if change.debit.is_some() && !p.belastungskonto_aenderbar
            || change.maturity.is_some() && !p.wiederanlagekennzeichen_aenderbar
            || change.delivery.is_some() && !p.kontoauszugskennzeichen_aenderbar
            || change.payout.is_some() && !p.ausbuchungskonto_aenderbar
            || change.interest.is_some() && !p.zinsgutschriftkonto_aenderbar
        {
            return Err("requested deposit amendment is not permitted");
        }
        Ok(Hkfga4 {
            anlagekonto: Some(h.anlagekonto),
            kontraktreferenz: h.kontraktreferenz,
            anlagebetrag: h.anlagebetrag,
            festgeldkondition: h.festgeldkondition,
            eigene_rechnung: h.eigene_rechnung,
            belastungskonto: p
                .belastungskonto_aenderbar
                .then(|| change.debit.unwrap_or(h.belastungskonto)),
            wiederanlagekennzeichen: p.wiederanlagekennzeichen_aenderbar.then(|| {
                change
                    .maturity
                    .map(Into::into)
                    .unwrap_or(h.wiederanlagekennzeichen)
            }),
            kontoauszugskennzeichen: if p.kontoauszugskennzeichen_aenderbar {
                change
                    .delivery
                    .map(|d| d.map(Delivery::code))
                    .unwrap_or(h.kontoauszugskennzeichen)
            } else {
                None
            },
            ausbuchungskonto: if p.ausbuchungskonto_aenderbar {
                change.payout.unwrap_or(h.ausbuchungskonto)
            } else {
                None
            },
            zinsgutschriftkonto: if p.zinsgutschriftkonto_aenderbar {
                change.interest.unwrap_or(h.zinsgutschriftkonto)
            } else {
                None
            },
        })
    }
    /// Preserves the current period's terms while specifying the next period.
    pub(super) fn renew(self, next: Renewal) -> Result<Hkfgp4, &'static str> {
        let h = self.0;
        if h.festgeldstatus != "1"
            || !(1..=999).contains(&next.term)
            || h.anlagebetrag.currency != next.amount.currency
            || next.amount.value.coefficient() == 0
        {
            return Err("invalid term, status or principal for renewal");
        }
        Ok(Hkfgp4 {
            anlagekonto: Some(h.anlagekonto),
            kontraktreferenz: h.kontraktreferenz,
            anlagebetrag: h.anlagebetrag,
            festgeldkondition: h.festgeldkondition,
            belastungskonto: h.belastungskonto,
            eigene_rechnung: h.eigene_rechnung,
            wiederanlagekennzeichen: h.wiederanlagekennzeichen,
            kontoauszugskennzeichen: h.kontoauszugskennzeichen,
            ausbuchungskonto: h.ausbuchungskonto,
            zinsgutschriftkonto: h.zinsgutschriftkonto,
            version_der_konditionen: h.version_der_konditionen,
            prolongation: ProlongationV2 {
                prolongationslaufzeit: next.term.into(),
                anlagebetrag_neu: next.amount,
                wiederanlagekennzeichen_bei_prolongation: next.maturity.into(),
            },
        })
    }
    /// Revokes only a pending opening identified by its bank-assigned account.
    pub(super) fn revoke_opening(self) -> Result<Hkfgw4, &'static str> {
        let h = self.0;
        if h.festgeldstatus != "2" {
            return Err("opening is no longer pending");
        }
        Ok(Hkfgw4 {
            anlagekonto: h.anlagekonto,
            kontraktreferenz: h.kontraktreferenz,
            anlagebetrag: h.anlagebetrag,
            festgeldkondition: h.festgeldkondition,
            belastungskonto: h.belastungskonto,
            eigene_rechnung: h.eigene_rechnung,
            wiederanlagekennzeichen: h.wiederanlagekennzeichen,
            kontoauszugskennzeichen: h.kontoauszugskennzeichen,
            ausbuchungskonto: h.ausbuchungskonto,
            zinsgutschriftkonto: h.zinsgutschriftkonto,
            version_der_konditionen: h.version_der_konditionen,
        })
    }
    /// Reproduces the bank-reported pending renewal rather than guessing it.
    pub(super) fn revoke_renewal(self) -> Result<Hkfpw4, &'static str> {
        let h = self.0;
        Ok(Hkfpw4 {
            anlagekonto: h.anlagekonto,
            kontraktreferenz: h.kontraktreferenz,
            anlagebetrag: h.anlagebetrag,
            festgeldkondition: h.festgeldkondition,
            belastungskonto: h.belastungskonto,
            eigene_rechnung: h.eigene_rechnung,
            wiederanlagekennzeichen: h.wiederanlagekennzeichen,
            kontoauszugskennzeichen: h.kontoauszugskennzeichen,
            ausbuchungskonto: h.ausbuchungskonto,
            zinsgutschriftkonto: h.zinsgutschriftkonto,
            version_der_konditionen: h.version_der_konditionen,
            prolongation: h.prolongation.ok_or("no pending renewal on this holding")?,
        })
    }
}
