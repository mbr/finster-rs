#![doc = include_str!("../README.md")]

mod segment;
pub mod segments;
pub mod wire;

pub use segment::ParsedSegment;
pub use wire::ParseError;

/// Parses a FinTS message into a sequence of parsed segments.
///
/// This is the main entry point for parsing FinTS wire format data. It first splits the input
/// into raw segments, then validates and wraps each as a [`ParsedSegment`] with typed header
/// access.
///
/// # Errors
///
/// Returns [`ParseError`] if the wire format is malformed or any segment has an invalid header.
pub fn parse_message(input: &[u8]) -> Result<Vec<ParsedSegment>, ParseError> {
    wire::parse_segments(input)?
        .into_iter()
        .map(ParsedSegment::from_raw)
        .collect()
}
