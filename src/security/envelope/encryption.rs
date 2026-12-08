//! Structural codec for the FinTS encryption header (`HNVSK:3`, HBCI B.5.3).
//! Codes describe the transmitted operation; decoding does not authorize an
//! algorithm or enforce security-profile policy.

use std::fmt;

use sec::Secret;

use super::fields::{Certificate, Identification, KeyName, SecurityProfile, Timestamp};
use crate::{
    security::{SecurityError, binary, groups, shape, text},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Maximum size in bytes of an encryption algorithm parameter.
const PARAMETER_LIMIT: usize = 512;

/// Validates a required encryption header code (`code ..3`).
fn code(value: &str) -> Result<WireText<'_>, WriteError> {
    WireText::an_required(value, 3, "encryption header code")
}

/// Reads a code which occupies an entire group.
fn single_code(s: &ParsedSegment, g: usize) -> Result<String, SecurityError> {
    shape(s, g, 1, 1)?;
    text(s, g, 0, 3)
}

/// Encryption algorithm and parameters in HBCI's `Verschluesselungsalgorithmus` DEG.
#[derive(Clone, Eq, PartialEq)]
pub struct EncryptionAlgorithm {
    /// Usage of the encryption algorithm.
    pub usage: String,
    /// Cipher operating mode.
    pub mode: String,
    /// Cipher identifier.
    pub cipher: String,
    /// Key parameter bytes, including any PIN/TAN filler.
    pub key: Secret<Vec<u8>>,
    /// Interpretation of the key parameter.
    pub key_parameter_id: String,
    /// Identifies the IV; HBCI D prohibits transmitting its value.
    pub iv_parameter_id: String,
}

impl fmt::Debug for EncryptionAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptionAlgorithm")
            .finish_non_exhaustive()
    }
}

impl EncryptionAlgorithm {
    /// Reads the six algorithm elements, rejecting any explicit IV.
    fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        shape(s, g, 6, 6)?;
        Ok(Self {
            usage: text(s, g, 0, 3)?,
            mode: text(s, g, 1, 3)?,
            cipher: text(s, g, 2, 3)?,
            key: Secret::new(binary(s, g, 3, PARAMETER_LIMIT)?.to_vec()),
            key_parameter_id: text(s, g, 4, 3)?,
            iv_parameter_id: text(s, g, 5, 3)?,
        })
    }

    /// Writes the binary key parameter and IV identifier, but no IV value.
    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if !(1..=PARAMETER_LIMIT).contains(&self.key.reveal().len()) {
            return Err(WriteError::InvalidField("encryption algorithm parameter"));
        }
        let mut deg = seg.deg();
        deg.de(code(&self.usage)?)
            .de(code(&self.mode)?)
            .de(code(&self.cipher)?)
            .de_binary(self.key.reveal())
            .de(code(&self.key_parameter_id)?)
            .de(code(&self.iv_parameter_id)?);
        Ok(())
    }
}

/// Describes how the enclosed message data is secured and compressed.
#[derive(Clone, Eq, PartialEq)]
pub struct EncryptionHeader {
    /// Security profile for this envelope.
    pub profile: SecurityProfile,
    /// Security function code, including `998` for PIN/TAN plaintext.
    pub function: String,
    /// Role of the security supplier.
    pub role: String,
    /// Identification of the security party.
    pub identification: Identification,
    /// Time of the security operation.
    pub timestamp: Timestamp,
    /// Encryption algorithm and its transmitted parameters.
    pub algorithm: EncryptionAlgorithm,
    /// Identifies the encryption key.
    pub key_name: KeyName,
    /// Message compression function code.
    pub compression: String,
    /// Certificate supplied by the security party.
    pub certificate: Option<Certificate>,
}

impl fmt::Debug for EncryptionHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptionHeader").finish_non_exhaustive()
    }
}

