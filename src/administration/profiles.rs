//! Bank capability advertisements (Formals D.4, D.5 and dictionary U).
//!
//! These describe available methods, not a choice of security envelope or a
//! compression implementation. The reference identifies the customer's `HKVVB`.

mod body;

use crate::{
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WriteError},
    },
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
    fn code(self) -> &'static [u8] {
        match self {
            Self::Ddv => b"DDV",
            Self::Rah => b"RAH",
            Self::Rdh => b"RDH",
            Self::Pin => b"PIN",
        }
    }

    /// Selects a method by exact wire spelling.
    fn decode(bytes: &[u8]) -> Result<Self, WriteError> {
        [Self::Ddv, Self::Rah, Self::Rdh, Self::Pin]
            .into_iter()
            .find(|m| m.code() == bytes)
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
    fn decode(bytes: &[u8]) -> Result<Self, WriteError> {
        let code = number(bytes)?;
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
fn number(bytes: &[u8]) -> Result<u16, WriteError> {
    if !(1..=3).contains(&bytes.len())
        || (bytes.len() > 1 && bytes[0] == b'0')
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(WriteError::InvalidField("method number"));
    }
    Ok(bytes.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')))
}

/// Reads nonempty repeated method groups without accepting binary-framed text.
fn offers<M>(
    seg: &ParsedSegment,
    start: usize,
    method: fn(&[u8]) -> Result<M, WriteError>,
) -> Result<Vec<Supported<M>>, WriteError> {
    if seg.deg(start).is_none() || seg.deg(start + 9).is_some() {
        return Err(WriteError::InvalidField("method count"));
    }
    let mut list = Vec::new();
    while let Some(group) = seg.deg(start + list.len()) {
        let fields = &group.0;
        if !(2..=10).contains(&fields.len())
            || (0..fields.len()).any(|i| seg.is_binary(start + list.len(), i))
        {
            return Err(WriteError::InvalidField("method group"));
        }
        list.push(Supported {
            method: method(&fields[0].0)?,
            versions: fields[1..]
                .iter()
                .map(|de| number(&de.0))
                .collect::<Result<_, _>>()?,
        });
    }
    Ok(list)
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
#[derive(Clone, Debug, Eq, PartialEq)]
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
    type DecodeError = WriteError;

    const TYPE: &'static str = "HISHV";
    const VERSION: u16 = 3;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.validate()?;
        seg.deg().de(if self.mixing_allowed {
            b"J".as_slice()
        } else {
            b"N".as_slice()
        });
        for m in &self.methods {
            let mut group = seg.deg();
            group.de(m.method.code());
            for version in &m.versions {
                group.de(version);
            }
        }
        Ok(())
    }

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        let reference = seg.reference().ok_or(WriteError::InvalidHeader)?;
        let mixing_allowed = match (seg.de(0, 0), seg.de(0, 1), seg.is_binary(0, 0)) {
            (Some(b"J"), None, false) => true,
            (Some(b"N"), None, false) => false,
            _ => return Err(WriteError::InvalidField("mixing allowed")),
        };
        let response = Self {
            reference,
            mixing_allowed,
            methods: offers(seg, 1, SecurityMethod::decode)?,
        };
        response.validate()?;
        Ok(response)
    }
}

impl Hishv3 {
    /// Writes a validated, referenced bank segment.
    pub fn encode(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        out.append_with_reference(
            Self::TYPE,
            number,
            Self::VERSION,
            Some(self.reference),
            |seg| self.write(seg),
        )
    }
}

/// Compression methods advertised by `HIKPV:1`.
#[derive(Clone, Debug, Eq, PartialEq)]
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
    type DecodeError = WriteError;

    const TYPE: &'static str = "HIKPV";
    const VERSION: u16 = 1;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.validate()?;
        for m in &self.methods {
            let mut group = seg.deg();
            group.de(m.method as u16);
            for version in &m.versions {
                group.de(version);
            }
        }
        Ok(())
    }

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        let response = Self {
            reference: seg.reference().ok_or(WriteError::InvalidHeader)?,
            methods: offers(seg, 0, CompressionMethod::decode)?,
        };
        response.validate()?;
        Ok(response)
    }
}

impl Hikpv1 {
    /// Writes a validated, referenced bank segment.
    pub fn encode(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        out.append_with_reference(
            Self::TYPE,
            number,
            Self::VERSION,
            Some(self.reference),
            |seg| self.write(seg),
        )
    }
}
