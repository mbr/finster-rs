//! Synchronization segment (`HKSYN`).

use crate::{
    segments::SegmentPayload,
    wire::writer::{SegmentWriter, WriteError},
};

/// Synchronization mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SynchronizationMode {
    /// Request a new system ID (code "0").
    NewSystemId,
    /// Return last processed message number (code "1").
    LastMessage,
    /// Return signature ID (code "2").
    SignatureId,
}

impl SynchronizationMode {
    /// Returns the FinTS code for this mode.
    fn code(self) -> u8 {
        match self {
            Self::NewSystemId => b'0',
            Self::LastMessage => b'1',
            Self::SignatureId => b'2',
        }
    }
}

/// Synchronization payload (`HKSYN` version 3).
///
/// Requests synchronization with the bank to obtain a system ID, last message number, or
/// signature ID.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hksyn {
    /// Synchronization mode.
    pub mode: SynchronizationMode,
}

impl Hksyn {
    /// Creates a synchronization payload requesting a new system ID.
    pub fn new_system_id() -> Self {
        Self {
            mode: SynchronizationMode::NewSystemId,
        }
    }
}

impl SegmentPayload for Hksyn {
    const TYPE: &'static str = "HKSYN";
    const VERSION: u16 = 3;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        seg.deg().de(&[self.mode.code()][..]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Hksyn;
    use crate::{
        segments::Segment,
        wire::{parse_segments, writer::MessageWriter},
    };

    #[test]
    fn serializes_to_wire_format() {
        let syn = Segment::new(3, Hksyn::new_system_id());
        let mut buf = Vec::new();
        syn.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write synchronization");
        assert_eq!(buf, b"HKSYN:3:3+0'");
    }

    #[test]
    fn round_trip() {
        let syn = Segment::new(3, Hksyn::new_system_id());
        let mut buf = Vec::new();
        syn.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write synchronization");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HKSYN");
        assert_eq!(segments[0].0[1].0[0].0, b"0");
    }
}
