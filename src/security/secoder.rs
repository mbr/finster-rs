//! Secoder wire segments. These codecs do not sign, verify or display orders.

mod parameters;
mod signature;

use ::serde::Deserialize;
use sec::Secret;

use super::{SecurityError, binary, groups, media::Hihsis1, number, shape, text};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    serde::value::Body,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Maximum size in bytes of either Secoder signature.
const SIGNATURE_LIMIT: usize = 4 * 1024;

/// Security profile named by a function-811 request (Secoder C.2.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    /// RSA/DES hybrid profile version.
    Rdh(u16),
    /// RSA/AES hybrid profile version.
    Rah(u16),
}

impl Profile {
    /// Returns the profile components permitted by the Secoder specification.
    fn fields(self) -> Result<(&'static [u8], u16), SecurityError> {
        match self {
            Self::Rdh(v @ (3 | 5..=9)) => Ok((b"RDH", v)),
            Self::Rah(v @ (7 | 9)) => Ok((b"RAH", v)),
            _ => Err(SecurityError::Field("security profile")),
        }
    }
}

/// Customer signature for a visualized or native order.
#[derive(Debug)]
pub enum Signature {
    /// Process 6: includes proof of visualization.
    Visualized {
        /// Visualization confirmation signature.
        confirmation: Secret<Vec<u8>>,
        /// Signature over the order and visualization data.
        order: Secret<Vec<u8>>,
    },
    /// Process 7: native profile signature without visualization.
    Native(Secret<Vec<u8>>),
}

/// Function-811 customer security data (`HKAZS:1`).
#[derive(Debug)]
pub struct Hkazs1 {
    /// Profile used by the signing key.
    pub profile: Profile,
    /// Identifies the corresponding signature header.
    pub control_reference: Secret<String>,
    /// Signature material supplied by the caller.
    pub signature: Signature,
    /// Optional continuation token.
    pub continuation: Option<Secret<String>>,
}

/// Bank acknowledgement of a native signature (`HIAZS:1`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hiazs1;

/// Alternative security procedures offered for particular orders (`HIAZSS:1`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hiazss1 {
    /// Bank limits for the parameterized transaction.
    pub header: JobParameters,
    /// One compound transaction/version record per DE.
    pub transactions: Vec<String>,
}

/// Display metadata and transaction-specific bindings (`HIVISS:1`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hiviss1 {
    /// Bank limits for the parameterized transaction.
    pub header: JobParameters,
    /// Ordered display datasets; two datasets may share an index.
    pub display_table: String,
    /// Ordered visualization instructions, one compound DE per transaction.
    pub rules: Vec<String>,
}

/// Checks the Secoder restriction on shared `HIHSIS` reader parameters.
///
/// This check requires knowledge of the selected profile. The shared reader
/// wire codec accepts both settings of the confirmation flag.
pub fn validate_reader(reader: &Hihsis1) -> Result<(), SecurityError> {
    if reader.confirmation_required {
        return Err(SecurityError::Field("Secoder confirmation requirement"));
    }
    Ok(())
}

/// Requires an omitted DEG, not an empty binary element or a composite.
fn omitted(s: &ParsedSegment, g: usize) -> Result<(), SecurityError> {
    if s.deg(g).is_some_and(|group| !group.0.is_empty()) {
        return Err(SecurityError::Field("unexpected Secoder field"));
    }
    Ok(())
}

/// Checks whether the header reference is required or forbidden.
fn check_reference(s: &ParsedSegment, referenced: bool) -> Result<(), SecurityError> {
    if s.reference().is_some() != referenced {
        return Err(SecurityError::Field("segment reference"));
    }
    Ok(())
}

impl SegmentPayload for Hkazs1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HKAZS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference(s, false)?;
        groups(s, 6, 11)?;
        for i in [0, 2, 5] {
            shape(s, i, 1, 1)?;
        }
        shape(s, 1, 2, 2)?;
        let version = number(s, 1, 1, 3)? as u16;
        let profile = match text(s, 1, 0, 3)?.as_str() {
            "RDH" => Profile::Rdh(version),
            "RAH" => Profile::Rah(version),
            _ => return Err(SecurityError::Field("security profile")),
        };
        profile.fields()?;
        let control_reference = Secret::new(text(s, 2, 0, 14)?);
        for i in [3, 6, 7, 8, 9] {
            omitted(s, i)?;
        }
        let order = Secret::new(binary(s, 5, 0, SIGNATURE_LIMIT)?.to_vec());
        let signature = match number(s, 0, 0, 1)? {
            6 => {
                shape(s, 4, 1, 1)?;
                Signature::Visualized {
                    confirmation: Secret::new(binary(s, 4, 0, SIGNATURE_LIMIT)?.to_vec()),
                    order,
                }
            }
            7 => {
                omitted(s, 4)?;
                Signature::Native(order)
            }
            _ => return Err(SecurityError::Field("signature process")),
        };
        let continuation = if s.deg(10).is_some_and(|group| !group.0.is_empty()) {
            shape(s, 10, 1, 1)?;
            Some(Secret::new(text(s, 10, 0, 35)?))
        } else {
            None
        };
        Ok(Self {
            profile,
            control_reference,
            signature,
            continuation,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        let (method, version) = self.profile.fields()?;
        let control =
            WireText::an_required(self.control_reference.reveal(), 14, "control reference")?;
        let continuation = self
            .continuation
            .as_ref()
            .map(|v| WireText::an_required(v.reveal(), 35, "continuation"))
            .transpose()?;
        let (confirmation, order) = match &self.signature {
            Signature::Native(v) => (None, v),
            Signature::Visualized {
                confirmation,
                order,
            } => (Some(confirmation), order),
        };
        if !std::iter::once(order)
            .chain(confirmation)
            .all(|s| (1..=SIGNATURE_LIMIT).contains(&s.reveal().len()))
        {
            return Err(WriteError::InvalidField("signature length"));
        }
        seg.deg().de(if confirmation.is_some() { 6u16 } else { 7 });
        seg.deg().de(method).de(version);
        seg.deg().de(control);
        seg.deg();
        let mut proof = seg.deg();
        if let Some(signature) = confirmation {
            proof.de_binary(signature.reveal());
        }
        seg.deg().de_binary(order.reveal());
        if let Some(token) = continuation {
            for _ in 0..4 {
                seg.deg();
            }
            seg.deg().de(token);
        }
        Ok(())
    }
}

impl SegmentPayload for Hiazs1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HIAZS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference(s, true)?;
        groups(s, 1, 6)?;
        shape(s, 0, 1, 1)?;
        if number(s, 0, 0, 1)? != 7 {
            return Err(SecurityError::Field("signature process"));
        }
        for i in 1..6 {
            omitted(s, i)?;
        }
        Ok(Self)
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        seg.deg().de(7u16);
        Ok(())
    }
}
