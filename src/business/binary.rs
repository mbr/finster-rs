//! Binary statement responses from FinTS 3.0 Messages, C.2.1.1.1, .2 and .5.
//!
//! These codecs check the FinTS layout, not the embedded SWIFT documents.

use crate::{
    business::{Error, check_header},
    wire::{MAX_BINARY_LENGTH, ParsedSegment, writer::MessageWriter},
};

/// Lists the segment layouts accepted by [`Binary::decode`].
pub const LAYOUTS: &[(&str, u16)] = &[
    ("HIKAZ", 6),
    ("HIKAZ", 7),
    ("HIKAN", 6),
    ("HIKAN", 7),
    ("HIVMK", 1),
];

/// Holds the booked and optional pending statements for one account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Statements {
    /// Segment layout version, distinguishing pre-SEPA and SEPA statements.
    pub version: u16,
    /// Booked transactions in MT 940 format.
    pub booked: Vec<u8>,
    /// Pending transactions in MT 942 format, if supplied.
    pub pending: Option<Vec<u8>>,
}

/// Represents a bank response carrying opaque statement documents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Binary {
    /// Statements for the requested period.
    Hikaz(Statements),
    /// Statements since the previous retrieval.
    Hikan(Statements),
    /// Pending transactions only, in MT 942 format.
    Hivmk(Vec<u8>),
}

impl Binary {
    /// Reads one supported segment, requiring binary framing on every document.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        let kind = seg.seg_type();
        let version = seg.version();
        if !LAYOUTS.contains(&(kind, version)) {
            return Err(Error::Unsupported);
        }
        check_header(kind, seg.seg_num(), seg.reference())?;
        if kind == "HIVMK" {
            if seg.deg(1).is_some() {
                return Err(Error::Invalid("unexpected statement field"));
            }
            return Ok(Self::Hivmk(document(seg, 0)?.to_vec()));
        }
        if seg.deg(2).is_some() {
            return Err(Error::Invalid("unexpected statement field"));
        }
        let booked = document(seg, 0)?;
        let pending = match seg.deg(1) {
            Some(group) if !group.0.is_empty() => Some(document(seg, 1)?.to_vec()),
            _ => None,
        };
        let statements = Statements {
            version,
            booked: booked.to_vec(),
            pending,
        };
        Ok(if kind == "HIKAZ" {
            Self::Hikaz(statements)
        } else {
            Self::Hikan(statements)
        })
    }

    /// Writes one complete response segment without modifying document bytes.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        let (kind, version, first, second) = match self {
            Self::Hikaz(s) => ("HIKAZ", s.version, &s.booked, s.pending.as_ref()),
            Self::Hikan(s) => ("HIKAN", s.version, &s.booked, s.pending.as_ref()),
            Self::Hivmk(pending) => ("HIVMK", 1, pending, None),
        };
        if !LAYOUTS.contains(&(kind, version)) {
            return Err(Error::Unsupported);
        }
        check_header(kind, number, reference)?;
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        let mut segment = match reference {
            Some(reference) => writer.segment_with_reference(kind, number, version, reference),
            None => writer.segment(kind, number, version),
        }
        .map_err(|_| Error::Invalid("segment header"))?;
        for field in [Some(first), second].into_iter().flatten() {
            if field.len() > MAX_BINARY_LENGTH {
                return Err(Error::Invalid("statement length"));
            }
            segment.deg().de_binary(field);
        }
        drop(segment);
        Ok(bytes)
    }
}

/// Requires exactly one binary DE at the given top-level position.
fn document(seg: &ParsedSegment, index: usize) -> Result<&[u8], Error> {
    seg.de(index, 0)
        .filter(|_| seg.de(index, 1).is_none() && seg.is_binary(index, 0))
        .ok_or(Error::Invalid("expected binary statement"))
}
