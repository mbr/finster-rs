//! Dialog initialization request and response.

use super::{
    DialogError,
    request::{Request, Response, ResponseCode, ResponseSegments},
};
use crate::{
    PRODUCT_ID,
    field::administration::envelope::SyncData,
    segments::{
        SegmentPayload,
        hi::{Hibpa3, Hisyn4},
    },
    wire::ParsedSegment,
};

/// Dialog initialization request.
#[derive(Clone)]
pub struct InitRequest {
    /// Product identifier for HKVVB.
    product_id: String,
    /// Product version for HKVVB.
    product_version: String,
}

impl InitRequest {
    /// Creates a new init request with the default product ID.
    pub fn new() -> Self {
        Self::with_product_id(PRODUCT_ID)
    }

    /// Creates a new init request with a custom product ID.
    pub fn with_product_id(product_id: impl Into<String>) -> Self {
        Self::with_product(product_id, "1.0.0")
    }

    /// Identifies the client application and its version (Formals C.3.1.3).
    pub fn with_product(product_id: impl Into<String>, product_version: impl Into<String>) -> Self {
        Self {
            product_id: product_id.into(),
            product_version: product_version.into(),
        }
    }

    /// Returns the product ID.
    pub(crate) fn product_id(&self) -> &str {
        &self.product_id
    }

    /// Returns the product version.
    pub(crate) fn product_version(&self) -> &str {
        &self.product_version
    }
}

impl Default for InitRequest {
    fn default() -> Self {
        Self::new()
    }
}

/// Tracks the orders sent by the low-level initialization API.
#[derive(Clone, Copy)]
pub(super) struct Pending {
    /// Processing preparation that requested parameter data.
    pub(super) settings: u16,
    /// Mode-0 synchronization, absent when using a cached system ID.
    pub(super) sync: Option<u16>,
}

impl Pending {
    /// Identifies exactly the orders covered by the initialization handle.
    pub(super) fn references(self) -> impl Iterator<Item = u16> {
        [3, self.settings].into_iter().chain(self.sync)
    }

    /// Checks bindings even for rejections, which may omit requested data.
    pub(super) fn accepts(self, segment: &ParsedSegment) -> bool {
        let reference = segment.reference();
        match segment.seg_type() {
            Hisyn4::TYPE => self.sync.is_some() && reference == self.sync,
            Hibpa3::TYPE | "HIUPA" | "HIUPD" => reference == Some(self.settings),
            _ => reference.is_none_or(|r| self.references().any(|n| n == r)),
        }
    }
}

/// Extracts a single mode-0 assignment, never a placeholder or counter.
pub(super) fn assigned_id(
    segments: &[ParsedSegment],
) -> Result<Option<(u16, String)>, DialogError> {
    let mut replies = segments.iter().filter(|s| s.seg_type() == Hisyn4::TYPE);
    let Some(segment) = replies.next() else {
        return Ok(None);
    };
    if replies.next().is_some() {
        return Err(DialogError::InconsistentFrame);
    }
    let sync = segment
        .decode_as::<Hisyn4>()
        .map_err(DialogError::InvalidEnvelope)?;
    match sync.data {
        SyncData::SystemId(id) if id != "0" => Ok(Some((sync.reference, id))),
        _ => Err(DialogError::InconsistentFrame),
    }
}

/// Response to dialog initialization.
#[derive(Clone, Debug)]
pub struct InitResponse {
    /// Newly assigned system ID, absent when initialization did not request one.
    pub system_id: Option<String>,
    /// Bank name from BPD.
    pub bank_name: Option<String>,
    /// Response codes from the bank.
    pub codes: Vec<ResponseCode>,
}

impl Request for InitRequest {
    type Response = InitResponse;
}

impl Response for InitResponse {
    fn parse(segments: &ResponseSegments) -> Result<Self, DialogError> {
        let system_id = assigned_id(&segments.data)?.map(|(_, id)| id);
        let bank_name = segments
            .find_segment(Hibpa3::TYPE)
            .map(ParsedSegment::decode_as::<Hibpa3>)
            .transpose()
            .map_err(DialogError::InvalidParameter)?
            .map(|bank| bank.name);

        Ok(Self {
            system_id,
            bank_name,
            codes: segments.codes.clone(),
        })
    }
}
