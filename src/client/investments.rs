//! Term deposits and securities operations.

use std::collections::HashSet;

use crate::{
    client::Error, dialog::request::ResponseSegments, field::schema::layouts::WertpapierreferenzV2,
    segments::SegmentPayload,
};

pub mod deposits;
pub mod depot;
pub mod depot_docs;
pub mod market;
pub mod order_reads;
pub mod orders;

/// Identifies a security within the specified namespace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InstrumentReference {
    /// International securities identification number.
    Isin(String),
    /// German securities identification number.
    Wkn(String),
    /// Bank-specific security reference.
    Bank(String),
    /// Index name.
    Index(String),
}

impl InstrumentReference {
    /// Checks the identifier against the chosen reference namespace.
    pub fn validate(&self) -> Result<(), Error> {
        let alnum = |s: &str, len| s.len() == len && s.bytes().all(|c| c.is_ascii_alphanumeric());
        let valid = match self {
            Self::Isin(value) => alnum(value, 12),
            Self::Wkn(value) => alnum(value, 6),
            Self::Bank(value) | Self::Index(value) => (1..=30).contains(&value.chars().count()),
        };
        valid
            .then_some(())
            .ok_or(Error::Protocol("invalid security identifier"))
    }

    /// Encodes the reference without changing its namespace.
    fn wire(&self) -> WertpapierreferenzV2 {
        let (kind, code) = match self {
            Self::Isin(value) => ("1", value),
            Self::Wkn(value) => ("2", value),
            Self::Bank(value) => ("3", value),
            Self::Index(value) => ("4", value),
        };
        WertpapierreferenzV2 {
            referenzart: kind.into(),
            wertpapiercode: code.clone(),
        }
    }
}

impl TryFrom<WertpapierreferenzV2> for InstrumentReference {
    type Error = Error;

    fn try_from(reference: WertpapierreferenzV2) -> Result<Self, Error> {
        let reference = match reference.referenzart.as_str() {
            "1" => Self::Isin(reference.wertpapiercode),
            "2" => Self::Wkn(reference.wertpapiercode),
            "3" => Self::Bank(reference.wertpapiercode),
            "4" => Self::Index(reference.wertpapiercode),
            _ => return Err(Error::Protocol("unknown security identifier namespace")),
        };
        reference.validate()?;
        Ok(reference)
    }
}

/// Requested timeliness of a quote. A bank may supply a delayed quote instead.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuoteQuality {
    /// Requests delayed market data.
    Delayed,
    /// Requests real-time market data.
    RealTime,
}

impl QuoteQuality {
    /// Encodes the requested quality for a securities inquiry.
    fn wire(self) -> String {
        match self {
            Self::Delayed => "1",
            Self::RealTime => "2",
        }
        .into()
    }
}

/// Tracks continuation points for one unchanged inquiry.
#[derive(Default)]
struct Pages {
    /// Opaque points already used during the inquiry.
    seen: HashSet<String>,
    /// Total field bytes and per-element storage charged across all pages.
    size: usize,
}

impl Pages {
    /// Returns only an unambiguous, unused continuation from referenced feedback.
    fn next(&mut self, response: &ResponseSegments) -> Result<Option<String>, Error> {
        check_partial(response)?;
        for record in &response.data {
            self.size = self.size.saturating_add(64);
            for group in (0..).map_while(|i| record.deg(i)) {
                self.size = self.size.saturating_add(24);
                for field in group {
                    self.size = self.size.saturating_add(24).saturating_add(field.len());
                }
            }
        }
        if self.size > 64 * 1024 * 1024 {
            return Err(Error::Unsupported(
                "investment inquiry exceeds collection limit",
            ));
        }
        let next = super::pages::next(response, &mut self.seen, 1024)?;
        if next.is_some() && has_no_entries(response) {
            return Err(Error::Protocol("continuation for empty investment inquiry"));
        }
        Ok(next)
    }
}

/// Rejects a partial result with no documented way to complete the inquiry.
fn check_partial(response: &ResponseSegments) -> Result<(), Error> {
    if response
        .codes
        .iter()
        .any(|code| code.message.code() == "3000")
    {
        return Err(Error::Protocol(
            "bank reported partial execution; reconcile before resubmitting",
        ));
    }
    Ok(())
}

/// Identifies an explicitly empty result set.
fn has_no_entries(response: &ResponseSegments) -> bool {
    response
        .codes
        .iter()
        .any(|code| code.message.code() == "3010")
}

/// Decodes the records in a correlated single-reply-type investment inquiry.
fn records<R: SegmentPayload>(response: &ResponseSegments) -> Result<Vec<R>, Error> {
    check_partial(response)?;
    if has_no_entries(response) && !response.data.is_empty() {
        return Err(Error::Protocol(
            "bank reported both investment data and no entries",
        ));
    }
    response
        .data
        .iter()
        .map(|s| s.decode_as::<R>().map_err(Error::Decode))
        .collect()
}
