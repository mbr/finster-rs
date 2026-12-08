//! Secoder wire segments. These codecs do not sign, verify or display orders.

pub mod parameters;

use parameters::Parameters;
use sec::Secret;

use super::{
    SecurityError, binary, groups,
    media::reader::{self, Reader},
    number, shape, text,
};
use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, WireText},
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
pub struct Order {
    /// Profile used by the signing key.
    pub profile: Profile,
    /// Identifies the corresponding signature header.
    pub control_reference: Secret<String>,
    /// Signature material supplied by the caller.
    pub signature: Signature,
    /// Optional continuation token.
    pub continuation: Option<Secret<String>>,
}

/// Version-one segments defined by the Secoder specification.
pub enum Secoder {
    /// Customer signature (`HKAZS`).
    Order(Order),
    /// Bank acknowledgement (`HIAZS`, process 7, no unsupported fields).
    Acknowledgement,
    /// Bank parameter segment for alternative security or visualization.
    Parameters(Parameters),
    /// Reader management request, response or parameters.
    Reader(Reader),
}

/// Checks the Secoder restriction on shared `HIHSIS` reader parameters.
///
/// This check requires knowledge of the selected profile. The shared reader
/// wire codec accepts both settings of the confirmation flag.
pub fn validate_reader(reader: &Reader) -> Result<(), SecurityError> {
    if matches!(
        reader,
        Reader::Parameters {
            confirmation_required: true,
            ..
        }
    ) {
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

/// Decodes the supported Secoder segment shapes from typed wire data.
pub fn decode(s: &ParsedSegment) -> Result<Secoder, SecurityError> {
    if s.version() != 1 {
        return Err(SecurityError::Unsupported);
    }
    match s.seg_type() {
        "HKAZS" => {
            if s.reference().is_some() {
                return Err(SecurityError::Field("segment reference"));
            }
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
            Ok(Secoder::Order(Order {
                profile,
                control_reference,
                signature,
                continuation,
            }))
        }
        "HIAZS" => {
            if s.reference().is_none() {
                return Err(SecurityError::Field("segment reference"));
            }
            groups(s, 1, 6)?;
            shape(s, 0, 1, 1)?;
            if number(s, 0, 0, 1)? != 7 {
                return Err(SecurityError::Field("signature process"));
            }
            for i in 1..6 {
                omitted(s, i)?;
            }
            Ok(Secoder::Acknowledgement)
        }
        "HIAZSS" | "HIVISS" => Parameters::decode(s).map(Secoder::Parameters),
        "HKHSI" | "HIHSI" | "HIHSIS" => reader::decode(s).map(Secoder::Reader),
        _ => Err(SecurityError::Unsupported),
    }
}

impl Secoder {
    /// Appends a validated segment, referencing the customer segment for replies.
    pub fn write(
        &self,
        w: &mut MessageWriter<'_>,
        seq: u16,
        reference: Option<u16>,
    ) -> Result<(), SecurityError> {
        match self {
            Self::Order(o) => {
                if reference.is_some() {
                    return Err(SecurityError::Field("segment reference"));
                }
                let (method, version) = o.profile.fields()?;
                let control =
                    WireText::an_required(o.control_reference.reveal(), 14, "control reference")
                        .map_err(SecurityError::Write)?;
                let continuation = o
                    .continuation
                    .as_ref()
                    .map(|v| WireText::an_required(v.reveal(), 35, "continuation"))
                    .transpose()
                    .map_err(SecurityError::Write)?;
                let (confirmation, order) = match &o.signature {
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
                    return Err(SecurityError::Field("signature length"));
                }
                let mut seg = w.segment("HKAZS", seq, 1).map_err(SecurityError::Write)?;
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
            Self::Acknowledgement => {
                let reference = reference.ok_or(SecurityError::Field("segment reference"))?;
                w.segment_with_reference("HIAZS", seq, 1, reference)
                    .map_err(SecurityError::Write)?
                    .deg()
                    .de(7u16);
                Ok(())
            }
            Self::Parameters(p) => p.write(w, seq, reference),
            Self::Reader(r) => r.write(w, seq, reference),
        }
    }
}
