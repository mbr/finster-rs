//! Checks BPD header policy and version-specific fields against Formals and GV.

use finster::{
    field::job::{JobParameters, SecurityClass},
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hiekps1, Hiekps2, Hikifs2},
    },
};

/// Parses a fixture and checks its header against the requested layout.
fn decode<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError> {
    parse_message(wire).expect("valid wire grammar")[0].decode_as::<T>()
}

/// The Formals HIKIFS example references the HKVVB segment.
#[test]
fn decodes_formals_example_only_with_reference() {
    let value = decode::<Hikifs2>(b"HIKIFS:14:2:5+1+2+1'").expect("valid parameters");
    assert_eq!(
        value.common,
        JobParameters::new(1, 2, SecurityClass::Authentication).expect("valid limits")
    );
    assert!(matches!(
        decode::<Hikifs2>(b"HIKIFS:14:2+1+2+1'"),
        Err(DecodeError::Payload(_))
    ));
    assert!(value.encode(14, None).is_err());
}

/// The BPD prefix limits orders to three digits, signatures to 0..=3, and class to 0..=4.
#[test]
fn rejects_out_of_domain_job_parameters() {
    for body in ["1000+0+0", "1+4+0", "1+0+5"] {
        let wire = format!("HIKIFS:14:2:5+{body}'");
        assert!(matches!(
            decode::<Hikifs2>(wire.as_bytes()),
            Err(DecodeError::Payload(_))
        ));
    }
}

/// GV pp. 90/92 and 801 add the mandatory Base64 flag in HIEKPS:2.
#[test]
fn statement_parameters_gain_a_fourth_flag_in_version_two() {
    assert!(decode::<Hiekps1>(b"HIEKPS:7:1:5+2+1+3+N:N:N'").is_ok());
    assert!(
        decode::<Hiekps2>(b"HIEKPS:7:2:5+2+1+3+N:N:N:J'")
            .expect("version two")
            .base64_kodiert
    );
    assert!(matches!(
        decode::<Hiekps1>(b"HIEKPS:7:1:5+2+1+3+N:N:N:J'"),
        Err(DecodeError::Payload(_))
    ));
    assert!(matches!(
        decode::<Hiekps2>(b"HIEKPS:7:2:5+2+1+3+N:N:N'"),
        Err(DecodeError::Payload(_))
    ));
}
