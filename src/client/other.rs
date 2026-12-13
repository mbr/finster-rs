//! Foreign payments, card services, customer information and access management.

use std::collections::HashSet;

use crate::{client::Error, dialog::request::ResponseSegments, segments::SegmentPayload};

#[cfg(test)]
mod card_flow;
pub mod cards;
pub mod dtazv;
pub mod foreign;
pub mod fx;
pub mod info;
pub mod psd2;
pub mod whitelist;

/// Decodes the records in one correlated response without dropping malformed rows.
fn records<R: SegmentPayload>(page: &ResponseSegments) -> Result<Vec<R>, Error> {
    page.data
        .iter()
        .map(|row| row.decode_as().map_err(Error::Decode))
        .collect()
}

/// Keeps actionable return codes without including bank text or TAN parameters.
fn unconfirmed(reply: &ResponseSegments) -> Error {
    Error::Unconfirmed {
        codes: reply
            .codes
            .iter()
            .map(|c| c.message.code().to_owned())
            .collect(),
    }
}

/// Requires positive job-level acceptance, not just receipt of the message.
///
/// Acceptance does not imply execution. A failure to confirm is not a reason
/// to retransmit a mutation: its outcome may be unknown.
fn acknowledge(reply: &ResponseSegments) -> Result<(), Error> {
    let mut accepted = false;
    for feedback in &reply.codes {
        match feedback.message.code() {
            "0010" | "0020" if !accepted => accepted = true,
            "0900" | "0901" | "0090" => (),
            _ => return Err(unconfirmed(reply)),
        }
    }
    accepted.then_some(()).ok_or_else(|| unconfirmed(reply))
}

/// Confirms a mutation for which the bank must not return any data segments.
fn feedback_only(reply: &ResponseSegments) -> Result<(), Error> {
    if !reply.data.is_empty() {
        return Err(unconfirmed(reply));
    }
    acknowledge(reply)
}

/// Extracts one referenced continuation, rejecting loops and runaway paging.
fn next_page(page: &ResponseSegments, seen: &mut HashSet<String>) -> Result<Option<String>, Error> {
    let mut empty = false;
    for feedback in &page.codes {
        match feedback.message.code() {
            "0010" | "0020" | "0900" | "0901" | "0090" | "3040" => (),
            "3010" => empty = true,
            _ => return Err(unconfirmed(page)),
        }
    }
    let next = super::pages::next(page, seen, 1024)?;
    if empty && (next.is_some() || !page.data.is_empty()) {
        return Err(Error::Protocol(
            "bank reported no entries alongside a result",
        ));
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{acknowledge, next_page};
    use crate::dialog::request::{ResponseCode, ResponseSegments};

    /// Constructs job-level status as delivered by the response correlator.
    fn reply(status: &[(&str, &[&str])]) -> ResponseSegments {
        ResponseSegments {
            codes: status
                .iter()
                .map(|(code, params)| {
                    let mut feedback = ResponseCode::new((*code).into(), "bank feedback".into());
                    feedback.parameters = params.iter().map(|p| (*p).to_owned()).collect();
                    feedback
                })
                .collect(),
            data: Vec::new(),
        }
    }

    #[test]
    fn empty_query_result_cannot_have_a_continuation() {
        let page = reply(&[("3040", &["a"]), ("3010", &[])]);
        assert!(next_page(&page, &mut HashSet::new()).is_err());
    }

    #[test]
    fn tan_acceptance_or_partial_execution_is_not_order_acceptance() {
        for pending in [
            reply(&[]),
            reply(&[("0900", &[])]),
            reply(&[("0030", &[])]),
            reply(&[("0020", &[]), ("3220", &["2"])]),
        ] {
            assert!(acknowledge(&pending).is_err());
        }
        assert!(acknowledge(&reply(&[("0010", &[])])).is_ok());
    }
}
