//! Certificate transmission policy advertised by the bank (`HICERS:1`).

use super::Hicers1;
use crate::segments::SegmentPayload;

/// Certificate-capable procedures and the versions covered by this policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Procedure {
    /// RAH-7.
    Rah,
    /// One or more RDH versions (6 or 7).
    Rdh(Vec<u16>),
}

impl SegmentPayload for Hicers1 {
    const TYPE: &'static str = "HICERS";
    const VERSION: u16 = 1;
}
