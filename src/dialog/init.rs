//! Dialog initialization request and response.

use super::{
    DialogError,
    request::{Request, Response, ResponseCode, ResponseSegments},
};
use crate::{
    PRODUCT_ID,
    administration::{
        envelope::{SyncData, SyncResponse},
        parameters::ParameterData,
    },
};

/// Dialog initialization request.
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
        let system_id = segments
            .find_segment("HISYN")
            .map(SyncResponse::try_from)
            .transpose()
            .map_err(DialogError::InvalidEnvelope)?
            .and_then(|sync| match sync.data {
                SyncData::SystemId(id) => Some(id),
                _ => None,
            });
        let bank_name = segments
            .find_segment("HIBPA")
            .map(ParameterData::decode)
            .transpose()
            .map_err(DialogError::InvalidParameter)?
            .and_then(|parameters| match parameters {
                ParameterData::Bank(bank) => Some(bank.name),
                _ => None,
            });

        Ok(Self {
            system_id,
            bank_name,
            codes: segments.codes.clone(),
        })
    }
}
