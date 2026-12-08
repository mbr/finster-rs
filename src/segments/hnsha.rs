//! Signature footer segment (`HNSHA`).

use sec::Secret;

use crate::{
    segments::{Segment, SegmentPayload},
    wire::writer::{DegWriter, SegmentWriter, WireText, WriteDeg, WriteError},
};

/// User-provided authentication data (PIN and optional TAN).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserSignature {
    /// Personal identification number.
    pub pin: Secret<String>,
    /// Transaction authentication number, if required.
    pub tan: Option<Secret<String>>,
}

impl UserSignature {
    /// Creates a signature with PIN only (one-step authentication).
    pub fn pin_only<T: Into<String>>(pin: T) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: None,
        }
    }

    /// Creates a signature with both PIN and TAN (two-step authentication).
    pub fn with_tan<T: Into<String>, U: Into<String>>(pin: T, tan: U) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: Some(Secret::new(tan.into())),
        }
    }
}

impl WriteDeg for UserSignature {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        deg.de(WireText::an(self.pin.reveal())?);
        if let Some(tan) = &self.tan {
            deg.de(WireText::an(tan.reveal())?);
        }
        Ok(())
    }
}

/// Signature footer segment (`HNSHA` version 2).
///
/// Completes a signed block. Contains the actual PIN (and optional TAN) for authentication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnsha {
    /// Reference that must match the corresponding `HNSHK`.
    pub security_reference: String,
    /// Validation result (not used for PIN/TAN).
    pub validation_result: Option<Vec<u8>>,
    /// PIN and optional TAN.
    pub user_signature: UserSignature,
}

impl Hnsha {
    /// Creates a signature footer with PIN only (one-step authentication).
    pub fn pin_only<T: Into<String>, U: Into<String>>(
        seg_num: u16,
        security_reference: T,
        pin: U,
    ) -> Segment<Self> {
        Segment::new(
            seg_num,
            Self {
                security_reference: security_reference.into(),
                validation_result: None,
                user_signature: UserSignature::pin_only(pin),
            },
        )
    }

    /// Creates a signature footer with PIN and TAN (two-step authentication).
    pub fn with_tan<T: Into<String>, U: Into<String>, V: Into<String>>(
        seg_num: u16,
        security_reference: T,
        pin: U,
        tan: V,
    ) -> Segment<Self> {
        Segment::new(
            seg_num,
            Self {
                security_reference: security_reference.into(),
                validation_result: None,
                user_signature: UserSignature::with_tan(pin, tan),
            },
        )
    }
}

impl SegmentPayload for Hnsha {
    const TYPE: &'static str = "HNSHA";
    const VERSION: u16 = 2;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        seg.deg().de(WireText::an(&self.security_reference)?);
        if let Some(data) = &self.validation_result {
            seg.deg().de_binary(data);
        } else {
            seg.deg();
        }
        seg.write_deg(&self.user_signature)
    }
}

#[cfg(test)]
mod tests {
    use super::Hnsha;
    use crate::wire::{
        parse_segments,
        writer::{MessageWriter, WriteError},
    };

    #[test]
    fn pin_only_serializes() {
        let footer = Hnsha::pin_only(5, "REF123", "secret");
        let mut buf = Vec::new();
        footer
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write footer");
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNSHA:5:2+REF123++secret'"));
    }

    #[test]
    fn with_tan_serializes() {
        let footer = Hnsha::with_tan(5, "REF123", "secret", "123456");
        let debug = format!("{footer:?}");
        assert!(!debug.contains("secret"));
        assert!(!debug.contains("123456"));
        let mut buf = Vec::new();
        footer
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write footer");
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+secret:123456'"));
    }

    /// Rejects invalid secret text without appending a partial signed footer.
    #[test]
    fn invalid_tan_leaves_message_unchanged() {
        let footer = Hnsha::with_tan(5, "REF123", "test-pin", "bad\ntan");
        let mut buf = b"previous'".to_vec();
        assert_eq!(
            footer.write_to(&mut MessageWriter::new(&mut buf)),
            Err(WriteError::InvalidCharacter)
        );
        assert_eq!(buf, b"previous'");
    }

    /// Preserves opaque validation bytes next to a text signature.
    #[test]
    fn validation_result_uses_binary_framing() {
        let mut footer = Hnsha::pin_only(5, "REF123", "secret");
        footer.inner.validation_result = Some(b"\xff+'\0".to_vec());
        let mut buf = Vec::new();
        footer
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write footer");
        assert_eq!(buf, b"HNSHA:5:2+REF123+@4@\xff+'\0+secret'");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNSHA");
        assert_eq!(segments[0].0[1].0[0].0, b"REF123");
        assert_eq!(segments[0].0[2].0[0].0, b"\xff+'\0");
        assert_eq!(segments[0].0[3].0[0].0, b"secret");
    }
}
