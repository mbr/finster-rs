//! Typed segment definitions for FinTS message construction.
//!
//! This module provides strongly-typed representations of FinTS segments with serialization
//! support. Types implementing [`Segment`] can be serialized via [`Segment::to_raw()`].

use crate::wire::{RawDe, RawDeg, RawSegment};

pub mod deg;
pub mod envelope;
pub mod security;

/// A FinTS segment with type identifier, version, and serialization support.
pub trait Segment {
    /// Segment type identifier (e.g., `"HNHBK"`).
    const TYPE: &'static str;

    /// Segment version number.
    const VERSION: u16;

    /// Returns the segment number within the message.
    fn seg_num(&self) -> u16;

    /// Returns the payload DEGs (everything after the segment header).
    fn to_degs(&self) -> Vec<RawDeg>;

    /// Serializes to a [`RawSegment`].
    fn to_raw(&self) -> RawSegment {
        let header = RawDeg(vec![
            RawDe(Self::TYPE.as_bytes().to_vec()),
            RawDe(self.seg_num().to_string().into_bytes()),
            RawDe(Self::VERSION.to_string().into_bytes()),
        ]);
        let mut degs = vec![header];
        degs.extend(self.to_degs());
        RawSegment(degs)
    }
}
