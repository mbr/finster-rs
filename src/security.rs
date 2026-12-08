//! Typed FinTS 3.0 security segment codecs.
//!
//! [`try_decode`] selects a body by identifier and version. For example,
//! [`pins::decode`] reads `HIPINS:1` and [`pins::PinTanInfo::write_to`] emits
//! it. Use [`crate::parse_message`] for wire input: a body containing binary
//! data cannot be validated after its binary framing information is lost.
//!
//! The codecs describe message fields, not whether a bank authorized a TAN
//! method, accepted an order, or produced a valid signature. In particular,
//! decoded envelope algorithm codes are not a list of supported algorithms.
//! Binary signatures, certificates and encrypted content remain opaque.
//!
//! The mobile deletion parameter identifier is `HITMLS` in the PIN/TAN format
//! tables (C.3.4.4.1 and E.2.3.4.1). The transposed spelling `HIMTLS` in the
//! F.1 index is not accepted as a wire alias.

use crate::wire::{
    ParsedSegment,
    writer::{SegmentWriter, WireText, WriteError},
};

pub mod envelope;
pub mod hbci;
pub mod legacy_mobile;
pub mod legacy_params;
pub mod legacy_tan;
pub mod media;
pub mod mobile;
pub mod params;
pub mod pins;
pub mod pintan;
pub mod secoder;
pub mod tan;

/// Typed content of a supported security segment. Does not expose payloads via `Debug`.
#[non_exhaustive]
pub enum Body {
    /// Signature or encryption envelope fields.
    Envelope(Box<envelope::Envelope>),
    /// HBCI key management and certificate policy.
    Hbci(Box<hbci::Hbci>),
    /// PIN/TAN-specific business parameter data.
    Pins(Box<pins::PinTanInfo>),
    /// PIN and TAN administration.
    PinTan(Box<pintan::Payload>),
    /// TAN medium selection or reader information.
    Media(Box<media::Media>),
    /// Mobile TAN service administration.
    Mobile(Box<mobile::Mobile>),
    /// Archived mobile TAN administration format.
    LegacyMobile(Box<legacy_mobile::Mobile>),
    /// Two-step TAN request or response.
    Tan(Box<tan::Tan>),
    /// Archived TAN request or response layout.
    LegacyTan(Box<legacy_tan::LegacyTan>),
    /// Advertised TAN methods.
    Params(Box<params::Params>),
    /// Archived TAN method parameter layout.
    LegacyParams(Box<legacy_params::LegacyParams>),
    /// Secoder alternative signature and visualization data.
    Secoder(Box<secoder::Secoder>),
}

/// Dispatches an identifier and version before interpreting any payload fields.
///
/// Shared reader-information segments use the general PIN/TAN layout. Call
/// [`secoder::validate_reader`] for the additional Secoder profile restriction.
/// Unknown versions return `Ok(None)` and malformed known segments are errors.
pub fn try_decode(s: &ParsedSegment) -> Result<Option<Body>, SecurityError> {
    let body = match (s.seg_type(), s.version()) {
        ("HNSHK", 4) | ("HNSHA", 2) | ("HNVSK", 3) | ("HNVSD", 1) => {
            Body::Envelope(Box::new(envelope::decode(s)?))
        }
        ("HKISA" | "HIISA" | "HKSAK" | "HKSSP" | "HISSP", 3) | ("HICERS", 1) => {
            Body::Hbci(Box::new(hbci::decode(s)?))
        }
        ("HIPINS", 1) => Body::Pins(Box::new(pins::decode(s)?)),
        ("HKPAE" | "HIPAES" | "HKPSP" | "HIPSPS" | "HKPSA" | "HIPSAS" | "HKTSY" | "HITSYS", 1)
        | ("HKTAU" | "HITAUS", 1..=3)
        | ("HKTAZ" | "HITAZ" | "HITAZS", 1..=2) => Body::PinTan(Box::new(pintan::decode(s)?)),
        ("HKTAB" | "HITAB" | "HITABS", 1..=5) | ("HKHSI" | "HIHSI" | "HIHSIS", 1) => {
            Body::Media(Box::new(media::decode(s)?))
        }
        ("HKTAN" | "HITAN", 6..=7) => Body::Tan(Box::new(tan::decode(s)?)),
        ("HKTAN" | "HITAN", 1..=5) => Body::LegacyTan(Box::new(legacy_tan::decode(s)?)),
        ("HITANS", 6..=7) => Body::Params(Box::new(params::decode(s)?)),
        ("HITANS", 1..=5) => Body::LegacyParams(Box::new(legacy_params::decode(s)?)),
        ("HKMTR" | "HKMTS" | "HKMTF" | "HKMTA" | "HKMTB" | "HIMTRS" | "HIMTAS" | "HIMTFS", 3)
        | ("HKTML" | "HITMLS", 2) => Body::Mobile(Box::new(mobile::decode(s)?)),
        (
            "HKMTR" | "HKMTS" | "HKMTF" | "HKMTA" | "HKMTB" | "HIMTRS" | "HIMTAS" | "HIMTFS",
            1..=2,
        )
        | ("HKTML" | "HITMLS", 1) => Body::LegacyMobile(Box::new(legacy_mobile::decode(s)?)),
        ("HKAZS" | "HIAZS" | "HIAZSS" | "HIVISS", 1) => {
            Body::Secoder(Box::new(secoder::decode(s)?))
        }
        _ => return Ok(None),
    };
    Ok(Some(body))
}

