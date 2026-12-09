//! Independent payment-file fixtures from the ordered dictionary positions.

use finster::{
    field::business::{
        baz::{Format, Outstanding, Signed},
        encode,
    },
    parse_message,
    segments::{DecodeError, hi::Hibaz1},
};
use jiff::civil::time;

/// Parses the fixture without discarding binary framing.
fn decode(wire: &[u8]) -> Result<Hibaz1, DecodeError> {
    parse_message(wire).expect("wire syntax")[0].decode_as()
}

/// Locates nested signatures and validates changes to the decoded report.
#[test]
fn sparse_file_report() {
    let wire = b"HIBAZ:7:1:4+DE02120300000000202051:BYLADEM1001+A?+B+2:12,34:EUR:G:2:20240229:M\xfcller:20240201::file\r\n2:@5@AF 01:20240301:X?:Y++280:12345678:usr::1:20240202:101112+++056:::Name:3'";
    let mut invalid = decode(wire).expect("valid report");
    let [None, Some(present)] = &invalid.present else {
        panic!("expected only the second signature");
    };
    assert_eq!(present.action, Signed::Release);
    let [None, None, Some(missing)] = &invalid.missing else {
        panic!("expected only the third outstanding signature");
    };
    assert_eq!(missing.action, Some(Outstanding::Either));
    assert_eq!(invalid.file.hash.as_deref(), Some(b"AF 01".as_slice()));
    invalid.file.submitter = Some(String::new());
    assert!(encode(&invalid, 7, Some(4)).is_err());
    invalid.file.submitter = None;
    invalid.file.created.as_mut().expect("creation").time = Some(time(10, 11, 12, 1));
    assert!(encode(&invalid, 7, Some(4)).is_err());
    invalid.file.created = None;
    invalid.file.hash = Some(b"af".to_vec());
    assert!(encode(&invalid, 7, Some(4)).is_err());
    invalid.file.hash = None;
    invalid.file.format = Format::Dtazv;
    assert!(encode(&invalid, 7, Some(4)).is_err());
}

/// Keeps the two optional lists distinct even with neither existing signature.
#[test]
fn domestic_file_with_only_outstanding_signatures() {
    let wire = b"HIBAZ:2:1:1+::4711::280:12345678+X+1:0,:EUR:L+++056::u+056:::v:2+056::w'";
    let body = decode(wire).expect("domestic report");
    assert_eq!(body.present, [None, None]);
    assert!(body.missing.iter().all(Option::is_some));
    assert_eq!(body.missing[0].as_ref().expect("first").action, None);
    assert_eq!(
        body.missing[1].as_ref().expect("second").action,
        Some(Outstanding::Delete)
    );
}

/// Retains the omitted last element of each mandatory nested record.
#[test]
fn nested_records_keep_explicit_trailing_positions() {
    let wire = b"HIBAZ:2:1:1+::4711::056:+X+1:1,:EUR:G::::20240101:+056::u::2:20240102:'";
    let report = decode(wire).expect("complete nested records");
    assert_eq!(encode(&report, 2, Some(1)).expect("encode"), wire);
    for wire in [
        "HIBAZ:2:1:1+::4711::056+X+1:1,:EUR:G'",
        "HIBAZ:2:1:1+::4711::056:+X+1:1,:EUR:G+056::u::2:20240102'",
    ] {
        assert!(decode(wire.as_bytes()).is_err());
    }
}

/// Accepts redundant optional tails but omits them on canonical output.
#[test]
fn redundant_tails_with_both_account_identifiers() {
    let canonical = b"HIBAZ:2:1:1+IBAN:BIC:4711::056:+X+2:1,:EUR:G'";
    let extended = b"HIBAZ:2:1:1+IBAN:BIC:4711::056:+X+2:1,:EUR:G::++'";
    let report = decode(extended).expect("omitted optional tails");
    assert_eq!(encode(&report, 2, Some(1)).expect("encode"), canonical);
}

/// Malformed bodies must not be rescued by treating a group as another type.
#[test]
fn rejects_ambiguous_misplaced_and_malformed_fields() {
    for suffix in [
        "0:1,:EUR:G",
        "1:1,:EUR:G",
        "2:1,:EUR:C",
        "2:1,:EUR:G:01",
        "2:1,:EUR:G:10000000",
        "2:1,:EUR:G:::::::::\r\n",
        "2:1,:EUR:G+:",
        "2:1,:EUR:G+@0@",
        "2:1,:EUR:G::20230229",
        "2:1,:EUR:G:::::123456",
        "2:1,:EUR:G::::20240101",
        "2:1,:EUR:G:::::::AB",
        "2:1,:EUR:G:::::::@2@Ab",
        "2:1,:EUR:G:::::::@0@",
        "2:1,:EUR:G::::::::::X",
        "2:1,:EUR:G+056::u",
        "2:1,:EUR:G+056::u::3:20240101:",
        "2:1,:EUR:G+056::::1:20240101:",
        "2:1,:EUR:G+++056::u::1",
        "2:1,:EUR:G+++280::u",
        "2:1,:EUR:G+++056::@1@u",
        "2:1,:EUR:G+++056::u+056::v+056::w+056::x",
    ] {
        let wire = format!("HIBAZ:2:1:1+IBAN:BIC+X+{suffix}'");
        assert!(
            matches!(decode(wire.as_bytes()), Err(DecodeError::Payload(_))),
            "unexpected result for {suffix:?}"
        );
    }
    for wire in [
        "HIBAZ:2:1:1+IBAN:BIC+X:Y+2:1,:EUR:G'",
        "HIBAZ:2:1:1+::4711::826:12345+X+1:1,:EUR:G'",
        "HIBAZ:2:1:1+IBAN:BIC++2:1,:EUR:G'",
        "HIBAZ:2:1:1+IBAN+X+2:1,:EUR:G'",
    ] {
        assert!(decode(wire.as_bytes()).is_err());
    }
}
