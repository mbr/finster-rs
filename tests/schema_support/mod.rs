//! Helpers for testing concrete schema codecs against literal segments.

use finster::{
    parse_message,
    schema::Error,
    segments::{DecodeError, DecodePayload},
};

/// Requires valid wire framing before testing a specific layout.
pub fn decode<T: DecodePayload<Error = Error>>(wire: &[u8]) -> Result<T, DecodeError<Error>> {
    let segments = parse_message(wire).expect("valid FinTS wire syntax");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment");
    };
    segment.decode_as::<T>()
}

/// Captures a concrete table write with the given segment header.
macro_rules! encoded {
    ($body:expr, $number:expr, $reference:expr) => {{
        let mut bytes = Vec::new();
        $body
            .encode(
                &mut finster::wire::writer::MessageWriter::new(&mut bytes),
                $number,
                $reference,
            )
            .map(|()| bytes)
    }};
}

pub(crate) use encoded;
