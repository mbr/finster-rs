//! Application for electronic statements and the associated customer declaration.

use std::future::Future;

use crate::{
    client::{Client, Error, capabilities::AccountId},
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

impl<T: Transport> Client<T> {
    /// Applies to switch one account to electronic statements.
    ///
    /// When a declaration is required, `decide` must present the exact terms
    /// and obtain the customer's actual decision. The client remains borrowed
    /// until it has relayed that decision in the same dialog. An error after
    /// submission does not establish that the bank discarded the order.
    pub async fn enroll_statements<F, D>(
        &mut self,
        account: &AccountId,
        decide: F,
    ) -> Result<EnrollmentSubmission, Error>
    where
        F: FnOnce(EnrollmentTerms) -> D,
        D: Future<Output = CustomerDecision>,
    {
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
        let decision = if params.willenserklaerung_erforderlich {
            let decision = decide(terms.clone()).await;
            self.service_declaration(
                terms.text.clone(),
                confirmation.bestaetigungscode,
                confirmation.auftragsreferenz,
                decision,
            )
            .await?;
            Some(decision)
        } else {
            None
        };
        Ok(EnrollmentSubmission { terms, decision })
    }
}
