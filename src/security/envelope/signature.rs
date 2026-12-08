//! Signature header payload for `HNSHK` version 4 (HBCI B.5.1, PIN/TAN B.9.4).

use std::fmt;

use super::fields::{Certificate, Identification, KeyName, SecurityProfile, Timestamp};
use crate::{
    security::{SecurityError, groups, shape, text},
    segments::shared::control_reference,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Describes the digest operation. HBCI D and Secoder C.2.6 prohibit
/// transmitting a hash parameter value.
#[derive(Clone, Eq, PartialEq)]
pub struct HashAlgorithm {
    /// Usage of the digest.
    pub usage: String,
    /// Algorithm identifier.
    pub algorithm: String,
    /// Identifies the parameter; no parameter value is transmitted.
    pub parameter_name: String,
}

impl fmt::Debug for HashAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HashAlgorithm").finish_non_exhaustive()
    }
}

/// Describes the signature operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignatureAlgorithm {
    /// Usage of the signature.
    pub usage: String,
    /// Algorithm identifier.
    pub algorithm: String,
    /// Operation mode identifier.
    pub mode: String,
}

/// Describes the signing context without enforcing profile-specific policy.
///
/// Decoding this metadata does not authenticate a signature.
#[derive(Clone, Eq, PartialEq)]
pub struct SignatureHeader {
    /// Security procedure and version.
    pub profile: SecurityProfile,
    /// Identifies the requested security function.
    pub function: String,
    /// Pairs this header with its signature trailer.
    pub control_reference: String,
    /// Role of the security supplier.
    pub role: String,
    /// Identifies the signer and security medium.
    pub identification: Identification,
    /// Signature counter, up to sixteen decimal digits.
    pub reference_number: u64,
    /// Security date and time.
    pub timestamp: Timestamp,
    /// Hash operation used to form the digest.
    pub hash: HashAlgorithm,
    /// Signature operation applied to the digest.
    pub signature: SignatureAlgorithm,
    /// Identifies the signing key.
    pub key_name: KeyName,
    /// Certificate supplied by the signer, if present.
    pub certificate: Option<Certificate>,
}

impl fmt::Debug for SignatureHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignatureHeader").finish_non_exhaustive()
    }
}

/// Writes a required variable-width code without normalizing its digits.
fn code(value: &str) -> Result<WireText<'_>, WriteError> {
    WireText::an_required(value, 3, "signature code")
}

