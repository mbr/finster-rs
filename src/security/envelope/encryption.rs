//! Structural codec for the FinTS encryption header (`HNVSK:3`, HBCI B.5.3).
//! Codes describe the transmitted operation; decoding does not authorize an
//! algorithm or enforce security-profile policy.

use std::fmt;

use sec::Secret;

use super::Hnvsk3;
use crate::segments::SegmentPayload;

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

impl fmt::Debug for Hnvsk3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(Self::TYPE).finish_non_exhaustive()
    }
}

impl SegmentPayload for Hnvsk3 {
    const TYPE: &'static str = "HNVSK";
    const VERSION: u16 = 3;
}

#[cfg(test)]
mod tests {
    use sec::Secret;

    use super::Hnvsk3;
    use crate::{
        parse_message,
        segments::DecodeError,
        wire::writer::{MessageWriter, WriteError},
    };

    /// Customer dialog initialization in PIN/TAN F.2.2, with actual filler bytes.
    const PIN: &[u8] = b"HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'";

    /// Synthetic RAH payload exercising non-PIN values and binary delimiters.
    const RAH: &[u8] = b"HNVSK:998:3+RAH:7+4+4+1:@3@CID:2+1:20020610:102044+2:18:14:@3@+:':6:1+280:10020030:12345:V:7:2+6+3:@3@\0+''";

    /// Decodes one independently framed wire segment.
    fn decode(bytes: &[u8]) -> Result<Hnvsk3, DecodeError> {
        let segments = parse_message(bytes).expect("valid FinTS framing");
        segments[0].decode_as()
    }

    /// Writes the payload under a fixture header.
    fn encode(header: &Hnvsk3) -> Result<Vec<u8>, WriteError> {
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes).write_payload(998, None, header)?;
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
        let oversized = format!("@513@{}", "A".repeat(513));
        assert!(decode(pin.replace("@8@\0\0\0\0\0\0\0\0", &oversized).as_bytes()).is_err());
        let mut header = decode(PIN).expect("valid PIN/TAN");
        header.algorithm.key = Secret::new(vec![0; 513]);
        assert!(encode(&header).is_err());
    }
}
