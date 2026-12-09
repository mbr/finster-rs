//! Signature header payload for `HNSHK` version 4 (HBCI B.5.1, PIN/TAN B.9.4).

use std::fmt;

use super::Hnshk4;
use crate::segments::SegmentPayload;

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

impl fmt::Debug for Hnshk4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(Self::TYPE).finish_non_exhaustive()
    }
}

impl SegmentPayload for Hnshk4 {
    const TYPE: &'static str = "HNSHK";
    const VERSION: u16 = 4;
}

#[cfg(test)]
mod tests {
    use super::Hnshk4;
    use crate::{
        parse_message,
        segments::DecodeError,
        wire::writer::{MessageWriter, WriteError},
    };

    /// Customer dialog initialization from PIN/TAN F.2.2.
    const PIN: &str = "HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020701:111144+1:999:1+6:10:16+280:10020030:12345:S:0:0'";

    /// Exercises a RAH header with an implicit hash parameter and certificate.
    const RAH: &[u8] = b"HNSHK:2:4+RAH:7+2+a?+b+1+3+1:@3@CID:2+9999999999999999+1:20241231:235959+1:6:1+6:10:19+280:10020030:12345:S:1:2+3:@3@+'\x80'";

    /// Reads a fixture through the wire lexer to retain binary framing.
    fn decode(bytes: &[u8]) -> Result<Hnshk4, DecodeError> {
        let segments = parse_message(bytes).expect("lexically valid fixture");
        segments[0].decode_as()
    }

    /// Writes the payload with a fresh segment header.
    fn encode(header: &Hnshk4) -> Result<Vec<u8>, WriteError> {
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes).write_payload(2, None, header)?;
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
    fn validates_optional_fields_in_signature_headers() {
        let header = "HNSHK:2:4+RAH:7+2+REF+1+3+2::system+1+1:20240229:000001+1:6:1+6:10:19+040::Alice:S:0:1+3:@1@x'";
        for timestamp in ["1", "1:20240229", "1:20240229:000001"] {
            assert!(decode(header.replace("1:20240229:000001", timestamp).as_bytes()).is_ok());
        }
        for (valid, invalid) in [
            ("1:20240229:000001", "1::000001"),
            ("20240229", "20230229"),
            ("000001", "000060"),
            ("20240229", "@8@20240229"),
            ("2::system", "2:@0@:system"),
            ("2::system", "2:card"),
            ("3:@1@x", "3:certificate"),
        ] {
            assert!(decode(header.replace(valid, invalid).as_bytes()).is_err());
        }
    }

    #[test]
    fn rejects_unrepresentable_outgoing_values() {
        let mut pin = decode(PIN.as_bytes()).expect("PIN/TAN header");
        pin.reference_number = 10_000_000_000_000_000;
        assert!(encode(&pin).is_err());
    }
}
