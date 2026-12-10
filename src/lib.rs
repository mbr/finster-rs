#![cfg_attr(feature = "https", doc = include_str!("../README.md"))]
#![cfg_attr(
    not(feature = "https"),
    doc = "A FinTS 3.0 client and message codec. Supply a [`transport::Transport`] to use [`client::Client`], or enable `https` to use the built-in HTTPS transport."
)]

#[macro_use]
mod payload_macros;

pub mod client;
mod diagnostics;
pub mod dialog;
pub mod field;
pub mod segments;
pub mod serde;
pub mod transport;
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
    wire::parse_message(input)
}
