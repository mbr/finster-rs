#![doc = include_str!("../README.md")]

mod segment;
pub mod segments;
pub mod wire;

pub use segment::Segment;
pub use wire::ParseError;

/// Parses a FinTS message into a sequence of typed segments.
///
/// This is the main entry point for parsing FinTS wire format data. It first splits the input
/// into raw segments, then validates and wraps each as a [`Segment`] with typed header access.
///
/// # Errors
///
/// Returns [`ParseError`] if the wire format is malformed or any segment has an invalid header.
pub fn parse_message(input: &[u8]) -> Result<Vec<Segment>, ParseError> {
    wire::parse_segments(input)?
        .into_iter()
        .map(Segment::from_raw)
        .collect()
}
