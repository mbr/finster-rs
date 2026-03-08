#![doc = include_str!("../README.md")]

pub mod dialog;
pub mod segments;
pub mod wire;

/// Registered FinTS product ID from libfintx.
///
/// Product IDs must be registered with Die Deutsche Kreditwirtschaft. This ID is borrowed from
/// the libfintx project (<https://github.com/iamtorsten/libfintx>).
pub const PRODUCT_ID: &str = "9FA6681DEC0CF3046BFC2F8A6";

/// Parses a FinTS message into a sequence of parsed segments.
///
/// This is the main entry point for parsing FinTS wire format data. It first splits the input
/// into raw segments, then validates and wraps each as a [`wire::ParsedSegment`] with typed
/// header access.
///
/// # Errors
///
/// Returns [`wire::ParseError`] if the wire format is malformed or any segment has an invalid
/// header.
pub fn parse_message(input: &[u8]) -> Result<Vec<wire::ParsedSegment>, wire::ParseError> {
    wire::parse_segments(input)?
        .into_iter()
        .map(wire::ParsedSegment::from_raw)
        .collect()
}
