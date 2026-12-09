//! Independent payment-file fixtures from the ordered dictionary positions.

use finster::{
    business::{
        Error,
        baz::{Direction, FileInfo, Format, Hibaz1, Missing, Outstanding, Present, Signed, Signer},
        encode,
        sal::{Account, International, Timestamp},
    },
    field::{Amount, BankId},
    parse_message,
    segments::DecodeError,
    serde::ser::to_body,
};
use jiff::civil::{date, time};

/// Parses the fixture without discarding binary framing.
fn decode(wire: &[u8]) -> Result<Hibaz1, DecodeError<Error>> {
    let segment = &parse_message(wire).expect("wire syntax")[0];
    let legacy = segment.decode_as::<Hibaz1>();
    let migrated = segment.decode_serde_as::<Hibaz1>();
    assert_eq!(
        legacy.as_ref().ok(),
        migrated.as_ref().ok(),
        "decode parity"
    );
    if let Ok(value) = &legacy {
        let encoded = encode(value, segment.seg_num(), segment.reference()).expect("legacy encode");
        let start = encoded.iter().position(|&b| b == b'+').expect("body");
        assert_eq!(
            to_body(value).expect("Serde encode"),
            &encoded[start..encoded.len() - 1]
        );
    }
    legacy
}

/// Exercises all file-information fields and a hole before missing signatures.
#[test]
fn full_file_report_matches_independent_body() {
    let wire = b"HIBAZ:7:1:4+DE02120300000000202051:BYLADEM1001+A?+B+2:12,34:EUR:G:2:20240229:M\xfcller:20240201::file\r\n2:@5@AF 01:20240301:X?:Y++280:12345678:usr::1:20240202:101112+++056:::Name:3'";
    let expected = Hibaz1 {
        account: Account::International(International {
            iban: "DE02120300000000202051".parse().expect("IBAN"),
            bic: "BYLADEM1001".parse().expect("BIC"),
        }),
        order_id: "A+B".into(),
        file: FileInfo {
            format: Format::Sepa,
            total: Amount {
                value: "12,34".parse().expect("decimal"),
                currency: "EUR".parse().expect("currency"),
            },
            direction: Direction::Credit,
            payment_count: Some(2),
            execution: Some(date(2024, 2, 29)),
            submitter: Some("M\u{fc}ller".into()),
            created: Some(Timestamp {
                date: date(2024, 2, 1),
                time: None,
            }),
            file_id: Some("file\r\n2".into()),
            hash: Some(b"AF 01".to_vec()),
            new_execution: Some(date(2024, 3, 1)),
            additional: Some("X:Y".into()),
        },
        present: [
            None,
            Some(Present {
                signer: Signer {
                    bank: BankId {
                        country: "280".parse().expect("country"),
                        code: Some("12345678".into()),
                    },
                    user: Some("usr".into()),
                    name: None,
                },
                action: Signed::Release,
                signed_at: Timestamp {
                    date: date(2024, 2, 2),
                    time: Some(time(10, 11, 12, 0)),
                },
            }),
        ],
        missing: [
            None,
            None,
            Some(Missing {
                signer: Signer {
                    bank: BankId {
                        country: "056".parse().expect("country"),
                        code: None,
                    },
                    user: None,
                    name: Some("Name".into()),
                },
                action: Some(Outstanding::Either),
            }),
        ],
    };
    assert_eq!(decode(wire).expect("valid report"), expected);
    assert_eq!(encode(&expected, 7, Some(4)).expect("encode"), wire);
    let mut invalid = expected;
    invalid.file.submitter = Some(String::new());
    assert!(to_body(&invalid).is_err());
    assert!(encode(&invalid, 7, Some(4)).is_err());
    invalid.file.submitter = None;
    invalid.file.created.as_mut().expect("creation").time = Some(time(10, 11, 12, 1));
    assert!(to_body(&invalid).is_err());
    assert!(encode(&invalid, 7, Some(4)).is_err());
    invalid.file.created = None;
    invalid.file.hash = Some(b"af".to_vec());
    assert!(to_body(&invalid).is_err());
    assert!(encode(&invalid, 7, Some(4)).is_err());
    invalid.file.hash = None;
    invalid.file.format = Format::Dtazv;
    assert!(to_body(&invalid).is_err());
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
    assert_eq!(body.file.format, Format::Dtazv);
    assert_eq!(encode(&body, 2, Some(1)).expect("encode"), wire);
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
    assert_eq!(decode(canonical).expect("minimal equivalent"), report);
    assert_eq!(encode(&report, 2, Some(1)).expect("encode"), canonical);
}

/// Malformed bodies must not be rescued by treating a group as another type.
#[test]
fn rejects_ambiguous_misplaced_and_malformed_fields() {
    for suffix in [
        "0:1,:EUR:G",
        "1:1,:EUR:G",
        "2:1:EUR:G",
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
        "2:1,:EUR:G:::::::::\n",
        "2:1,:EUR:G::::::::::X",
        "2:1,:@3@EUR:G",
        "2:1,:EUR:G+056::u",
        "2:1,:EUR:G++056::u",
        "2:1,:EUR:G+056::u::3:20240101:",
        "2:1,:EUR:G+056::::1:20240101:",
        "2:1,:EUR:G+++056::u::1",
        "2:1,:EUR:G+++280::u",
        "2:1,:EUR:G+++056::@1@u",
        "2:1,:EUR:G+++056::u+056::v+056::w+056::x",
    ] {
        let wire = format!("HIBAZ:2:1:1+IBAN:BIC+X+{suffix}'");
        assert!(decode(wire.as_bytes()).is_err(), "accepted {suffix:?}");
    }
    for wire in [
        "HIBAZ:2:1+IBAN:BIC+X+2:1,:EUR:G'",
        "HIBAZ:2:1:1+IBAN:BIC+X:Y+2:1,:EUR:G'",
        "HIBAZ:2:1:1+@4@IBAN:BIC+X+2:1,:EUR:G'",
        "HIBAZ:2:1:1+IBAN:BIC+@1@X+2:1,:EUR:G'",
        "HIBAZ:2:1:1+::4711::826:12345+X+1:1,:EUR:G'",
        "HIBAZ:2:1:1+IBAN:BIC++2:1,:EUR:G'",
        "HIBAZ:2:1:1+IBAN+X+2:1,:EUR:G'",
    ] {
        assert!(decode(wire.as_bytes()).is_err());
    }
    for wire in [
        b"HIBAZ:2:2:1'".as_slice(),
        b"HKBAZ:2:1'",
        b"HIBAZ:2:2:1+IBAN:BIC+X+2:1,:EUR:G'",
        b"HKBAZ:2:1:1+IBAN:BIC+X+2:1,:EUR:G'",
    ] {
        assert!(matches!(decode(wire), Err(DecodeError::WrongLayout { .. })));
    }
}
