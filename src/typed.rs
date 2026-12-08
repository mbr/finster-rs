//! Decodes FinTS segments by exact identifier and version.
//!
//! [`parse_message`] combines wire parsing and body dispatch. When working
//! with the output of [`crate::parse_message`], use [`decode`] instead to
//! avoid parsing the wire representation again. Neither entry point validates
//! dialog state, signatures, or the sequencing of segments in an envelope.
//!
//! ```
//! use finster::typed::{Body, parse_message};
//!
//! let segments = parse_message(b"HIRMG:1:2+0010::OK'HIRMG:2:99+future'")?;
//! assert!(matches!(segments[0].body, Body::Administration(_)));
//! if let Body::Unknown(raw) = &segments[1].body {
//!     assert_eq!(raw.de(0, 0), Some(b"future".as_slice()));
//! }
//! # Ok::<(), finster::typed::Error>(())
//! ```

use std::fmt;

use crate::{
    administration, business, catalog, extensions, schema, security,
    wire::{ParseError, ParsedSegment},
};

/// Identifies a segment and retains its position and optional reference.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Header {
    /// Segment type identifier.
    pub id: String,
    /// Version used to select the body schema.
    pub version: u16,
    /// Sender-assigned sequence number.
    pub number: u16,
    /// Sequence number of the segment to which this segment refers.
    pub reference: Option<u16>,
}

/// Contains a decoded body or an uninterpreted wire segment.
///
/// Debug output identifies the family without exposing any body fields.
#[non_exhaustive]
pub enum Body {
    /// Dialog administration, envelope, or feedback.
    Administration(administration::Body),
    /// Business operation or its response.
    Business(business::Business),
    /// Business operation or parameters from the catalog codecs.
    Catalog(catalog::CatalogSegment),
    /// Extension payload.
    Extension(extensions::Extension),
    /// Table-defined layout with named fields accessible via [`schema::Body::get`].
    Schema(schema::Body),
    /// Security mechanism or parameters.
    Security(security::Body),
    /// No codec supports this identifier and version. Field positions and
    /// binary framing are preserved, not the original serialized bytes.
    Unknown(ParsedSegment),
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Administration(_) => "Administration(..)",
            Self::Business(_) => "Business(..)",
            Self::Catalog(_) => "Catalog(..)",
            Self::Extension(_) => "Extension(..)",
            Self::Schema(_) => "Schema(..)",
            Self::Security(_) => "Security(..)",
            Self::Unknown(_) => "Unknown(..)",
        })
    }
}

/// Associates a decoded or unknown body with its transmitted header.
#[derive(Debug)]
pub struct Segment {
    /// Common segment header.
    pub header: Header,
    /// Interpretation of this exact segment version.
    pub body: Body,
}

/// Indicates malformed wire syntax or an invalid supported body.
#[derive(thiserror::Error)]
pub enum Error {
    /// Invalid wire encoding or common header.
    #[error("malformed FinTS wire data: {0}")]
    Wire(#[source] ParseError),
    /// A matching codec rejected the segment. The source is its family error.
    #[error("invalid {id} version {version} at segment {number}", id=.header.id, version=.header.version, number=.header.number)]
    Payload {
        /// Identifies the rejected segment without exposing its contents.
        header: Header,
        /// Error returned by the matching codec.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Parses a message, returning its segments in wire order.
///
/// # Errors
///
/// Returns [`Error::Wire`] for malformed wire data or [`Error::Payload`] for
/// an invalid supported body. Unknown layouts alone are not errors.
pub fn parse_message(input: &[u8]) -> Result<Vec<Segment>, Error> {
    crate::parse_message(input)
        .map_err(Error::Wire)?
        .into_iter()
        .map(decode)
        .collect()
}

/// Dispatches one parsed segment without reserializing or reparsing it.
///
/// Prefer segments from [`crate::parse_message`] over [`ParsedSegment::from_raw`]:
/// the latter cannot recover binary framing needed by some schemas.
///
/// # Errors
///
/// Returns [`Error::Payload`] if the matching codec rejects the body.
pub fn decode(raw: ParsedSegment) -> Result<Segment, Error> {
    let header = Header {
        id: raw.seg_type().to_owned(),
        version: raw.version(),
        number: raw.seg_num(),
        reference: raw.reference(),
    };
    match known_body(&raw) {
        Ok(body) => Ok(Segment {
            header,
            body: body.unwrap_or(Body::Unknown(raw)),
        }),
        Err(source) => Err(Error::Payload { header, source }),
    }
}

/// Defers version selection to each family's own dispatch table.
fn known_body(
    raw: &ParsedSegment,
) -> Result<Option<Body>, Box<dyn std::error::Error + Send + Sync>> {
    if let Some(body) = administration::try_decode(raw)? {
        return Ok(Some(Body::Administration(body)));
    }
    if let Some(body) = security::try_decode(raw)? {
        return Ok(Some(Body::Security(body)));
    }
    if let Some(body) = business::try_decode(raw)? {
        return Ok(Some(Body::Business(body)));
    }
    if let Some(body) = catalog::CatalogSegment::decode(raw)? {
        return Ok(Some(Body::Catalog(body)));
    }
    if let Some(body) = extensions::Extension::decode(raw)? {
        return Ok(Some(Body::Extension(body)));
    }
    Ok(schema::Body::decode(raw)?.map(Body::Schema))
}
