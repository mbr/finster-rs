//! Builds canonical positional Serde groups from TAN fields.

use sec::Secret;

use super::{Account, ChallengeDetails, OrderDetails, Process};
use crate::{
    serde::value::{Body, Element, Group},
    wire::{MAX_BINARY_LENGTH, writer::WireText},
};

/// Identifies invalid fields without exposing their values.
type Result<T> = std::result::Result<T, &'static str>;

/// Normalizes an alphanumeric value to its validated wire spelling.
fn text(v: &str, max: usize) -> Result<Element> {
    WireText::an_required(v, max, "TAN text").map_err(|_| "TAN text")?;
    Ok(Element::Text(v.trim_matches(' ').to_owned()))
}

/// Validates a binary field before copying its contents.
fn binary(v: &Secret<Vec<u8>>, max: usize) -> Result<Element> {
    if !(1..=max).contains(&v.reveal().len()) {
        return Err("TAN binary");
    }
    Ok(Element::Binary(v.reveal().clone()))
}

/// Packs a scalar as a group, retaining a missing position as an empty group.
fn scalar(v: Option<Element>) -> Group {
    Group(v.into_iter().collect())
}

/// Packs an optional flag in canonical form.
fn flag(v: Option<bool>) -> Group {
    scalar(v.map(|v| Element::Text(if v { "J" } else { "N" }.into())))
}

/// Packs an optional secret alphanumeric field.
fn string(v: &Option<Secret<String>>, max: usize) -> Result<Group> {
    Ok(scalar(
        v.as_ref().map(|s| text(s.reveal(), max)).transpose()?,
    ))
}

/// Packs optional account details as one positional group.
fn account(v: &Option<Account>) -> Result<Group> {
    v.as_ref()
        .map_or_else(|| Ok(Group(vec![])), |a| a.to_group().map_err(|_| "kti"))
}

/// Removes unused trailing groups without disturbing interior positions.
fn body(mut groups: Vec<Group>) -> Body {
    groups.truncate(
        groups
            .iter()
            .rposition(|g| !g.0.is_empty())
            .map_or(0, |i| i + 1),
    );
    Body(groups)
}

impl OrderDetails {
    /// Builds validated order groups after the process rules have been checked.
    pub(crate) fn body(&self, p: Process) -> Result<Body> {
        if self.challenge_class.is_some_and(|c| c > 99) {
            return Err("challenge class");
        }
        let parameters = self
            .parameters
            .iter()
            .map(|s| {
                s.as_ref()
                    .map_or(Ok(Element::Omitted), |s| text(s.reveal(), 999))
            })
            .collect::<Result<_>>()?;
        let mut reader = vec![];
        if let Some(r) = &self.reader_response {
            reader.push(text(r.atc.reveal(), 5)?);
            for v in &r.data {
                reader.push(binary(v, 256)?);
            }
        }
        Ok(body(vec![
            scalar(Some(Element::Text(p.code().into()))),
            scalar(self.order_type.as_ref().map(|s| text(s, 6)).transpose()?),
            account(&self.account)?,
            scalar(
                self.order_hash
                    .as_ref()
                    .map(|v| binary(v, 256))
                    .transpose()?,
            ),
            string(&self.order_reference, 35)?,
            flag(self.further_tan),
            flag(self.cancel),
            account(&self.sms_account)?,
            scalar(self.challenge_class.map(|v| Element::Text(v.to_string()))),
            Group(parameters),
            string(&self.medium, 32)?,
            Group(reader),
        ]))
    }
}

impl ChallengeDetails {
    /// Builds validated bank response groups in wire order.
    pub(crate) fn body(&self, p: Process) -> Result<Body> {
        let mut expiry = vec![];
        if let Some(t) = self.expires {
            if t.year() < 0 || t.subsec_nanosecond() != 0 {
                return Err("challenge expiry");
            }
            expiry.extend([
                Element::Text(t.strftime("%Y%m%d").to_string()),
                Element::Text(t.strftime("%H%M%S").to_string()),
            ]);
        }
        Ok(body(vec![
            scalar(Some(Element::Text(p.code().into()))),
            scalar(
                self.order_hash
                    .as_ref()
                    .map(|v| binary(v, 256))
                    .transpose()?,
            ),
            string(&self.order_reference, 35)?,
            string(&self.challenge, 2048)?,
            scalar(
                self.hhd_uc
                    .as_ref()
                    .map(|v| binary(v, MAX_BINARY_LENGTH))
                    .transpose()?,
            ),
            Group(expiry),
            string(&self.medium, 32)?,
        ]))
    }
}
