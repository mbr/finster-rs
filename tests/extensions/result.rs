//! Exercises result payloads against original VOP fixtures.

use finster::{
    extensions::vop::result::{Hivpp1, ResultCode, VerificationResult},
    segments::SegmentPayload,
    wire::writer::MessageWriter,
};

use super::fixture::parsed;

/// Compares the canonical output to an independently constructed fixture.
fn round_trip(wire: &[u8]) -> Hivpp1 {
    let payload = parsed(wire)
        .decode_as::<Hivpp1>()
        .expect("valid HIVPP fixture");
    let mut bytes = Vec::new();
    payload
        .write(
            &mut MessageWriter::new(&mut bytes)
                .segment_with_reference(Hivpp1::TYPE, 4, Hivpp1::VERSION, 3)
                .expect("valid header"),
        )
        .expect("serializable fixture");
    assert_eq!(bytes, wire);
    payload
}

/// Covers the complete close-match response with binary and Latin-1 data.
#[test]
fn close_match_with_expiry_and_disclosure() {
    let result = round_trip(
        b"HIVPP:4:1:3+@3@+\x00'+20280229:230105++++DE123::M\xfcller?+Co::RVMC+Confirm?: mismatch'",
    );
    assert_eq!(result.vop_id.as_deref(), Some(b"+\x00'".as_slice()));
    let expiry = result.expiry.expect("expiration date and time");
    assert_eq!(expiry.date.to_string(), "2028-02-29");
    assert_eq!(
        expiry.time.expect("expiration time").to_string(),
        "23:01:05"
    );
    let Some(VerificationResult::Single(single)) = result.result else {
        panic!("expected single transaction")
    };
    assert_eq!(single.code, ResultCode::CloseMatch);
    assert_eq!(single.differing_name.as_deref(), Some("M\u{fc}ller+Co"));
    assert_eq!(result.disclosure.as_deref(), Some("Confirm: mismatch"));
}

/// Distinguishes interim reports, pending responses and date-only expiry.
#[test]
fn report_delivery_and_omissions() {
    let result = round_trip(b"HIVPP:4:1:3+++@1@p+pain.002+@4@'?:@+++0'");
    assert_eq!(result.wait_seconds, Some(0));
    assert_eq!(
        result.result,
        Some(VerificationResult::Report {
            descriptor: "pain.002".into(),
            data: b"'?:@".to_vec()
        })
    );
    round_trip(b"HIVPP:4:1:3++++++DE123::::PDNG'");
    let result = round_trip(b"HIVPP:4:1:3+@1@x+20250101++++DE123:::LEI:RVMC'");
    assert_eq!(result.expiry.expect("date only").time, None);
    round_trip(b"HIVPP:4:1:3+@1@x+++++DE123::::RVNA:timeout'");
}

/// Rejects inconsistent status details, wrong field framing and bad dates.
#[test]
fn invalid_bodies() {
    for wire in [
        "HIVPP:4:1:3+plain'",
        "HIVPP:4:1:3+@0@'",
        "HIVPP:4:1:3++20280101'",
        "HIVPP:4:1:3+@1@x+20270229'",
        "HIVPP:4:1:3+@1@x+20281231:125960'",
        "HIVPP:4:1:3+@1@x+20281231:12345'",
        "HIVPP:4:1:3+@1@x+20281231:@6@000000'",
        "HIVPP:4:1:3++++pain.002'",
        "HIVPP:4:1:3+++++@1@x'",
        "HIVPP:4:1:3++++pain.002+text'",
        "HIVPP:4:1:3++++pain.002+@1@x+DE::::PDNG'",
        "HIVPP:4:1:3++++++DE::::PNDG'",
        "HIVPP:4:1:3++++++DE::::RCVC'",
        "HIVPP:4:1:3+@1@x+++++DE::::PDNG'",
        "HIVPP:4:1:3+@1@x+++++DE::::RVMC'",
        "HIVPP:4:1:3+@1@x+++++DE::N:ID:RVMC'",
        "HIVPP:4:1:3+@1@x+++++DE::N::RCVC'",
        "HIVPP:4:1:3+@1@x+++++DE::::RVNM:reason'",
        "HIVPP:4:1:3++++++DE::::@4@PDNG'",
        "HIVPP:4:1:3++++++DE::::PDNG::extra'",
        "HIVPP:4:1:3++++++++01'",
        "HIVPP:4:1:3++++++++1+'",
    ] {
        assert!(
            parsed(wire.as_bytes()).decode_as::<Hivpp1>().is_err(),
            "accepted {wire}"
        );
    }
}
