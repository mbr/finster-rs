//! Differential fixtures for the `HIVPP` response and its result choices.

#[path = "extensions/fixture.rs"]
mod fixture;

use finster::{
    extensions::{
        Expiry,
        vop::result::{Hivpp1, ResultCode, SingleResult, VerificationResult},
    },
    segments::SegmentPayload,
    serde::{de::from_body, ser::to_body},
    wire::writer::{MessageWriter, WriteError},
};
use fixture::parsed;

/// Encodes the legacy response with a referenced header.
fn legacy(value: &Hivpp1) -> Result<Vec<u8>, WriteError> {
    let mut bytes = vec![];
    value.write(&mut MessageWriter::new(&mut bytes).segment_with_reference("HIVPP", 4, 1, 3)?)?;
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
        let segment = parsed(&wire);
        let old = segment.decode_as::<Hivpp1>().expect("legacy response");
        let value = segment
            .decode_serde_as::<Hivpp1>()
            .expect("derived response");
        assert_eq!(old, value);
        assert_eq!(legacy(&value).expect("legacy encoding"), wire);
        let mut encoded = Vec::new();
        MessageWriter::new(&mut encoded)
            .write_payload(4, Some(3), &old)
            .expect("derived encoding");
        assert_eq!(encoded, wire);
    }
}

/// The result choice is a three-group fragment, including its leading omissions.
#[test]
fn result_fragments_preserve_positions() {
    for (response, fragment) in [
        (
            b"HIVPP:4:1:3++++pain.002+@2@\x00'\x27".as_slice(),
            b"+pain.002+@2@\x00'".as_slice(),
        ),
        (b"HIVPP:4:1:3++++++DE::::PDNG'", b"+++DE::::PDNG"),
    ] {
        let expected = parsed(response)
            .decode_as::<Hivpp1>()
            .expect("response")
            .result
            .expect("result");
        assert_eq!(to_body(&expected).expect("result fragment"), fragment);
        let wire = [b"HKTEST:1:1".as_slice(), fragment, b"'"].concat();
        assert_eq!(
            from_body::<VerificationResult>(&parsed(&wire)),
            Ok(expected)
        );
    }
}

/// Both decoders accept explicit trailing omissions and both encoders shorten them.
#[test]
fn explicit_omissions_are_shortened() {
    let body = b"++++++DE123::::PDNG";
    let segment = parsed(b"HIVPP:4:1++++++DE123::::PDNG:++'");
    let old = segment
        .decode_as::<Hivpp1>()
        .expect("unreferenced response");
    let new = segment
        .decode_serde_as::<Hivpp1>()
        .expect("unshortened response");
    assert_eq!(new, old);
    assert_eq!(to_body(&new).expect("canonical encoding"), body);
    assert_eq!(
        legacy(&old).expect("legacy encoding"),
        [b"HIVPP:4:1:3".as_slice(), body, b"'"].concat()
    );
}

/// Checks binary framing, alternatives, conditional fields, arity and bounds.
#[test]
fn malformed_response_parity() {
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
        assert!(segment.decode_serde_as::<Hivpp1>().is_err(), "{body}");
    }
    for wire in [b"HIVPP:4:2'", b"HIVPA:4:1'"] {
        let segment = parsed(wire);
        assert!(segment.decode_as::<Hivpp1>().is_err());
        assert!(segment.decode_serde_as::<Hivpp1>().is_err());
    }
}

/// Invalid domain values must fail before producing a usable encoding.
#[test]
fn invalid_response_encoding_parity() {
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
        assert!(legacy(&value).is_err());
        assert!(to_body(&value).is_err());
    }
}
