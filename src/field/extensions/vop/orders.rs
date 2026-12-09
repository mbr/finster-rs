//! Positional Serde layout of the verification request.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::an;
use crate::{
    field::extensions::{Binary, BinaryRef},
    segments::hk::Hkvpp1,
    serde::value::{Element, Group},
    wire::writer::WriteError,
};

/// Maps the request groups, borrowing the cursor and ID when encoding.
#[derive(Deserialize, Serialize)]
struct Request<B, T> {
    /// A variable-width DEG of payment status report descriptors.
    reports: Group,
    /// Bank-issued polling identifier.
    id: Option<B>,
    /// Requested maximum page size.
    #[serde(with = "crate::field::extensions::PageSize")]
    max: Option<u16>,
    /// Continuation point of the previous result.
    point: Option<T>,
}

impl Hkvpp1 {
    /// Checks field widths and the association between polling and continuation.
    fn validate_fields(&self) -> Result<(), WriteError> {
        if !(1..=99).contains(&self.report_descriptors.len()) {
            return Err(WriteError::InvalidField("report descriptors"));
        }
        for report in &self.report_descriptors {
            an(report, 256, "report descriptor")?;
        }
        if self.polling_id.is_some() && self.continuation.is_none() {
            return Err(WriteError::InvalidField("polling without continuation"));
        }
        if let Some(point) = &self.continuation {
            an(point, 35, "continuation")?;
        }
        Ok(())
    }
}

impl Serialize for Hkvpp1 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.validate_fields().map_err(ser::Error::custom)?;
        let reports = self
            .report_descriptors
            .iter()
            .map(|r| Element::Text(r.trim_matches(' ').into()))
            .collect();
        Request {
            reports: Group(reports),
            id: self.polling_id.as_deref().map(BinaryRef),
            max: self.max_entries,
            point: self.continuation.as_deref(),
        }
        .serialize(s)
    }
}

impl<'de> Deserialize<'de> for Hkvpp1 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let fields = Request::<Binary, String>::deserialize(d)?;
        let report_descriptors = fields
            .reports
            .0
            .into_iter()
            .map(|element| match element {
                Element::Text(s) if s.trim_matches(' ') == s => Ok(s),
                _ => Err(de::Error::custom("invalid report descriptor")),
            })
            .collect::<Result<_, D::Error>>()?;
        let request = Self {
            report_descriptors,
            polling_id: fields.id.map(|id| id.0),
            max_entries: fields.max,
            continuation: fields.point,
        };
        request.validate_fields().map_err(de::Error::custom)?;
        Ok(request)
    }
}
