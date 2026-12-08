//! Signature footer segment (`HNSHA`).

use sec::Secret;

use crate::{
    segments::{Segment, SegmentPayload, shared::control_reference},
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
    /// Creates a signature for a message that does not carry a TAN.
    pub fn pin_only<T: Into<String>>(pin: T) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: None,
        }
    }

    /// Creates a signature with both PIN and TAN when the order requires it.
    pub fn with_tan<T: Into<String>, U: Into<String>>(pin: T, tan: U) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: Some(Secret::new(tan.into())),
        }
    }
}

impl WriteDeg for UserSignature {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        deg.de(WireText::an_required(self.pin.reveal(), 99, "PIN")?);
        if let Some(tan) = &self.tan {
            deg.de(WireText::an_required(tan.reveal(), 99, "TAN")?);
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
    /// Validation result; must be absent in an outbound PIN/TAN signature.
    pub validation_result: Option<Vec<u8>>,
    /// PIN and optional TAN.
    pub user_signature: UserSignature,
}

impl Hnsha {
    /// Creates a signature footer for a message that does not carry a TAN.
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

    /// Creates a signature footer with PIN and TAN when the order requires it.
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
        if self.validation_result.is_some() {
            return Err(WriteError::InvalidField("PIN/TAN validation result"));
        }
        seg.deg().de(control_reference(&self.security_reference)?);
        seg.deg();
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

    /// Quotes delimiters inside the mandatory user signature.
    #[test]
    fn quotes_pin_delimiters() {
        let footer = Hnsha::pin_only(5, "REF123", "a+b:c");
        let mut buf = Vec::new();
        footer
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write footer");
        assert_eq!(buf, b"HNSHA:5:2+REF123++a?+b?:c'");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNSHA");
        assert_eq!(segments[0].0[1].0[0].0, b"REF123");
        assert_eq!(segments[0].0[3].0[0].0, b"a+b:c");
    }
}
