//! Bank capability advertisements (Formals D.4, D.5 and dictionary U).
//!
//! These describe available methods, not a choice of security envelope or a
//! compression implementation. The reference identifies the customer's `HKVVB`.

mod body;

use crate::{
    segments::SegmentPayload,
    serde::{de::WithHeader, value::Body},
    wire::writer::{MessageWriter, WriteError},
};

/// One method and its supported versions, in transmission order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Supported<M> {
    /// Bank-advertised method code.
    pub method: M,
    /// One through nine version numbers.
    pub versions: Vec<u16>,
}

/// Security method codes in the Formals version-three group definition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityMethod {
    /// Symmetric chip-card method.
    Ddv,
    /// RSA/AES hybrid method.
    Rah,
    /// RSA/DES hybrid method.
    Rdh,
    /// PIN/TAN method.
    Pin,
}

impl SecurityMethod {
    /// Returns the three-character Formals identifier.
    fn code(self) -> &'static str {
        match self {
            Self::Ddv => "DDV",
            Self::Rah => "RAH",
            Self::Rdh => "RDH",
            Self::Pin => "PIN",
        }
    }

    /// Selects a method by exact wire spelling.
    fn decode(text: &str) -> Result<Self, WriteError> {
        [Self::Ddv, Self::Rah, Self::Rdh, Self::Pin]
            .into_iter()
            .find(|m| m.code() == text)
            .ok_or(WriteError::InvalidField("security method"))
    }
}

/// Compression function codes (HBCI dictionary K).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum CompressionMethod {
    /// No compression.
    None = 0,
    /// Lempel-Ziv-Welch.
    Lzw = 1,
    /// Optimized LZW.
    Com = 2,
    /// Lempel-Ziv-Storer-Szymanski.
    Lzss = 3,
    /// Lempel-Ziv with Huffman coding.
    LzHuf = 4,
    /// PKZIP.
    Zip = 5,
    /// RFC 1951 deflate.
    Deflate = 6,
    /// Bzip2.
    Bzip2 = 7,
    /// Bilaterally agreed function.
    Agreed = 999,
}

impl CompressionMethod {
    /// Selects a function from its code.
    fn decode(text: &str) -> Result<Self, WriteError> {
        let code = number(text)?;
        [
            Self::None,
            Self::Lzw,
            Self::Com,
            Self::Lzss,
            Self::LzHuf,
            Self::Zip,
            Self::Deflate,
            Self::Bzip2,
            Self::Agreed,
        ]
        .into_iter()
        .find(|m| *m as u16 == code)
        .ok_or(WriteError::InvalidField("compression method"))
    }
}

/// Parses a mandatory canonical `num ..3` field.
fn number(text: &str) -> Result<u16, WriteError> {
    let bytes = text.as_bytes();
    if !(1..=3).contains(&bytes.len())
        || (bytes.len() > 1 && bytes[0] == b'0')
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(WriteError::InvalidField("method number"));
    }
    Ok(bytes.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')))
}

/// Checks group counts and method-specific version ranges before emission.
fn validate<M>(list: &[Supported<M>], valid: impl Fn(&M, u16) -> bool) -> Result<(), WriteError> {
    if !(1..=9).contains(&list.len())
        || list.iter().any(|g| {
            !(1..=9).contains(&g.versions.len()) || !g.versions.iter().all(|v| valid(&g.method, *v))
        })
    {
        return Err(WriteError::InvalidField("supported methods or versions"));
    }
    Ok(())
}

/// Security methods advertised by `HISHV:3`.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "WithHeader<Body>")]
pub struct Hishv3 {
    /// Customer segment to which this response applies.
    pub reference: u16,
    /// Whether mixing security methods is permitted.
    pub mixing_allowed: bool,
    /// Supported methods and versions.
    pub methods: Vec<Supported<SecurityMethod>>,
}

impl Hishv3 {
    /// Checks the version-three field limits and mixing indicator.
    fn validate(&self) -> Result<(), WriteError> {
        validate(&self.methods, |_, v| (1..=10).contains(&v))?;
        let first = &self.methods[0];
        if self.mixing_allowed
            && self.methods.iter().all(|m| {
                m.method == first.method && m.versions.iter().all(|v| *v == first.versions[0])
            })
        {
            return Err(WriteError::InvalidField("mixing a single security method"));
        }
        Ok(())
    }
}

impl SegmentPayload for Hishv3 {
    const TYPE: &'static str = "HISHV";
    const VERSION: u16 = 3;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }
}

impl Hishv3 {
    /// Writes a validated, referenced bank segment.
    pub fn encode(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        out.write_payload(number, Some(self.reference), self)
    }
}

/// Compression methods advertised by `HIKPV:1`.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "WithHeader<Body>")]
pub struct Hikpv1 {
    /// Customer segment to which this response applies.
    pub reference: u16,
    /// Supported functions and versions.
    pub methods: Vec<Supported<CompressionMethod>>,
}

impl Hikpv1 {
    /// Checks method versions and the mandatory deflate offer (Formals D.5).
    fn validate(&self) -> Result<(), WriteError> {
        validate(&self.methods, |method, version| match method {
            CompressionMethod::None => version == 0,
            _ => (1..=999).contains(&version),
        })?;
        if self
            .methods
            .iter()
            .any(|m| m.method != CompressionMethod::None)
            && !self
                .methods
                .iter()
                .any(|m| m.method == CompressionMethod::Deflate)
        {
            return Err(WriteError::InvalidField("missing deflate method"));
        }
        Ok(())
    }
}

impl SegmentPayload for Hikpv1 {
    const TYPE: &'static str = "HIKPV";
    const VERSION: u16 = 1;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }
}

impl Hikpv1 {
    /// Writes a validated, referenced bank segment.
    pub fn encode(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        out.write_payload(number, Some(self.reference), self)
    }
}
