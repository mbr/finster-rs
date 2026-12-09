//! Wire fixtures for the `HIVPP` response and its result choices.

#[path = "extensions/fixture.rs"]
mod fixture;

use finster::{
    extensions::{
        Expiry,
        vop::result::{Hivpp1, ResultCode, SingleResult, VerificationResult},
    },
    serde::{de::from_body, ser::to_body},
    wire::writer::{MessageWriter, WriteError},
};
use fixture::parsed;

/// Encodes the response with the fixture's segment number.
fn encode(value: &Hivpp1, reference: Option<u16>) -> Result<Vec<u8>, WriteError> {
    let mut bytes = vec![];
    MessageWriter::new(&mut bytes).write_payload(4, reference, value)?;
    Ok(bytes)
}

/// Exercises all alternatives and omissions against canonical and original bytes.
#[test]
fn exact_response_bodies() {
    for body in [
        b"".as_slice(),
        b"+++@2@id+++++3",
        b"+++++++Confirm?+payment",
        b"+++@1@p+pain.002+@5@'?:@\xff+++0",
        b"++++++DE123::::PDNG",
        b"+@1@x+20250101++++DE123:::LEI:RVMC",
        b"+@3@+\0'+20280229:230105++++DE123:acct:M\xfcller?+Co::RVMC+Confirm?: mismatch",
        b"+@1@x+++++DE123::::RVNA:timeout",
        b"+@1@x+++++DE123::::RCVC",
        b"+@1@x+++++DE123::::RVNM",
        b"+@1@x++@1@y+report+@1@\0++note+9",
    ] {
        let wire = [b"HIVPP:4:1:3".as_slice(), body, b"'"].concat();
        let value = parsed(&wire).decode_as::<Hivpp1>().expect("valid response");
        assert_eq!(encode(&value, Some(3)).expect("response encoding"), wire);
    }
}

/// The result choice is a three-group fragment, including its leading omissions.
#[test]
fn result_fragments_preserve_positions() {
    for (expected, fragment) in [
        (
            VerificationResult::Report {
                descriptor: "pain.002".into(),
                data: b"\x00'".to_vec(),
            },
            b"+pain.002+@2@\x00'".as_slice(),
        ),
        (
            VerificationResult::Single(SingleResult {
                iban: "DE".parse().expect("IBAN"),
                iban_details: None,
                differing_name: None,
                other_identifier: None,
                code: ResultCode::Pending,
                reason: None,
            }),
            b"+++DE::::PDNG".as_slice(),
        ),
    ] {
        assert_eq!(to_body(&expected).expect("result fragment"), fragment);
        let wire = [b"HKTEST:1:1".as_slice(), fragment, b"'"].concat();
        assert_eq!(
            from_body::<VerificationResult>(&parsed(&wire)),
            Ok(expected)
        );
    }
}

/// Accepts explicit trailing omissions and shortens them on output.
#[test]
fn explicit_omissions_are_shortened() {
    let value = parsed(b"HIVPP:4:1++++++DE123::::PDNG:++'")
        .decode_as::<Hivpp1>()
        .expect("unreferenced response");
    assert_eq!(
        encode(&value, None).expect("canonical encoding"),
        b"HIVPP:4:1++++++DE123::::PDNG'"
    );
}

/// Checks binary framing, alternatives, conditional fields, arity and bounds.
#[test]
fn rejects_malformed_responses() {
    for body in [
        "+plain",
        "+@0@",
        "+@1@x:y",
        "+@1@x+20270229",
        "+@1@x+20280101:235960",
        "++20280101",
        "+++text",
        "++++report",
        "+++++@1@x",
        "++++r+plain",
        "++++ padded+@1@x",
        "++++@1@r+@1@x",
        "++++r+@1@x+DE::::PDNG",
        "++++++DE::::RCVC",
        "+@1@x+++++DE::::PDNG",
        "++++++DE::::@4@PDNG",
        "++++++DE::::PNDG",
        "++++++DE::::PDNG::extra",
        "++++++DE:::RCVC",
        "+@1@x+++++DE::::RVMC",
        "+@1@x+++++DE::N:ID:RVMC",
        "+@1@x+++++DE::N::RCVC",
        "+@1@x+++++DE::::RVNM:reason",
        "+@1@x+++++DE:@1@d:::RCVC",
        "+++++++@1@x",
        "++++++++01",
        "++++++++10",
        "++++++++9+",
    ] {
        let wire = format!("HIVPP:4:1:3{body}'");
        let segment = parsed(wire.as_bytes());
        assert!(segment.decode_as::<Hivpp1>().is_err(), "{body}");
    }
    for wire in [b"HIVPP:4:2'", b"HIVPA:4:1'"] {
        let segment = parsed(wire);
        assert!(segment.decode_as::<Hivpp1>().is_err());
    }
}

/// Invalid domain values must fail before producing a usable encoding.
#[test]
fn rejects_invalid_response_values() {
    let single = SingleResult {
        iban: "DE".parse().expect("IBAN"),
        iban_details: Some("x".repeat(141)),
        differing_name: None,
        other_identifier: None,
        code: ResultCode::Pending,
        reason: None,
    };
    for value in [
        Hivpp1 {
            vop_id: Some(vec![]),
            ..Default::default()
        },
        Hivpp1 {
            expiry: Some(Expiry {
                date: "2028-01-01".parse().expect("date"),
                time: None,
            }),
            ..Default::default()
        },
        Hivpp1 {
            wait_seconds: Some(10),
            ..Default::default()
        },
        Hivpp1 {
            disclosure: Some("x".repeat(65536)),
            ..Default::default()
        },
        Hivpp1 {
            result: Some(VerificationResult::Report {
                descriptor: "x".repeat(257),
                data: vec![0],
            }),
            ..Default::default()
        },
        Hivpp1 {
            result: Some(VerificationResult::Single(single)),
            ..Default::default()
        },
    ] {
        assert!(encode(&value, Some(3)).is_err());
    }
}
