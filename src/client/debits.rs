//! Collects and administers SEPA direct debits and merchant card payments.

use std::collections::HashSet;

use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        payments::transfers::{accepted, single_confirmation},
    },
    dialog::request::ResponseSegments,
    field::{Bic, schema::layouts::KontoverbindungInternationalV1},
    segments::{
        SegmentPayload,
        hi::{Hispas1, Hispas2, Hispas3},
    },
    transport::Transport,
};

pub mod bulk;
pub mod card;
pub mod document;
pub mod objections;
pub mod recurring;
pub mod single;

/// Keeps account, mandate and receipt data out of diagnostic output.
macro_rules! redacted_debug {
    ($module:ident::$type:ident $(<$param:ident>)?) => {
        impl $(<$param>)? std::fmt::Debug for $module::$type $(<$param>)? {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($type)).finish_non_exhaustive()
            }
        }
    };
}

redacted_debug!(document::Pain008Metadata);
redacted_debug!(document::Mandate);
redacted_debug!(bulk::DebitBatchConfirmation);
redacted_debug!(recurring::RecurringDebitReceipt<R>);

impl<T: Transport> Client<T> {
    /// Completes the authenticated account's IBAN with a known BIC.
    fn debit_account(
        &self,
        id: &AccountId,
        bic: &Bic,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        let iban = self
            .capabilities()
            .account(id)?
            .iban
            .clone()
            .ok_or(Error::Unsupported("no IBAN in user account parameters"))?;
        Ok(KontoverbindungInternationalV1 {
            iban: Some(iban),
            bic: Some(bic.clone()),
            konto_depotnummer: None,
            unterkontomerkmal: None,
            kreditinstitutskennung: None,
        })
    }

    /// Decodes parameters for the selected request layout.
    fn debit_parameter<P: SegmentPayload>(&self) -> Result<P, Error> {
        self.capabilities()
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported("missing direct debit parameters"))?
            .decode_as::<P>()
            .map_err(Error::Decode)
    }

    /// Applies a job's permitted fallback to the general SEPA profile list.
    fn debit_formats(&self, local: Vec<String>) -> Result<Vec<String>, Error> {
        if !local.is_empty() {
            return Ok(local);
        }
        let version = self
            .capabilities()
            .parameters("HISPAS")
            .map(|s| s.version())
            .max();
        let formats = match version {
            Some(3) => {
                self.debit_parameter::<Hispas3>()?
                    .parameter_sepakontoverbindung_anfordern
                    .unterstuetzte_sepadatenformate
            }
            Some(2) => {
                self.debit_parameter::<Hispas2>()?
                    .parameter_sepakontoverbindung_anfordern
                    .unterstuetzte_sepadatenformate
            }
            Some(1) => {
                self.debit_parameter::<Hispas1>()?
                    .parameter_sepakontoverbindung_anfordern
                    .unterstuetzte_sepadatenformate
            }
            _ => {
                return Err(Error::Unsupported(
                    "no supported general SEPA parameter layout",
                ));
            }
        };
        if formats.is_empty() {
            return Err(Error::Unsupported("bank returned no SEPA profiles"));
        }
        Ok(formats)
    }
}

/// Tracks continuation points for one inventory query.
#[derive(Default)]
struct Pages {
    /// Points already requested, including nonadjacent repetitions.
    seen: HashSet<String>,
}

impl Pages {
    /// Returns only an unambiguous continuation from referenced feedback.
    fn next(&mut self, response: &ResponseSegments) -> Result<Option<String>, Error> {
        let mut no_entries = false;
        for entry in &response.codes {
            match entry.message.code() {
                "3010" => no_entries = true,
                "0010" | "0020" | "3040" | "3042" | "3043" => (),
                _ => return Err(Error::Protocol("debit inventory status requires review")),
            }
        }
        let next = super::pages::next(response, &mut self.seen, 1023)?;
        if no_entries && (next.is_some() || !response.data.is_empty()) {
            return Err(Error::Protocol("contradictory empty debit inventory"));
        }
        if !no_entries && next.is_none() && response.data.is_empty() {
            return Err(Error::Protocol("missing debit inventory reply"));
        }
        Ok(next)
    }
}

/// Requires an explicit order receipt, never inferred from global success.
fn require_acceptance(response: &ResponseSegments) -> Result<(), Error> {
    accepted(response, &["3030"]).map(|_| ())
}

/// Validates the complete debit receipt, including job-specific reference advice.
fn receipt<P: SegmentPayload>(response: &ResponseSegments) -> Result<P, Error> {
    if matches!(P::TYPE, "HIDSE" | "HIDSC" | "HIDMC") {
        accepted(response, &["3030", "3070"])?;
    } else {
        require_acceptance(response)?;
    }
    single_confirmation(response)
}

#[cfg(test)]
mod tests {
    use super::{Pages, receipt, require_acceptance};
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        parse_message,
        segments::hi,
    };

    /// Builds feedback with an optional continuation parameter.
    fn entry(code: &str, parameter: Option<&str>) -> ResponseCode {
        let mut status = ResponseCode::new(code.into(), "Bank status".into());
        status.parameters = parameter.into_iter().map(str::to_owned).collect();
        status
    }

    #[test]
    fn empty_inventory_requires_explicit_nonconflicting_feedback() {
        let mut response = ResponseSegments::new();
        response.codes = vec![entry("0020", None)];
        assert!(Pages::default().next(&response).is_err());
        response.codes.push(entry("3010", None));
        assert!(
            Pages::default()
                .next(&response)
                .expect("empty inventory")
                .is_none()
        );
        response.codes.push(entry("3040", Some("c")));
        assert!(Pages::default().next(&response).is_err());
    }

    #[test]
    fn acceptance_does_not_mask_partial_processing_or_pending_approval() {
        let mut response = ResponseSegments::new();
        assert!(require_acceptance(&response).is_err());
        response.codes = vec![entry("0010", None), entry("3030", None)];
        assert!(require_acceptance(&response).is_ok());
        for code in ["0010", "0020", "0030", "3000", "3210", "3956", "9210"] {
            response.codes[1] = entry(code, None);
            assert!(require_acceptance(&response).is_err());
        }
    }

    /// A processing reference never substitutes for the disposition or order ID.
    #[test]
    fn processing_advice_is_specific_to_the_debit_job() {
        let mut r = ResponseSegments {
            codes: vec![entry("3070", Some("ref"))],
            data: parse_message(b"HIDSE:4:2:3+ord'").expect("receipt"),
        };
        assert!(receipt::<hi::Hidse2>(&r).is_err());
        r.codes.push(entry("0010", None));
        assert_eq!(
            receipt::<hi::Hidse2>(&r)
                .expect("accepted")
                .0
                .order_id
                .as_deref(),
            Some("ord")
        );
        assert_eq!(r.codes[0].parameters, ["ref"]);
        r.data = parse_message(b"HIBSE:4:2:3+ord'").expect("corporate receipt");
        assert!(receipt::<hi::Hibse2>(&r).is_err());
    }

    /// Unrelated data cannot be silently discarded alongside a valid receipt.
    #[test]
    fn debit_confirmation_consumes_the_entire_reply() {
        let r = ResponseSegments {
            codes: vec![entry("0020", None)],
            data: parse_message(b"HIDSE:4:1:3+ord'HIDME:5:1:3+batch'HIDDE:6:1:3+standing'")
                .expect("receipts"),
        };
        assert!(receipt::<hi::Hidse1>(&r).is_err());
        assert!(receipt::<hi::Hidme1>(&r).is_err());
        assert!(receipt::<hi::Hidde1>(&r).is_err());
    }
}
