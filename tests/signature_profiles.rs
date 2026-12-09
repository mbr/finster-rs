//! Outbound security segments against the FinTS 3.0 PIN/TAN and HBCI schemas.

use finster::{
    field::security::envelope::fields::KeyType,
    parse_message,
    segments::{
        Segment, SegmentPayload,
        hn::{Hnsha2, Hnshk4},
    },
    wire::writer::{MessageWriter, WriteError},
};
use jiff::civil::date;
use sec::Secret;

/// Inputs from the PIN/TAN appendix's single-signature dialog initialization.
fn header() -> Segment<Hnshk4> {
    Hnshk4::one_step(
        2,
        "654321",
        3234,
        "10020030",
        "12345",
        "2",
        date(2002, 7, 1).at(11, 11, 44, 0),
    )
}

/// Serializes a segment independently of the dialog and parser.
fn wire<T: SegmentPayload>(value: &Segment<T>) -> Vec<u8> {
    let mut out = vec![];
    value
        .write_to(&mut MessageWriter::new(&mut out))
        .expect("valid signature");
    out
}

/// Checks that invalid fields cannot append any partial segment.
fn rejects<T: SegmentPayload>(value: &Segment<T>) {
    let mut out = b"prefix'".to_vec();
    assert!(value.write_to(&mut MessageWriter::new(&mut out)).is_err());
    assert_eq!(out, b"prefix'");
}

#[test]
fn pin_tan_vectors() {
    let mut sig = header();
    assert_eq!(wire(&sig), b"HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020701:111144+1:999:1+6:10:16+280:10020030:12345:S:0:0'");
    assert_eq!(
        wire(&Hnsha2::pin_only(5, "654321", "83427")),
        b"HNSHA:5:2+654321++83427'"
    );
    assert_eq!(
        wire(&Hnsha2::with_tan(5, "654321", "83427", "954378")),
        b"HNSHA:5:2+654321++83427:954378'"
    );
    sig.inner.profile.version = 2;
    sig.inner.function = "997".into();
    assert_eq!(wire(&sig), b"HNSHK:2:4+PIN:2+997+654321+1+1+1::2+3234+1:20020701:111144+1:999:1+6:10:16+280:10020030:12345:S:0:0'");
}

/// The signer role and the software sender are distinct fields.
#[test]
fn writes_supplier_roles_and_quoted_software_identification() {
    let mut sig = header();
    sig.inner.control_reference = "A+B".into();
    sig.inner.identification.system_id = Some(Secret::new("S\u{ff}:".into()));
    for role in ["3", "4"] {
        sig.inner.role = role.into();
        let bytes = wire(&sig);
        assert!(bytes.windows(8).any(|s| s == b"1::S\xff?:+"));
        let parsed = parse_message(&bytes).expect("signature header");
        assert_eq!(
            parsed[0].decode_as::<Hnshk4>().expect("signature header"),
            sig.inner
        );
        assert_eq!(parsed[0].de(3, 0), Some(b"1".as_slice()));
        assert!(!parsed[0].is_binary(5, 2));
    }
}

/// The wire contains the quoted credentials; debug output must not.
#[test]
fn quotes_and_redacts_user_credentials() {
    let footer = Hnsha2::with_tan(5, "REF123", "private+pin:code", "private-tan");
    let debug = format!("{footer:?}");
    assert!(!debug.contains("private"));
    let bytes = wire(&footer);
    assert_eq!(bytes, b"HNSHA:5:2+REF123++private?+pin?:code:private-tan'");
    let parsed = parse_message(&bytes).expect("quoted credentials");
    assert_eq!(
        parsed[0].decode_as::<Hnsha2>().expect("signature trailer"),
        footer.inner
    );
    assert!(!parsed[0].is_binary(2, 0));
    assert!(!parsed[0].is_binary(2, 1));
}

/// A bad TAN is discovered after the PIN; neither may be partially appended.
#[test]
fn invalid_tan_leaves_message_unchanged() {
    let footer = Hnsha2::with_tan(5, "REF123", "private-pin", "bad\ntan");
    let mut out = b"previous'".to_vec();
    assert!(matches!(
        footer.write_to(&mut MessageWriter::new(&mut out)),
        Err(WriteError::Payload(_))
    ));
    assert_eq!(out, b"previous'");
}

#[test]
fn validates_two_step_method_codes() {
    let mut sig = header();
    sig.inner.profile.version = 2;
    for code in ["899", "90", "0900", "9+0", "998", "999"] {
        sig.inner.function = code.into();
        rejects(&sig);
    }
    sig.inner.function = "900".into();
    assert!(wire(&sig).starts_with(b"HNSHK:2:4+PIN:2+900+"));
}

#[test]
fn rejects_invalid_signature_headers() {
    let cases: &[fn(&mut Hnshk4)] = &[
        |s| s.control_reference = " 0 ".into(),
        |s| s.control_reference = "x".repeat(15),
        |s| s.role = "+".into(),
        |s| s.profile.version = 2,
        |s| s.function = "998".into(),
        |s| s.identification.party = 3,
        |s| s.identification.cid = Some(Secret::new(vec![0])),
        |s| s.identification.system_id = Some(Secret::new("x".repeat(31))),
        |s| s.identification.system_id = Some(Secret::new(" ".into())),
        |s| s.timestamp.kind = 2,
        |s| s.timestamp.date = Some(date(-1, 1, 1)),
        |s| s.key_name.key_type = KeyType::Encryption,
        |s| s.key_name.bank.code = Some("1002003A".into()),
        |s| s.key_name.user_id = Secret::new("x".repeat(31)),
        |s| s.key_name.key_num = 1000,
        |s| s.key_name.key_version = 1000,
    ];
    for change in cases {
        let mut sig = header();
        change(&mut sig.inner);
        rejects(&sig);
    }
}

#[test]
fn accepts_exact_credential_and_reference_bounds() {
    let footer = Hnsha2::with_tan(5, "R".repeat(14), "\u{e4}".repeat(99), ":".repeat(99));
    let mut expected = b"HNSHA:5:2+RRRRRRRRRRRRRR++".to_vec();
    expected.extend_from_slice(&[0xe4; 99]);
    expected.push(b':');
    expected.extend_from_slice(&b"?:".repeat(99));
    expected.push(b'\'');
    assert_eq!(wire(&footer), expected);
}

#[test]
fn rejects_invalid_signature_footers() {
    for footer in [
        Hnsha2::pin_only(5, "0", "p"),
        Hnsha2::pin_only(5, "a".repeat(15), "p"),
        Hnsha2::pin_only(5, "abc", " "),
        Hnsha2::pin_only(5, "abc", "p".repeat(100)),
        Hnsha2::with_tan(5, "abc", "p", "t".repeat(100)),
        Hnsha2::with_tan(5, "abc", "p", ""),
    ] {
        rejects(&footer);
    }
}
