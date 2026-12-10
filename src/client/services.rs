//! Customer, document, mailbox and other banking services.

pub mod customer;
pub mod documents;
pub mod epayment;
#[cfg(test)]
mod flow_tests;
pub mod mailbox;
pub mod prepaid;
pub mod push;
pub mod tax;

use std::collections::HashSet;

use crate::{
    client::{
        Error,
        confirmation::{check_accepted, status_only},
    },
    dialog::request::ResponseSegments,
    segments::SegmentPayload,
};

/// Decodes this order's records, rejecting unexpected types or versions.
fn records<P: SegmentPayload>(reply: &ResponseSegments) -> Result<Vec<P>, Error> {
    reply
        .data
        .iter()
        .map(|s| s.decode_as().map_err(Error::Decode))
        .collect()
}

/// Decodes a nonrepeating result, distinguishing absence from ambiguity.
fn optional_record<P: SegmentPayload>(reply: &ResponseSegments) -> Result<Option<P>, Error> {
    let mut items = records(reply)?;
    if items.len() > 1 {
        return Err(Error::Protocol("duplicate service result"));
    }
    Ok(items.pop())
}

/// Requires exactly one service-specific result.
fn single_record<P: SegmentPayload>(reply: &ResponseSegments) -> Result<P, Error> {
    if reply.codes.iter().any(|c| c.message.code() == "3010") {
        return Err(Error::Protocol("bank reports no result for this order"));
    }
    optional_record(reply)?.ok_or(Error::Protocol("missing service result"))
}

/// Rejects partial execution that cannot be resolved by following a cursor.
fn check_complete_items(reply: &ResponseSegments) -> Result<(), Error> {
    if reply.codes.iter().any(|c| {
        matches!(
            c.message.code(),
            "0030" | "0031" | "3000" | "3060" | "3210" | "3220" | "3260"
        )
    }) {
        return Err(Error::Protocol(
            "bank reports incomplete processing of service items",
        ));
    }
    Ok(())
}

/// Rejects partial answers for requests with no continuation field.
fn check_unpaged(reply: &ResponseSegments) -> Result<(), Error> {
    check_complete_items(reply)?;
    if reply.codes.iter().any(|c| c.message.code() == "3040") {
        return Err(Error::Protocol("incomplete service response"));
    }
    Ok(())
}

/// Extracts an order-specific continuation and guards against pagination loops.
fn next_page(
    reply: &ResponseSegments,
    seen: &mut HashSet<String>,
) -> Result<Option<String>, Error> {
    check_complete_items(reply)?;
    super::pages::next(reply, seen, 1024)
}
