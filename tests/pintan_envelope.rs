//! Outbound envelope vectors from FinTS 3.0 PIN/TAN B.9 and F.2.2.

use finster::{
    segments::{
        Segment,
        hnvsd::Hnvsd,
        hnvsk::{CompressionFunction, Hnvsk},
        shared::{DatetimeType, KeyType, SecurityFunction, SecurityProfile, SecurityRole},
    },
    wire::writer::MessageWriter,
};
use jiff::civil::date;

/// Supplies the inputs of the F.2.2 customer initialization example.
fn header() -> Segment<Hnvsk> {
    Hnvsk::pin_tan(
        "10020030",
        "12345",
        "2",
        date(2002, 6, 10).at(10, 20, 44, 0),
    )
}

/// Checks all header fields, including the absent IV and certificate.
#[test]
fn header_matches_customer_example() {
    let mut wire = Vec::new();
    header()
        .write_to(&mut MessageWriter::new(&mut wire))
        .expect("serialize HNVSK");
    assert_eq!(wire, b"HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'");
}

/// B.9.1 changes the profile version, not the encryption function, for PIN:2.
#[test]
fn two_step_header_still_declares_plaintext() {
    let mut header = header();
    header.inner.security_profile = SecurityProfile::PinTanTwoStep;
    let mut wire = Vec::new();
    header
        .write_to(&mut MessageWriter::new(&mut wire))
        .expect("serialize HNVSK");
    assert_eq!(wire, b"HNVSK:998:3+PIN:2+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'");
}

/// A PIN/TAN header must agree with the uncompressed plaintext container.
#[test]
fn rejects_inconsistent_security_fields() {
    let mutations: &[fn(&mut Hnvsk)] = &[
        |h| {
            h.security_profile = SecurityProfile::Unknown {
                method: "RDH".into(),
                version: "10".into(),
            }
        },
        |h| h.security_function = SecurityFunction::OneStep,
        |h| h.security_role = SecurityRole::Wit,
        |h| h.security_id_details.cid = Some(vec![7]),
        |h| h.security_datetime.datetime_type = DatetimeType::Crt,
        |h| h.key_name.key_type = KeyType::Signature,
        |h| h.compression_function = CompressionFunction::Unknown(b'2'),
    ];
    for mutate in mutations {
        let mut header = header();
        mutate(&mut header.inner);
        let mut wire = Vec::new();
        assert!(header.write_to(&mut MessageWriter::new(&mut wire)).is_err());
        assert!(wire.is_empty());
    }
}

/// B.9.10 and Formals H.1 require one unchanged byte-counted payload.
#[test]
fn container_carries_unescaped_inner_wire_bytes() {
    let mut wire = Vec::new();
    Hnvsd::new(999, b"HKABC:2:1+@6@\xff\0'?:+'".to_vec())
        .write_to(&mut MessageWriter::new(&mut wire))
        .expect("serialize HNVSD");
    assert_eq!(wire, b"HNVSD:999:1+@20@HKABC:2:1+@6@\xff\0'?:+''");
}

/// An outbound PIN/TAN data container cannot hold zero inner segments.
#[test]
fn empty_container_is_rejected() {
    let mut wire = Vec::new();
    assert!(
        Hnvsd::new(999, Vec::new())
            .write_to(&mut MessageWriter::new(&mut wire))
            .is_err()
    );
    assert!(wire.is_empty());
}

/// The envelope has dedicated numbers outside normal sequencing (Formals B.8).
#[test]
fn incorrect_envelope_numbers_are_rejected() {
    let mut header = header();
    header.seg_num = 2;
    let mut wire = Vec::new();
    assert!(header.write_to(&mut MessageWriter::new(&mut wire)).is_err());
    assert!(
        Hnvsd::new(998, b"HKABC:2:1'".to_vec())
            .write_to(&mut MessageWriter::new(&mut wire))
            .is_err()
    );
    assert!(wire.is_empty());
}
