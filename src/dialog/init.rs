//! Dialog initialization request and response.

use super::{
    DialogError,
    request::{Request, Response, ResponseCode, ResponseSegments},
};

/// Dialog initialization request marker.
pub struct InitRequest {
    pub(crate) _private: (),
}

/// Response to dialog initialization.
#[derive(Clone, Debug)]
pub struct InitResponse {
    /// System ID to persist for future sessions.
    pub system_id: String,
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
        // System ID from HISYN
        let system_id = segments
            .find_segment("HISYN")
            .and_then(|s| s.de(0, 0))
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_else(|| "0".to_owned());

        // Bank name from HIBPA
        let bank_name = segments
            .find_segment("HIBPA")
            .and_then(|s| s.de(2, 0))
            .map(|b| String::from_utf8_lossy(b).into_owned());

        Ok(Self {
            system_id,
            bank_name,
            codes: segments.codes.clone(),
        })
    }
}
