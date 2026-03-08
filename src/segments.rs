//! Typed segment definitions for FinTS message construction.
//!
//! This module provides strongly-typed representations of FinTS segments. Payload types implement
//! [`Segment`] to provide type identifier, version, and serialization. Wrap payloads in [`Seg`]
//! to add a segment number and serialize via [`Seg::to_raw()`].

use crate::wire::{RawDe, RawDeg, RawSegment};

pub mod deg;
pub mod envelope;
pub mod security;

/// Segment payload with type identifier, version, and serialization support.
pub trait Segment {
    /// Segment type identifier (e.g., `"HNHBK"`).
    const TYPE: &'static str;

    /// Segment version number.
    const VERSION: u16;

    /// Returns the payload DEGs (everything after the segment header).
    fn to_degs(&self) -> Vec<RawDeg>;
}

/// A segment with its position in the message.
///
/// Wraps a [`Segment`] payload with its segment number, enabling serialization to wire format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Seg<T> {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Segment payload.
    pub inner: T,
}

impl<T: Segment> Seg<T> {
    /// Creates a new segment with the given number and payload.
    pub fn new(seg_num: u16, inner: T) -> Self {
        Self { seg_num, inner }
    }

    /// Serializes to a [`RawSegment`].
    pub fn to_raw(&self) -> RawSegment {
        let header = RawDeg(vec![
            RawDe(T::TYPE.as_bytes().to_vec()),
            RawDe(self.seg_num.to_string().into_bytes()),
            RawDe(T::VERSION.to_string().into_bytes()),
        ]);
        let mut degs = vec![header];
        degs.extend(self.inner.to_degs());
        RawSegment(degs)
    }
}
