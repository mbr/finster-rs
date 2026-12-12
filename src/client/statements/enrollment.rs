//! Application for electronic statements and the associated customer declaration.

use crate::{
    client::{
        Client, Error, capabilities::AccountId, confirmation::Declaration, operation::Operation,
    },
    field::schema::codes::CustomerDecision,
    segments::{
        hi::{Hiekb1, Hiekbs1},
        hk::Hkekb1,
    },
    transport::Transport,
};

/// The exact confirmation text supplied by the bank.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnrollmentTerms {
    /// Bank-supplied content; never insert it as trusted HTML.
    pub text: String,
    /// Whether the limited FinTS confirmation-text formatting applies.
    pub structured: bool,
}

/// Receipt of an enrollment application, not proof of activation.
#[derive(Clone, Debug)]
pub struct EnrollmentSubmission {
    /// Text returned for this application.
    pub terms: EnrollmentTerms,
    /// The caller's decision if the bank required a declaration.
    pub decision: Option<CustomerDecision>,
}

/// Result of applying for electronic statements.
#[must_use = "dropping a review disables the client without notifying the bank"]
pub enum Outcome<'a, T: Transport> {
    /// The bank required no customer declaration.
    Complete(EnrollmentSubmission),
    /// The bank requires a decision on the returned terms.
    Review(Pending<'a, T>),
}

/// A single declaration bound to the application and its original dialog.
///
/// Dropping this review or the unpolled [`Operation`] returned by
/// [`Self::decide`] or [`Self::cancel`] sends nothing to the bank.
/// Further requests fail with [`Error::Poisoned`].
#[must_use = "await `decide` or `cancel`; dropping a pending review poisons the client"]
pub struct Pending<'a, T: Transport> {
    /// Declaration bound to this application.
    declaration: Declaration<'a, T>,
    /// Original terms to display and retain in the receipt.
    terms: EnrollmentTerms,
}

impl<T: Transport> Pending<'_, T> {
    /// Returns the exact terms to present to the customer.
    pub fn terms(&self) -> &EnrollmentTerms {
        &self.terms
    }

    /// Relays the customer's decision once, without resending the application.
    pub fn decide(
        self,
        decision: CustomerDecision,
    ) -> Operation<impl Future<Output = Result<EnrollmentSubmission, Error>>> {
        self.declaration.submit(
            self.terms.text.clone(),
            decision,
            EnrollmentSubmission {
                terms: self.terms,
                decision: Some(decision),
            },
        )
    }

    /// Reports [`CustomerDecision::Cancelled`] via `HKWEK` (code `3`).
    ///
    /// Like [`Self::decide`], this returns the original terms only after the
    /// bank confirms the declaration. An error disables the client; do not
    /// resubmit the application.
    pub fn cancel(self) -> Operation<impl Future<Output = Result<EnrollmentSubmission, Error>>> {
        self.decide(CustomerDecision::Cancelled)
    }
}

impl<T: Transport> Client<T> {
    /// Applies to switch one account to electronic statements.
    ///
    /// On [`Outcome::Review`], present the terms and obtain the customer's
    /// actual decision. An error after submission does not establish that the
    /// bank discarded the order.
    pub fn enroll_statements(
        &mut self,
        account: &AccountId,
    ) -> Operation<impl Future<Output = Result<Outcome<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(account, "HKEKB", "HIEKBS", &[1])?;
            self.preflight_authorization("HKEKB")?;
            let params = caps
                .parameter("HIEKBS", 1)
                .ok_or(Error::Unsupported("missing enrollment parameters"))?
                .decode_as::<Hiekbs1>()
                .map_err(Error::Decode)?;
            if params.willenserklaerung_erforderlich {
                self.statement_followup(account, "HKWEK", "HIWEKS")?;
            }
            let account = self.account_identifiers(account).await?;
            let response = self
                .exchange(Hkekb1 {
                    kontoverbindung_international: account,
                })
                .await?;
            if response.codes.iter().any(|c| {
                matches!(
                    c.message.code(),
                    "0030" | "0031" | "3000" | "3010" | "3040" | "3060"
                )
            }) {
                return Err(Error::Protocol("incomplete statement enrollment response"));
            }
            let [segment] = response.data.as_slice() else {
                return Err(Error::Protocol("expected one enrollment confirmation"));
            };
            let confirmation = segment.decode_as::<Hiekb1>().map_err(Error::Decode)?;
            let terms = EnrollmentTerms {
                text: confirmation.bestaetigungstext,
                structured: params.bestaetigungstext_strukturiert,
            };
            if params.willenserklaerung_erforderlich {
                Ok(Outcome::Review(Pending {
                    declaration: self.declaration(
                        confirmation.bestaetigungscode,
                        confirmation.auftragsreferenz,
                    ),
                    terms,
                }))
            } else {
                Ok(Outcome::Complete(EnrollmentSubmission {
                    terms,
                    decision: None,
                }))
            }
        })
    }
}