impl EncryptionHeader {
    /// Reads an encryption header payload after segment version dispatch.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        groups(s, 8, 9)?;
        Ok(Self {
            profile: SecurityProfile::decode(s, 0)?,
            function: single_code(s, 1)?,
            role: single_code(s, 2)?,
            identification: Identification::decode(s, 3)?,
            timestamp: Timestamp::decode(s, 4)?,
            algorithm: EncryptionAlgorithm::decode(s, 5)?,
            key_name: KeyName::decode(s, 6)?,
            compression: single_code(s, 7)?,
            certificate: s.deg(8).map(|_| Certificate::decode(s, 8)).transpose()?,
        })
    }

    /// Writes only the payload, omitting unused trailing optionals.
    pub(super) fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.profile.write(seg)?;
        seg.deg().de(code(&self.function)?);
        seg.deg().de(code(&self.role)?);
        self.identification.write(seg)?;
        self.timestamp.write(seg)?;
        self.algorithm.write(seg)?;
        self.key_name.write(seg)?;
        seg.deg().de(code(&self.compression)?);
        if let Some(certificate) = &self.certificate {
            certificate.write(seg)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use sec::Secret;

    use super::{EncryptionHeader, PARAMETER_LIMIT};
    use crate::{
        parse_message,
        security::SecurityError,
        wire::writer::{MessageWriter, WriteError},
    };

    /// Customer dialog initialization in PIN/TAN F.2.2, with actual filler bytes.
    const PIN: &[u8] = b"HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'";

    /// Synthetic RAH payload exercising non-PIN values and binary delimiters.
    const RAH: &[u8] = b"HNVSK:998:3+RAH:7+4+4+1:@3@CID:2+1:20020610:102044+2:18:14:@3@+:':6:1+280:10020030:12345:V:7:2+6+3:@3@\0+''";

    /// Decodes one independently framed wire segment.
    fn decode(bytes: &[u8]) -> Result<EncryptionHeader, SecurityError> {
        let segments = parse_message(bytes).expect("valid FinTS framing");
        EncryptionHeader::decode(&segments[0])
    }

    /// Writes the payload under a fixture header.
    fn encode(header: &EncryptionHeader) -> Result<Vec<u8>, WriteError> {
        let mut bytes = vec![];
        let mut message = MessageWriter::new(&mut bytes);
        header.write(&mut message.segment("HNVSK", 998, 3)?)?;
        Ok(bytes)
    }

    #[test]
    fn decodes_and_reproduces_independent_headers() {
        let pin = decode(PIN).expect("PIN/TAN F.2.2");
        assert_eq!(pin.function, "998");
        assert_eq!(pin.algorithm.key.reveal().as_slice(), [0; 8]);
        assert_eq!(pin.algorithm.iv_parameter_id, "1");
        assert!(pin.certificate.is_none());
        assert_eq!(encode(&pin).expect("encode PIN/TAN"), PIN);

        let rah = decode(RAH).expect("RAH header");
        assert_eq!(rah.algorithm.key.reveal(), b"+:'");
        assert_eq!(rah.algorithm.iv_parameter_id, "1");
        assert_eq!(rah.compression, "6");
        assert!(rah.certificate.is_some());
        assert_eq!(encode(&rah).expect("encode RAH"), RAH);
    }

    #[test]
    fn rejects_invalid_algorithm_fields_and_payload_shape() {
        let pin = std::str::from_utf8(PIN).expect("ASCII fixture");
        for (original, malformed) in [
            ("+998+", "+998:1+"),
            ("+998+", "+@3@998+"),
            ("@8@\0\0\0\0\0\0\0\0", "12345678"),
            (":5:1+", ":5+"),
            (":5:1+", ":5:1:+"),
            (":5:1+", ":5:1:iv+"),
            (":5:1+", ":5:1:@0@+"),
            (":5:1+", ":5:1:@1@x+"),
            (":5:1+", ":5:1:@1@x:8+"),
            ("+0'", "'"),
            ("+0'", "+0+'"),
            ("+0'", "+0++'"),
        ] {
            assert!(
                decode(pin.replace(original, malformed).as_bytes()).is_err(),
                "{malformed:?}"
            );
        }
        let oversized = format!("@513@{}", "A".repeat(PARAMETER_LIMIT + 1));
        assert!(decode(pin.replace("@8@\0\0\0\0\0\0\0\0", &oversized).as_bytes()).is_err());
        let mut header = decode(PIN).expect("valid PIN/TAN");
        header.algorithm.key = Secret::new(vec![0; PARAMETER_LIMIT + 1]);
        assert!(encode(&header).is_err());
    }
}
