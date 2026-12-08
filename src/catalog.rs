//! Version-specific business bodies derived from the bundled FinTS 3.0 tables.
//!
//! Decode segments obtained from [`crate::parse_message`] to preserve binary
//! framing. Dispatch is exact: an undocumented or unresolved version yields
//! `Ok(None)`, never a best-effort interpretation as an adjacent version.
//! For known layouts, encode and decode enforce the GV table's `Bezugssegment`
//! declaration. They check presence, not whether the number identifies the
//! correct segment in the customer's message.

use thiserror::Error;

use crate::wire::ParsedSegment;

pub mod bpd;
pub mod parameters;
pub mod retention;
pub mod sepa;
pub mod turnover;

/// Indicates that a known layout has invalid fields or framing.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("invalid business segment field or framing")]
pub struct CatalogError;

/// Extracts the reference mandated by a GV table's `Bezugssegment` declaration
/// (FinTS 3.0 Formals, DE `Bezugssegment`).
fn required_reference(reference: Option<u16>) -> Result<u16, CatalogError> {
    reference.ok_or(CatalogError)
}

/// Carries a verified business body, excluding the common segment header.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CatalogSegment {
    /// Bank parameters compiled from the segment and data dictionary tables.
    Parameters(parameters::Parameters),
    /// Parameter groups with numeric limits or retention periods.
    Retention(retention::Retention),
    /// SEPA payment orders.
    Sepa(sepa::Sepa),
    /// Turnover reports and their parameters.
    Turnover(turnover::Turnover),
}

impl CatalogSegment {
    /// Decodes a recognized version, returning `None` for unimplemented layouts.
    pub fn decode(s: &ParsedSegment) -> Result<Option<Self>, CatalogError> {
        if let Some(p) = parameters::Parameters::decode(s)? {
            return Ok(Some(Self::Parameters(p)));
        }
        if let Some(p) = retention::Retention::decode(s)? {
            return Ok(Some(Self::Retention(p)));
        }
        if let Some(p) = sepa::Sepa::decode(s)? {
            return Ok(Some(Self::Sepa(p)));
        }
        Ok(turnover::Turnover::decode(s)?.map(Self::Turnover))
    }

    /// Validates and serializes the body with the supplied common header.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, CatalogError> {
        match self {
            Self::Parameters(p) => p.encode(number, reference),
            Self::Retention(p) => p.encode(number, reference),
            Self::Sepa(p) => p.encode(number, reference),
            Self::Turnover(p) => p.encode(number, reference),
        }
    }
}
