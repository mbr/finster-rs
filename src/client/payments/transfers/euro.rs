//! Single immediate SEPA transfers without caller-supplied XML.

mod xml;

use super::{Single, TransferReceipt, document::TransferDocument, policy::Policy, receipt};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        operation::{Guard, Operation},
        other::dtazv,
        payments::verification::{
            self,
            paired::{Checked, Verified},
        },
    },
    field::{Bic, Iban},
    segments::hi::Hiupd6,
    transport::Transport,
};

/// One immediate EUR payment. The bank determines the booking date.
pub struct EuroTransfer<'a> {
    /// Validated creditor account.
    iban: &'a Iban,
    /// Recipient name as provided for verification.
    name: &'a str,
    /// Exact minor units.
    cents: u64,
    /// Unstructured remittance information.
    purpose: Option<&'a str>,
    /// Whether only an instant transfer is acceptable.
    instant: bool,
}

/// Restricts payment text to printable SEPA characters without transliteration.
fn valid_text(text: &str, max: usize) -> bool {
    !text.is_empty()
        && text.trim() == text
        && text.chars().count() <= max
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " /-?:().,'+äöüÄÖÜß&".contains(c))
}

/// Checks the German domestic layout in addition to the international checksum.
fn valid_iban(iban: &Iban) -> bool {
    iban.has_valid_checksum()
        && iban
            .as_str()
            .strip_prefix("DE")
            .is_none_or(|digits| digits.len() == 20 && digits.bytes().all(|b| b.is_ascii_digit()))
}

impl<'a> EuroTransfer<'a> {
    /// Checks the IBAN checksum, name (up to 70 characters), amount in cents
    /// (1 through 99,999,999,999) and optional purpose (up to 140 characters).
    /// Names and purposes use the basic SEPA repertoire plus German letters
    /// and `&`. No field is rounded, truncated or transliterated.
    pub fn new(
        iban: &'a Iban,
        name: &'a str,
        cents: u64,
        purpose: Option<&'a str>,
    ) -> Result<Self, Error> {
        if !valid_iban(iban) {
            return Err(Error::Unsupported("invalid recipient IBAN"));
        }
        if !valid_text(name, 70) {
            return Err(Error::Unsupported(
                "invalid recipient name (maximum 70 characters)",
            ));
        }
        if !(1..=99_999_999_999).contains(&cents) {
            return Err(Error::Unsupported("amount outside SEPA transfer range"));
        }
        if purpose.is_some_and(|s| !valid_text(s, 140)) {
            return Err(Error::Unsupported(
                "invalid purpose (maximum 140 characters)",
            ));
        }
        Ok(Self {
            iban,
            name,
            cents,
            purpose,
            instant: false,
        })
    }

    /// Requests an instant payment (`HKIPZ`) instead of a regular transfer.
    /// Never authorizes conversion to regular SEPA if instant payment fails.
    #[must_use]
    pub fn instant(mut self) -> Self {
        self.instant = true;
        self
    }

    /// Binds the XML to the bank's selected account and negotiated layout.
    fn encode(
        &self,
        account: &Hiupd6,
        iban: &Iban,
        bic: &Bic,
        formats: &[String],
    ) -> Result<(&'static str, Vec<u8>), Error> {
        let descriptor = [xml::PAIN_09, xml::PAIN_03]
            .into_iter()
            .find(|f| formats.iter().any(|s| s == f))
            .ok_or(Error::Unsupported(
                "no supported SEPA credit transfer format",
            ))?;
        if !valid_iban(iban) || !dtazv::bic(bic.as_str().as_bytes()) {
            return Err(Error::Protocol("invalid debtor IBAN or BIC"));
        }
        let name = account.holder.trim();
        if !valid_text(name, 70) {
            return Err(Error::Unsupported("invalid debtor name"));
        }
        let bytes = xml::Payment {
            instant: self.instant,
            debtor_name: name,
            debtor_iban: iban.as_str(),
            debtor_bic: bic.as_str(),
            creditor_name: self.name,
            creditor_iban: self.iban.as_str(),
            cents: self.cents,
            purpose: self.purpose,
        }
        .encode(descriptor)
        .map_err(Error::Unsupported)?;
        Ok((descriptor, bytes))
    }
}

/// Result of the bank's initial handling of a single payment.
#[must_use]
pub enum Outcome<'a, T: Transport> {
    /// The bank responded to the payment. Check the receipt for rejection,
    /// pending status or instructions to request an instant payment update.
    Accepted(TransferReceipt),
    /// The bank waived the payee check and authorization. Inspect the receipt
    /// and reconcile the transfer; this is neither a match nor a rejection.
    Unverified(TransferReceipt),
    /// The payee matched but the bank invalidated the original challenge.
    Review(MatchReview<'a, T>),
}

