//! Outbound security segments against the FinTS 3.0 PIN/TAN and HBCI schemas.

use finster::{
    segments::{
        Segment, SegmentPayload,
        hnsha::Hnsha,
        hnshk::{Hnshk, SecurityArea},
        shared::{
            DatetimeType, KeyType, SecurityFunction, SecurityParty, SecurityProfile, SecurityRole,
        },
    },
    wire::writer::MessageWriter,
};
use jiff::civil::date;

/// Inputs from the PIN/TAN appendix's single-signature dialog initialization.
fn header() -> Segment<Hnshk> {
    Hnshk::one_step(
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
fn wire<T: SegmentPayload>(segment: &Segment<T>) -> Vec<u8> {
    let mut bytes = vec![];
    segment
        .write_to(&mut MessageWriter::new(&mut bytes))
        .expect("valid security segment");
    bytes
}

/// Appendix wire vectors plus the B.9.1/B.9.4 two-step substitutions.
#[test]
fn pin_tan_vectors() {
    let mut sig = header();
    assert_eq!(wire(&sig), b"HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020701:111144+1:999:1+6:10:16+280:10020030:12345:S:0:0'");
    assert_eq!(
        wire(&Hnsha::pin_only(5, "654321", "83427")),
        b"HNSHA:5:2+654321++83427'"
    );
    assert_eq!(
        wire(&Hnsha::with_tan(5, "654321", "83427", "954378")),
        b"HNSHA:5:2+654321++83427:954378'"
    );
    sig.inner.security_profile = SecurityProfile::PinTanTwoStep;
    sig.inner.security_function = SecurityFunction::TanMethod("997".into());
    assert_eq!(wire(&sig), b"HNSHK:2:4+PIN:2+997+654321+1+1+1::2+3234+1:20020701:111144+1:999:1+6:10:16+280:10020030:12345:S:0:0'");
}

/// B.9.4 reserves 900 through 997 for concrete two-step methods.
#[test]
fn validates_two_step_method_codes() {
    let mut sig = header();
    sig.inner.security_profile = SecurityProfile::PinTanTwoStep;
    for code in ["899", "90", "0900", "9+0", "998", "999"] {
        sig.inner.security_function = SecurityFunction::TanMethod(code.into());
        assert!(rejected(&sig), "unexpected two-step method: {code}");
    }
    sig.inner.security_function = SecurityFunction::TanMethod("900".into());
    assert!(wire(&sig).starts_with(b"HNSHK:2:4+PIN:2+900+"));
}

/// HBCI supplier-role dictionary is distinct from the MS/MR party codes.
#[test]
fn supplier_role_codes() {
    let mut sig = header();
    for (role, expected) in [(SecurityRole::Con, "3"), (SecurityRole::Wit, "4")] {
        sig.inner.security_role = role;
        let bytes = wire(&sig);
        assert_eq!(
            bytes.split(|&b| b == b'+').nth(5),
            Some(expected.as_bytes())
        );
    }
}

/// Checks that invalid fields cannot append any partial segment.
fn rejected<T: SegmentPayload>(segment: &Segment<T>) -> bool {
    let mut bytes = b"prefix'".to_vec();
    segment
        .write_to(&mut MessageWriter::new(&mut bytes))
        .is_err()
        && bytes == b"prefix'"
}

/// A named schema violation applied to an otherwise valid header.
type InvalidHeader = (&'static str, fn(&mut Hnshk));

/// HBCI B.5.1 and PIN/TAN B.9.1-6 prohibit these header configurations.
#[test]
fn rejects_invalid_signature_headers() {
    let cases: &[InvalidHeader] = &[
        ("zero reference", |s| s.security_reference = " 0 ".into()),
        ("long reference", |s| s.security_reference = "x".repeat(15)),
        ("area", |s| s.security_area = SecurityArea::Shh),
        ("supplier", |s| {
            s.security_role = SecurityRole::Unknown(b'+')
        }),
        ("profile mismatch", |s| {
            s.security_profile = SecurityProfile::PinTanTwoStep
        }),
        ("dummy encryption", |s| {
            s.security_function = SecurityFunction::DummyEncryption
        }),
        ("two-step method", |s| {
            s.security_profile = SecurityProfile::PinTanTwoStep;
            s.security_function = SecurityFunction::TanMethod("998".into());
        }),
        ("message direction", |s| {
            s.security_id_details.role = SecurityParty::MessageReceiver
        }),
        ("card id", |s| s.security_id_details.cid = Some(vec![0])),
        ("system ID length", |s| {
            s.security_id_details.system_id = "x".repeat(31)
        }),
        ("system id", |s| {
            s.security_id_details.system_id = " ".into()
        }),
        ("timestamp type", |s| {
            s.security_datetime.datetime_type = DatetimeType::Unknown(b'2')
        }),
        ("negative year", |s| {
            s.security_datetime.datetime = date(-1, 1, 1).at(0, 0, 0, 0)
        }),
        ("key type", |s| s.key_name.key_type = KeyType::Encryption),
        ("country", |s| {
            s.key_name.country = "056".parse().expect("country")
        }),
        ("German BLZ", |s| s.key_name.bank_code = "1002003A".into()),
        ("user id", |s| s.key_name.user_id = "a".repeat(31)),
        ("key number", |s| s.key_name.key_num = 1000),
        ("key version", |s| s.key_name.key_version = 1000),
    ];
    for (name, change) in cases {
        let mut sig = header();
        change(&mut sig.inner);
        assert!(rejected(&sig), "not rejected atomically: {name}");
    }
}

/// `an` bounds count unescaped Latin-1 octets, not UTF-8 or quoted wire size.
#[test]
fn accepts_exact_credential_and_reference_bounds() {
    let footer = Hnsha::with_tan(5, "R".repeat(14), "\u{e4}".repeat(99), ":".repeat(99));
    let mut expected = b"HNSHA:5:2+RRRRRRRRRRRRRR++".to_vec();
    expected.extend_from_slice(&[0xe4; 99]);
    expected.push(b':');
    expected.extend_from_slice(&b"?:".repeat(99));
    expected.push(b'\'');
    assert_eq!(wire(&footer), expected);
}

/// PIN/TAN B.9.7 and the user-signature dictionary require PIN, forbid result.
#[test]
fn rejects_invalid_signature_footers() {
    let mut result = Hnsha::pin_only(5, "abc", "p");
    result.inner.validation_result = Some(vec![1]);
    for footer in [
        result,
        Hnsha::pin_only(5, "0", "p"),
        Hnsha::pin_only(5, "a".repeat(15), "p"),
        Hnsha::pin_only(5, "abc", " "),
        Hnsha::pin_only(5, "abc", "p".repeat(100)),
        Hnsha::with_tan(5, "abc", "p", "t".repeat(100)),
        Hnsha::with_tan(5, "abc", "p", ""),
    ] {
        assert!(rejected(&footer));
    }
}
