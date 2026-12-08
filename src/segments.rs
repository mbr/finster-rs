//! Typed segment definitions for FinTS message construction.
//!
//! Payload types implement [`SegmentPayload`] to provide type identifier, version, and
//! serialization. Wrap payloads in [`Segment`] to add a segment number and serialize via
//! [`Segment::write_to()`].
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
//!
//! # Business Segments
//!
//! | Segment | Description |
//! |---------|-------------|
//! | [`Hkidn`](hkidn::Hkidn) | Customer identification for dialog initialization. |
//! | [`Hksyn`](hksyn::Hksyn) | Synchronization to obtain system ID or message numbers. |
//! | [`Hkvvb`](hkvvb::Hkvvb) | Processing preparation with product info and cached versions. |

use crate::wire::writer::{MessageWriter, SegmentWriter, WriteError};

pub mod hkidn;
pub mod hksyn;
pub mod hkvvb;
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

    /// Writes the segment payload (DEGs after the header) to the writer.
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError>;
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

    /// Writes the segment to the message writer.
    pub fn write_to(&self, msg: &mut MessageWriter) -> Result<(), WriteError> {
        let fixed_number = match T::TYPE {
            "HNHBK" => Some(1),
            "HNVSK" => Some(998),
            "HNVSD" => Some(999),
            _ => None,
        };
        if fixed_number.is_some_and(|number| self.seg_num != number) {
            return Err(WriteError::InvalidHeader);
        }
        msg.append_segment(T::TYPE, self.seg_num, T::VERSION, |seg| {
            self.inner.write(seg)
        })
    }
}