/// One exact payee match that the bank requires the caller to confirm.
/// Dropping this value leaves the dialog unusable and sends no confirmation.
#[must_use]
pub struct MatchReview<'a, T: Transport> {
    /// The dialog in which the VOP-ID was issued.
    client: &'a mut Client<T>,
    /// Exclusive reservation until the decision is resolved.
    guard: Guard,
    /// Immutable payment bytes and the bank's verification result.
    verified: Box<Verified>,
}

impl<T: Transport> MatchReview<'_, T> {
    /// Returns the separate bank disclosure to show as untrusted text.
    pub fn disclosure(&self) -> Option<&str> {
        self.verified.result.disclosure.as_deref()
    }

    /// Returns all report notices to show as untrusted text, in bank order.
    pub fn group_notices(&self) -> &[String] {
        &self.verified.group_notices
    }

    /// Confirms an exact match only with the disclosure and all report notices
    /// the customer explicitly acknowledged, in order and without trimming.
    /// Sends the bank's verification ID together with the original payment and
    /// requests a fresh authorization. The bank may execute immediately.
    pub fn confirm_after_review(
        self,
        disclosure: Option<&str>,
        group_notices: &[String],
    ) -> Operation<impl Future<Output = Result<TransferReceipt, Error>>> {
        let acknowledged = disclosure == self.disclosure() && group_notices == self.group_notices();
        self.guard.resume(async move {
            if !acknowledged {
                return Err(Error::Unsupported(
                    "payee notices differ from consent; no confirmation sent",
                ));
            }
            let (job, version) = self.verified.payment.identity();
            let response = self.client.confirm_payment(*self.verified).await?;
            receipt(job, version, None, response)
        })
    }
}

impl<T: Transport> Client<T> {
    /// Sends one regular (`HKCCS`) or [instant](EuroTransfer::instant) EUR
    /// transfer using the account's primary holder name and verified IBAN and BIC.
    ///
    /// Requests verification when required by the bank. Returns a
    /// [`MatchReview`] only on an exact match requiring separate consent.
    /// A mismatch cannot be overridden.
    /// A bank may execute immediately, even without returning a payee result
    /// ([`Outcome::Unverified`]). Never resubmit based on a missing check.
    /// The receipt confirms submission, not settlement. On `3045`, wait for
    /// [`Self::instant_transfer_status_delay`] before querying
    /// [`Self::instant_transfer_status`] with the returned order ID. On `3046`
    /// or any uncertain outcome, check bank records before retrying.
    pub fn send_euro_transfer<'a>(
        &'a mut self,
        account: &AccountId,
        transfer: EuroTransfer<'_>,
    ) -> Operation<impl Future<Output = Result<Outcome<'a, T>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let (job, parameter, versions): (_, _, &[u16]) = if transfer.instant {
                ("HKIPZ", "HIIPZS", &[1, 2])
            } else {
                ("HKCCS", "HICCSS", &[1])
            };
            let version = caps.negotiate(account, job, parameter, versions)?;
            let segment = caps
                .parameter(parameter, version)
                .ok_or(Error::Unsupported("missing transfer parameters"))?;
            let policy = Policy::decode(job, version, segment)?;
            let verification = verification::request(caps, job)?;
            let formats = if policy.formats.is_empty() {
                self.pain_formats()?
            } else {
                policy.formats.clone()
            };
            let k = self.payment_account(account).await?;
            let iban = k
                .iban
                .as_ref()
                .ok_or(Error::Protocol("missing debtor IBAN"))?;
            let bic = k
                .bic
                .as_ref()
                .ok_or(Error::Protocol("missing debtor BIC"))?;
            let row = self.capabilities().account(account)?;
            let (descriptor, bytes) = transfer.encode(row, iban, bic, &formats)?;
            let doc = TransferDocument::new(descriptor, &bytes)?;
            self.validate_credit(account, job, &policy, &k, doc)?;
            let payment = Single::new(job, version, k, doc, policy.conversion)?;
            let response = match verification {
                None => self.send_single(payment).await?,
                Some(check) => match self.check_payment(check, payment).await? {
                    Checked::Submitted(response) => response,
                    Checked::Waived(response) => {
                        let receipt = receipt(job, version, None, response)?;
                        self.activate();
                        return Ok(Outcome::Unverified(receipt));
                    }
                    Checked::Review(verified) => {
                        let guard = self.steps.suspend();
                        return Ok(Outcome::Review(MatchReview {
                            client: self,
                            guard,
                            verified,
                        }));
                    }
                },
            };
            self.confirm_mutation(receipt(job, version, None, response))
                .map(Outcome::Accepted)
        })
    }
}
