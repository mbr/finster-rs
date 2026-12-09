//! Independent wire examples for the two-step TAN layouts in PIN/TAN B.5.

use finster::{
    parse_message,
    security::{
        SecurityError,
        tan::{Hitan6, Hitan7, Hktan6, Hktan7, OrderDetails, Process},
    },
    segments::{DecodeError, Segment, SegmentPayload},
    serde::ser::to_body,
    wire::writer::MessageWriter,
};
use sec::Secret;
use serde::{Serialize, de::DeserializeOwned};

/// Checks whether the concrete TAN codec accepts the original fixture.
fn accepted<T: SegmentPayload + DeserializeOwned>(wire: &[u8]) -> bool {
    let segments = parse_message(wire).expect("lexically valid fixture");
    let s = &segments[0];
    let valid = s.decode_as::<T>().is_ok();
    assert_eq!(s.decode_serde_as::<T>().is_ok(), valid);
    valid
}

/// Reproduces original bytes with a specific payload and its parsed reference.
fn roundtrip<T: SegmentPayload<DecodeError = SecurityError> + DeserializeOwned + Serialize>(
    wire: &[u8],
) -> T {
    let segments = parse_message(wire).expect("valid wire");
    let s = &segments[0];
    let payload = s.decode_as::<T>().expect("valid body");
    let legacy_bytes = |value: &T| {
        let mut out = vec![];
        {
            let mut writer = MessageWriter::new(&mut out);
            let mut seg = match s.reference() {
                None => writer.segment(T::TYPE, s.seg_num(), T::VERSION),
                Some(r) => writer.segment_with_reference(T::TYPE, s.seg_num(), T::VERSION, r),
            }
            .expect("valid header");
            value.write(&mut seg).expect("valid body");
        }
        out
    };
    assert_eq!(legacy_bytes(&payload), wire);
    let derived = s.decode_serde_as::<T>().expect("valid serde body");
    let start = wire.iter().position(|&b| b == b'+').expect("body");
    let expected = &wire[start..wire.len() - 1];
    assert_eq!(to_body(&payload).expect("encode legacy value"), expected);
    assert_eq!(legacy_bytes(&derived), wire);
    derived
}

/// Checks all process codes, interior omissions and binary reader components.
#[test]
fn roundtrips_request_processes_and_optional_positions() {
    let hash = roundtrip::<Hktan6>(
        b"HKTAN:4:6+1+HKCCS+IBAN:BIC+@3@+\x00'++N++::123::280:10020030+7+P?:1::P3+Ger\xe4t'",
    );
    assert_eq!(hash.process, Process::Hash);
    assert_eq!(
        hash.details.parameters[2].as_ref().expect("third").reveal(),
        "P3"
    );
    assert_eq!(
        hash.details.order_hash.expect("order hash").reveal(),
        b"+\x00'"
    );
    let submit = roundtrip::<Hktan7>(b"HKTAN:4:7+2++++ref+J+N+++++7:@1@':@1@+:@1@?:@1@@'");
    assert_eq!(submit.process, Process::Submit);
    assert_eq!(
        submit.details.reader_response.expect("reader data").data[3].reveal(),
        b"@"
    );
    assert_eq!(
        roundtrip::<Hktan6>(b"HKTAN:4:6+3++++r?+'").process,
        Process::Additional
    );
    assert_eq!(
        roundtrip::<Hktan7>(b"HKTAN:4:7+4+HKIDN'").process,
        Process::Start
    );
    assert_eq!(
        roundtrip::<Hktan7>(b"HKTAN:4:7+S++++ref+N'").process,
        Process::Status
    );
}

/// Checks response layout, reference escaping, Latin-1 text and opaque HHD_UC.
#[test]
fn roundtrips_response_processes_and_bank_reference() {
    let challenge = roundtrip::<Hitan7>(b"HITAN:6:7:4+4++secret?+ref+Pr\xfcfen<br>?: Wert+@4@\x00'+:+20240229:235959+secret reader'");
    assert_eq!(challenge.process, Process::Start);
    assert!(!format!("{challenge:?}").contains("secret"));
    assert_eq!(
        challenge.details.challenge.expect("challenge").reveal(),
        "Pr\u{fc}fen<br>: Wert"
    );
    assert_eq!(
        challenge.details.hhd_uc.expect("HHD_UC").reveal(),
        b"\x00'+:"
    );
    assert_eq!(
        roundtrip::<Hitan6>(b"HITAN:6:6:4+1+@2@+:++challenge'").process,
        Process::Hash
    );
    assert_eq!(
        roundtrip::<Hitan6>(b"HITAN:6:6:4+2++OK'").process,
        Process::Submit
    );
    assert_eq!(
        roundtrip::<Hitan7>(b"HITAN:6:7:4+3++OK+more'").process,
        Process::Additional
    );
    assert_eq!(
        roundtrip::<Hitan7>(b"HITAN:6:7:4+S++pending'").process,
        Process::Status
    );
}

