//! Helpers for testing concrete schema codecs against literal segments.

use finster::{
    parse_message,
    segments::{DecodeError, SegmentPayload},
    wire::writer::{MessageWriter, WriteError},
};

/// Requires valid wire framing before testing a specific layout.
pub fn decode<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError> {
    let segments = parse_message(wire).expect("valid FinTS wire syntax");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment");
    };
    segment.decode_as::<T>()
}

/// Captures a concrete table write with the given segment header.
pub fn encoded<T: SegmentPayload>(
    body: &T,
    number: u16,
    reference: Option<u16>,
) -> Result<Vec<u8>, WriteError> {
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes).write_payload(number, reference, body)?;
    Ok(bytes)
}
