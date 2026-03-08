//! Typed segment definitions for FinTS message construction.
//!
//! Payload types implement [`SegmentPayload`] to provide type identifier, version, and
//! serialization. Wrap payloads in [`Segment`] to add a segment number and serialize via
//! [`Segment::write()`].
//!
//! # Envelope Segments
//!
//! | Segment | Description |
//! |---------|-------------|
//! | [`Hnhbk`](hnhbk::Hnhbk) | Message header with size, dialog ID, and message number. |
//! | [`Hnhbs`](hnhbs::Hnhbs) | Message trailer with message number. |
//!
//! # Security Segments
//!
//! | Segment | Description |
//! |---------|-------------|
//! | [`Hnvsk`](hnvsk::Hnvsk) | Encryption header (dummy encryption for PIN/TAN over TLS). |
//! | [`Hnvsd`](hnvsd::Hnvsd) | Encrypted data container holding inner segments as binary. |
//! | [`Hnshk`](hnshk::Hnshk) | Signature header beginning a signed block. |
//! | [`Hnsha`](hnsha::Hnsha) | Signature footer with PIN and optional TAN. |

use crate::wire::{RawDe, RawDeg, RawSegment};

pub mod hnhbk;
pub mod hnhbs;
pub mod hnsha;
pub mod hnshk;
pub mod hnvsd;
pub mod hnvsk;
pub mod shared;

/// Segment payload with type identifier, version, and serialization support.
pub trait SegmentPayload {
    /// Segment type identifier (e.g., `"HNHBK"`).
    const TYPE: &'static str;

    /// Segment version number.
    const VERSION: u16;

    /// Returns the payload DEGs (everything after the segment header).
    ///
    /// Override [`SegmentPayload::write()`] instead if custom serialization is needed.
    fn to_degs(&self) -> Vec<RawDeg>;

    /// Writes the segment to the output buffer.
    ///
    /// The default implementation writes the segment header followed by [`SegmentPayload::to_degs()`]
    /// using escaped encoding. Override this for binary or custom serialization.
    fn write(&self, seg_num: u16, out: &mut Vec<u8>) {
        let header = RawDeg(vec![
            RawDe(Self::TYPE.as_bytes().to_vec()),
            RawDe(seg_num.to_string().into_bytes()),
            RawDe(Self::VERSION.to_string().into_bytes()),
        ]);
        let mut degs = vec![header];
        degs.extend(self.to_degs());
        RawSegment(degs).write(out);
    }
}

/// A segment with its position in the message.
///
/// Wraps a [`SegmentPayload`] with its segment number, enabling serialization to wire format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Segment<T> {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Segment payload.
    pub inner: T,
}

impl<T: SegmentPayload> Segment<T> {
    /// Creates a new segment with the given number and payload.
    pub fn new(seg_num: u16, inner: T) -> Self {
        Self { seg_num, inner }
    }

    /// Writes the segment to the output buffer.
    pub fn write(&self, out: &mut Vec<u8>) {
        self.inner.write(self.seg_num, out);
    }
}