/// Describes a schema failure without recording payload bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum SecurityError {
    /// No codec exists for the identifier, version or selected profile.
    #[error("unsupported security segment or profile")]
    Unsupported,
    /// A required field, group or code violates its schema.
    #[error("invalid security segment field: {0}")]
    Field(&'static str),
    /// A value cannot be emitted by the wire writer.
    #[error("invalid security segment encoding")]
    Write(#[from] WriteError),
}

/// Checks body cardinality, without traversing already parsed groups.
fn groups(s: &ParsedSegment, min: usize, max: usize) -> Result<(), SecurityError> {
    if (min != 0 && s.deg(min - 1).is_none()) || s.deg(max).is_some() {
        return Err(SecurityError::Field("group count"));
    }
    Ok(())
}

/// Checks element cardinality in a required group.
fn shape(s: &ParsedSegment, g: usize, min: usize, max: usize) -> Result<(), SecurityError> {
    if s.deg(g)
        .is_some_and(|group| (min..=max).contains(&group.0.len()))
    {
        Ok(())
    } else {
        Err(SecurityError::Field("element count"))
    }
}

/// Decodes a required Latin-1 alphanumeric field.
fn text(s: &ParsedSegment, g: usize, d: usize, max: usize) -> Result<String, SecurityError> {
    let b = s
        .de(g, d)
        .filter(|b| (1..=max).contains(&b.len()) && !s.is_binary(g, d))
        .ok_or(SecurityError::Field("text"))?;
    let value: String = b.iter().copied().map(char::from).collect();
    if value.trim_matches(' ') != value || WireText::an(&value).is_err() {
        return Err(SecurityError::Field("text"));
    }
    Ok(value)
}

/// Reads a nonempty binary field, requiring original binary framing.
fn binary(s: &ParsedSegment, g: usize, d: usize, max: usize) -> Result<&[u8], SecurityError> {
    s.de(g, d)
        .filter(|b| (1..=max).contains(&b.len()) && s.is_binary(g, d))
        .ok_or(SecurityError::Field("binary"))
}

/// Decodes a canonical, bounded, unsigned `num` element.
fn number(s: &ParsedSegment, g: usize, d: usize, max: usize) -> Result<u32, SecurityError> {
    let b = s
        .de(g, d)
        .filter(|b| {
            (1..=max).contains(&b.len()) && !s.is_binary(g, d) && !(b.len() > 1 && b[0] == b'0')
        })
        .ok_or(SecurityError::Field("number"))?;
    b.iter()
        .try_fold(0u32, |n, &c| {
            n.checked_mul(10)?
                .checked_add(u32::from(c.checked_sub(b'0').filter(|v| *v <= 9)?))
        })
        .ok_or(SecurityError::Field("number"))
}

/// Describes per-order limits in business parameter segments (Formals D.6).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParameterHeader {
    /// Maximum number of orders per message.
    pub max_orders: u16,
    /// Minimum number of signatures.
    pub min_signatures: u16,
    /// Required HBCI security class (not interpreted for PIN/TAN).
    pub security_class: u16,
}

impl ParameterHeader {
    /// Checks the numeric domains without interpreting the profile.
    fn validate(&self) -> Result<(), WriteError> {
        if self.max_orders > 999 || self.min_signatures > 3 || self.security_class > 4 {
            return Err(WriteError::InvalidField("parameter header"));
        }
        Ok(())
    }

    /// Reads the three scalar groups before any order-specific parameters.
    pub fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        for g in 0..3 {
            shape(s, g, 1, 1)?;
        }
        let header = Self {
            max_orders: number(s, 0, 0, 3)? as u16,
            min_signatures: number(s, 1, 0, 1)? as u16,
            security_class: number(s, 2, 0, 1)? as u16,
        };
        header
            .validate()
            .map_err(|_| SecurityError::Field("parameter header"))?;
        Ok(header)
    }

    /// Writes the parameter prefix after checking all three fields.
    pub fn write(&self, out: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        for v in [self.max_orders, self.min_signatures, self.security_class] {
            out.deg().de(v);
        }
        Ok(())
    }
}
