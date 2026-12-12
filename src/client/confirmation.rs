//! Confirmation and receipt continuations for immediately preceding bank replies.

use super::{Client, Error, operation::Operation, session::State};
use crate::{
    dialog::request::{ResponseSegments, Severity},
    field::schema::codes::CustomerDecision,
    segments::hk::{Hkqtg1, Hkwek1},
    transport::Transport,
};

/// Requires an affirmative business disposition, not just credential validation.
pub(super) fn check_accepted(reply: &ResponseSegments) -> Result<(), Error> {
    if !reply
        .codes
        .iter()
        .any(|c| matches!(c.message.code(), "0010" | "0020"))
        || reply.codes.iter().any(|c| {
            matches!(c.message.code(), "0030" | "0031")
                || matches!(c.severity, Severity::Warning | Severity::Error)
        })
    {
        return Err(Error::Protocol(
            "service order not confirmed; check its status before resubmitting",
        ));
    }
    Ok(())
}

/// Confirms a follow-up whose only result is order feedback.
pub(super) fn status_only(reply: &ResponseSegments) -> Result<(), Error> {
    if !reply.data.is_empty() {
        return Err(Error::Protocol("unexpected service continuation data"));
    }
    check_accepted(reply)
}

/// Binds the customer's decision to the exact code or text supplied by the bank.
fn declaration(
    text: String,
    code: Option<Vec<u8>>,
    reference: Option<String>,
    decision: CustomerDecision,
) -> Hkwek1 {
    Hkwek1 {
        ergebnis_kundeninteraktion: decision,
        bestaetigungstext: code.is_none().then_some(text),
        bestaetigungscode: code,
        auftragsreferenz: reference,
    }
}

impl<T: Transport> Client<T> {
    /// Acknowledges the immediately preceding reply after scope-specific preflight.
    pub(super) async fn service_receipt(&mut self, code: Option<Vec<u8>>) -> Result<(), Error> {
        status_only(
            &self
                .exchange(Hkqtg1 {
                    quittungscode: code,
                })
                .await?,
        )
    }

    /// Reserves the next message for this declaration after scope-specific checks.
    pub(super) fn declaration(
        &mut self,
        code: Option<Vec<u8>>,
        reference: Option<String>,
    ) -> Declaration<'_, T> {
        self.state = State::Poisoned;
        Declaration {
            client: self,
            code,
            reference,
        }
    }
}

/// The sole continuation that can reactivate a dialog awaiting HKWEK.
pub(super) struct Declaration<'a, T: Transport> {
    /// Original dialog, disabled if the declaration is abandoned.
    client: &'a mut Client<T>,
    /// Bank evidence to send instead of the text, when supplied.
    code: Option<Vec<u8>>,
    /// Reference linking the decision to the preceding order.
    reference: Option<String>,
}

impl<T: Transport> Declaration<'_, T> {
    /// Releases the typed receipt only after the bank confirms the declaration.
    pub(super) fn submit<R>(
        self,
        text: String,
        decision: CustomerDecision,
        receipt: R,
    ) -> Operation<impl Future<Output = Result<R, Error>>> {
        self.client.steps.clone().run(async move {
            let request = declaration(text, self.code, self.reference, decision);
            self.client.activate();
            self.client
                .exchange(request)
                .await
                .and_then(|reply| status_only(&reply))
                .inspect_err(|_| self.client.state = State::Poisoned)?;
            Ok(receipt)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{declaration, status_only};
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        field::schema::codes::CustomerDecision,
        parse_message,
        segments::hi::{Hiapn1, Hiekb1},
        wire::writer::MessageWriter,
    };

    #[test]
    fn credential_validation_is_not_a_business_acknowledgement() {
        let mut reply = ResponseSegments::new();
        reply
            .codes
            .push(ResponseCode::new("0900".into(), "TAN OK".into()));
        assert!(status_only(&reply).is_err());
        reply
            .codes
            .push(ResponseCode::new("0020".into(), "Done".into()));
        assert!(status_only(&reply).is_ok());
        reply
            .codes
            .push(ResponseCode::new("3040".into(), "Partial".into()));
        assert!(status_only(&reply).is_err());
    }

    #[test]
    fn declaration_uses_only_the_bank_requested_evidence() {
        let terms =
            parse_message(b"HIEKB:4:1:3+Read?+this+@3@\x00'++ref'").expect("enrollment reply");
        let t = terms[0].decode_as::<Hiekb1>().expect("coded terms");
        let d = declaration(
            t.bestaetigungstext,
            t.bestaetigungscode,
            t.auftragsreferenz,
            CustomerDecision::Rejected,
        );
        let mut wire = Vec::new();
        MessageWriter::new(&mut wire)
            .write_payload(3, None, &d)
            .expect("coded declaration");
        assert_eq!(wire, b"HKWEK:3:1+2++@3@\x00'++ref'");
        let terms = parse_message(b"HIAPN:5:1:3+Read?+this'").expect("subscription reply");
        let t = terms[0].decode_as::<Hiapn1>().expect("plain terms");
        let d = declaration(
            t.bestaetigungstext,
            t.bestaetigungscode,
            t.auftragsreferenz,
            CustomerDecision::Cancelled,
        );
        assert_eq!(d.bestaetigungstext.as_deref(), Some("Read+this"));
        assert!(d.bestaetigungscode.is_none());
    }
}
