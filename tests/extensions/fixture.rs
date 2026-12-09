//! Parses a single original wire fixture without discarding framing information.

use finster::{parse_message, wire::ParsedSegment};

/// Requires exactly one well-framed segment in a test fixture.
pub(super) fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("well-framed fixture")
        .try_into()
        .expect("single segment fixture");
    segment
}