impl SignatureHeader {
    /// Reads the body groups following the common segment header.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        groups(s, 11, 12)?;
        for g in [1, 2, 3, 4, 6] {
            shape(s, g, 1, 1)?;
        }
        shape(s, 8, 3, 4)?;
        if s.de(8, 3)
            .is_some_and(|value| !value.is_empty() || s.is_binary(8, 3))
        {
            return Err(SecurityError::Field("hash parameter"));
        }
        shape(s, 9, 3, 3)?;
        if s.de(3, 0) != Some(b"1") || s.is_binary(3, 0) {
            return Err(SecurityError::Field("signature area"));
        }
        let reference = text(s, 2, 0, 14)?;
        control_reference(&reference).map_err(|_| SecurityError::Field("control reference"))?;
        let counter = text(s, 6, 0, 16)?;
        if (counter.len() > 1 && counter.starts_with('0'))
            || !counter.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(SecurityError::Field("signature counter"));
        }
        let reference_number = counter
            .parse()
            .map_err(|_| SecurityError::Field("signature counter"))?;
        Ok(Self {
            profile: SecurityProfile::decode(s, 0)?,
            function: text(s, 1, 0, 3)?,
            control_reference: reference,
            role: text(s, 4, 0, 3)?,
            identification: Identification::decode(s, 5)?,
            reference_number,
            timestamp: Timestamp::decode(s, 7)?,
            hash: HashAlgorithm {
                usage: text(s, 8, 0, 3)?,
                algorithm: text(s, 8, 1, 3)?,
                parameter_name: text(s, 8, 2, 3)?,
            },
            signature: SignatureAlgorithm {
                usage: text(s, 9, 0, 3)?,
                algorithm: text(s, 9, 1, 3)?,
                mode: text(s, 9, 2, 3)?,
            },
            key_name: KeyName::decode(s, 10)?,
            certificate: if s.deg(11).is_some_and(|group| !group.0.is_empty()) {
                Some(Certificate::decode(s, 11)?)
            } else {
                None
            },
        })
    }

    /// Writes the signature header body in wire order.
    pub(super) fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if self.reference_number >= 10_000_000_000_000_000 {
            return Err(WriteError::InvalidField("signature counter"));
        }
        self.profile.write(seg)?;
        seg.deg().de(code(&self.function)?);
        seg.deg().de(control_reference(&self.control_reference)?);
        seg.deg().de(1u16);
        seg.deg().de(code(&self.role)?);
        self.identification.write(seg)?;
        seg.deg().de(self.reference_number.to_string().as_bytes());
        self.timestamp.write(seg)?;
        seg.deg()
            .de(code(&self.hash.usage)?)
            .de(code(&self.hash.algorithm)?)
            .de(code(&self.hash.parameter_name)?);
        seg.deg()
            .de(code(&self.signature.usage)?)
            .de(code(&self.signature.algorithm)?)
            .de(code(&self.signature.mode)?);
        self.key_name.write(seg)?;
        if let Some(cert) = &self.certificate {
            cert.write(seg)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SignatureHeader;
    use crate::{
        parse_message,
        security::SecurityError,
        wire::writer::{MessageWriter, WriteError},
    };

    /// Customer dialog initialization from PIN/TAN F.2.2.
    const PIN: &str = "HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020701:111144+1:999:1+6:10:16+280:10020030:12345:S:0:0'";

    /// Exercises a RAH header with an implicit hash parameter and certificate.
    const RAH: &[u8] = b"HNSHK:2:4+RAH:7+2+a?+b+1+3+1:@3@CID:2+9999999999999999+1:20241231:235959+1:6:1+6:10:19+280:10020030:12345:S:1:2+3:@3@+'\x80'";

    /// Reads a fixture through the wire lexer to retain binary framing.
    fn decode(bytes: &[u8]) -> Result<SignatureHeader, SecurityError> {
        let segments = parse_message(bytes).expect("lexically valid fixture");
        SignatureHeader::decode(&segments[0])
    }

    /// Writes the payload with a fresh segment header.
    fn encode(header: &SignatureHeader) -> Result<Vec<u8>, WriteError> {
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes).append_segment("HNSHK", 2, 4, |seg| header.write(seg))?;
        Ok(bytes)
    }

    #[test]
    fn reads_and_writes_signature_headers() {
        let pin = decode(PIN.as_bytes()).expect("PIN/TAN header");
        assert_eq!(pin.function, "999");
        assert_eq!(pin.control_reference, "654321");
        assert_eq!(pin.reference_number, 3234);
        assert_eq!(pin.signature.mode, "16");
        assert!(pin.certificate.is_none());
        assert_eq!(encode(&pin).expect("encode"), PIN.as_bytes());

        let rah = decode(RAH).expect("generic header");
        assert_eq!(rah.control_reference, "a+b");
        assert_eq!(rah.hash.algorithm, "6");
        assert!(rah.certificate.is_some());
        assert_eq!(encode(&rah).expect("encode"), RAH);
    }

    #[test]
    fn rejects_wrong_shape_framing_and_scalar_values() {
        for (old, new) in [
            ("+999+", "+999:1+"),
            ("+654321+", "+0+"),
            ("+654321+1+", "+654321+XYZ+"),
            ("+654321+1+", "+654321+@1@1+"),
            ("+3234+", "+03234+"),
            ("+3234+", "+10000000000000000+"),
            ("+3234+", "+@1@1+"),
            ("1:999:1", "1:999"),
            ("1:999:1", "1:999:1:abc"),
            ("1:999:1", "1:999:1:@0@"),
            ("1:999:1", "1:999:1:@1@x"),
            ("6:10:16", "6:10:16:19"),
            ("+280:10020030:12345:S:0:0", ""),
            ("'", "+3:@1@x+1'"),
        ] {
            assert!(decode(PIN.replace(old, new).as_bytes()).is_err(), "{new}");
        }
    }

    #[test]
    fn rejects_unrepresentable_outgoing_values() {
        let mut pin = decode(PIN.as_bytes()).expect("PIN/TAN header");
        pin.reference_number = 10_000_000_000_000_000;
        assert!(encode(&pin).is_err());
    }
}