/// Checks identity independently of body validity for all four codecs.
#[test]
fn rejects_other_segment_types_and_versions() {
    for (wire, expected) in [
        (b"HKTAN:1:6+4'".as_slice(), 0),
        (b"HKTAN:1:7+4'", 1),
        (b"HITAN:2:6:1+2++r'", 2),
        (b"HITAN:2:7:1+2++r'", 3),
    ] {
        let segments = parse_message(wire).expect("valid wire");
        let s = &segments[0];
        let serde_match = [
            s.decode_serde_as::<Hktan6>().is_ok(),
            s.decode_serde_as::<Hktan7>().is_ok(),
            s.decode_serde_as::<Hitan6>().is_ok(),
            s.decode_serde_as::<Hitan7>().is_ok(),
        ];
        for (i, result) in [
            s.decode_as::<Hktan6>().map(|_| ()),
            s.decode_as::<Hktan7>().map(|_| ()),
            s.decode_as::<Hitan6>().map(|_| ()),
            s.decode_as::<Hitan7>().map(|_| ()),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(serde_match[i], i == expected);
            if i == expected {
                result.expect("matching layout");
            } else {
                assert!(matches!(result, Err(DecodeError::WrongLayout { .. })));
            }
        }
    }
}

/// Rejects invalid headers, conditions, cardinalities, framing and field values.
#[test]
fn rejects_malformed_payloads() {
    assert!(!accepted::<Hktan6>(b"HKTAN:1:5+4'"));
    assert!(!accepted::<Hitan7>(b"HITAN:1:8+4++r+c'"));
    assert!(!accepted::<Hitan7>(b"HITANS:1:7+4'"));
    assert!(!accepted::<Hktan6>(b"HKTAN:1:6+S++++r+N'"));
    assert!(!accepted::<Hitan6>(b"HITAN:1:6:4+S++r'"));
    assert!(!accepted::<Hitan6>(b"HITAN:1:6+2++r'"));
    for wire in [
        b"HKTAN:1:7+9'".as_slice(),
        b"HKTAN:1:7:1+4'",
        b"HKTAN:1:7+1+++++N'",
        b"HKTAN:1:7+4+hkidn'",
        b"HKTAN:1:7+2'",
        b"HKTAN:1:7+2++++r'",
        b"HKTAN:1:7+S++++r+X'",
        b"HKTAN:1:7+4+++++N'",
        b"HKTAN:1:7+4++++++J'",
        b"HKTAN:1:7+1+HKCCS+IBAN+++N'",
        b"HKTAN:1:7+1+HKCCS+++r+N++++p'",
        b"HKTAN:1:7+1+HKCCS++++N+++2+a:'",
        b"HKTAN:1:7+1+HKCCS++++N+++2+a:b:c:d:e:f:g:h:i:j'",
        b"HKTAN:1:7+1+HKCCS++++N+++2+@0@'",
        b"HKTAN:1:7+2++++ ref+N'",
        b"HKTAN:1:7+4++++++++++++extra'",
        b"HKTAN:1:7+1+HKCCS++++N+++01'",
        b"HKTAN:1:7+1+HKCCS++hash++N'",
        b"HKTAN:1:7+1+@5@HKCCS++++N'",
        b"HKTAN:1:7+1+HKCCS++@0@++N'",
        b"HKTAN:1:7+2++++r+N++++++1:@1@A:@1@B:@1@C:D'",
    ] {
        assert!(!accepted::<Hktan7>(wire), "accepted fixture: {wire:?}");
    }
    for wire in [
        b"HITAN:1:7:+2++r'".as_slice(),
        b"HITAN:1:7:4+4++r'",
        b"HITAN:1:7:4+2+@2@xx+r'",
        b"HITAN:1:7:4+4+bad:shape+r+c'",
        b"HITAN:1:7:4+4++r:extra+c'",
        b"HITAN:1:7:4+4++r+@4@text'",
        b"HITAN:1:7:4+4++r+c+text'",
        b"HITAN:1:7:4+4++r+c++20230229:235959'",
        b"HITAN:1:7:4+4++r+c++20240229:246001'",
        b"HITAN:1:7:4+4++r+c+++medium+extra'",
    ] {
        assert!(!accepted::<Hitan7>(wire), "accepted fixture: {wire:?}");
    }
}

/// Checks the inclusive challenge and hash length limits on original wire bytes.
#[test]
fn enforces_challenge_and_order_hash_limits() {
    for len in [2048, 2049] {
        let mut wire = b"HITAN:6:7:4+4++r+".to_vec();
        wire.resize(wire.len() + len, 0xfc);
        wire.push(b'\'');
        assert_eq!(accepted::<Hitan7>(&wire), len == 2048);
    }
    for len in [256, 257] {
        let mut wire = format!("HKTAN:6:6+1+HKIDN++@{len}@").into_bytes();
        wire.resize(wire.len() + len, b'+');
        wire.extend_from_slice(b"++N'");
        assert_eq!(accepted::<Hktan6>(&wire), len == 256);
    }
}

/// Checks rollback for late validation failures without logging rejected values.
#[test]
fn writer_failure_preserves_prefix_and_redacts_values() {
    let r = Hktan7 {
        process: Process::Submit,
        details: OrderDetails {
            order_reference: Some(Secret::new("private-reference".into())),
            further_tan: Some(false),
            medium: Some(Secret::new("private".repeat(5))),
            ..OrderDetails::default()
        },
    };
    let mut out = b"prefix".to_vec();
    let error = to_body(&r).expect_err("oversize serde medium");
    assert!(!format!("{error:?} {error}").contains("private"));
    let segment = Segment::new(3, r);
    let e = segment
        .write_to(&mut MessageWriter::new(&mut out))
        .expect_err("oversize medium");
    assert_eq!(out, b"prefix");
    assert!(!format!("{segment:?} {e:?} {e}").contains("private"));
}
