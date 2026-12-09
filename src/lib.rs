#![doc = include_str!("../README.md")]

pub mod administration;
pub mod business;
pub mod catalog;
pub mod dialog;
pub mod extensions;
pub mod field;
pub mod schema;
pub mod security;
pub mod segments;
pub mod serde;
pub mod wire;

/// Registered FinTS product ID from libfintx.
///
/// Product IDs must be registered with Die Deutsche Kreditwirtschaft. This ID is borrowed from
/// the libfintx project (<https://github.com/iamtorsten/libfintx>).
pub const PRODUCT_ID: &str = "9FA6681DEC0CF3046BFC2F8A6";

/// Parses a FinTS message into a sequence of parsed segments.
///
/// Checks that transmitted header fields are text before decoding them as
/// [`wire::ParsedSegment`] headers. Use [`wire::ParsedSegment::decode_as`] to
/// interpret a body when you know which payload to expect. Unknown layouts can
/// still be inspected as fields.
///
/// # Errors
///
/// Returns [`wire::ParseError`] if the wire format is malformed or any segment has an invalid
/// header.
pub fn parse_message(input: &[u8]) -> Result<Vec<wire::ParsedSegment>, wire::ParseError> {
    wire::lex_segments(
        input,
        wire::HeaderMode::Text,
        wire::ParsedSegment::from_wire,
    )
}
