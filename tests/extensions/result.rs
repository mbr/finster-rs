//! Exercises the result choices and cross-field constraints of HIVPP responses.

use finster::{
    field::extensions::vop::result::{ResultCode, VerificationResult},
    segments::hi::Hivpp1,
    wire::writer::MessageWriter,
};

use super::fixture::parsed;

/// Decodes a bank response fixture.
fn decode(wire: &[u8]) -> Hivpp1 {
    parsed(wire)
        .decode_as::<Hivpp1>()
        .expect("valid HIVPP fixture")
}

/// Distinguishes close matches by name from matches by another identifier.
#[test]
fn close_match_details_and_expiry() {
    let result = decode(
        b"HIVPP:4:1:3+@3@+\x00'+20280229:230105++++DE123:acct:M\xfcller?+Co::RVMC+Confirm?: mismatch'",
    );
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

    let result = decode(b"HIVPP:4:1:3+@1@x+20250101++++DE123:::LEI:RVMC'");
    assert_eq!(result.expiry.expect("date only").time, None);
    let Some(VerificationResult::Single(single)) = result.result else {
        panic!("expected single transaction")
    };
    assert_eq!(single.other_identifier.as_deref(), Some("LEI"));
    assert_eq!(single.differing_name, None);
}

/// Accepts a report alongside both the authorization and continuation IDs.
#[test]
fn report_delivery() {
    let result = decode(b"HIVPP:4:1:3+@1@x++@1@p+pain.002+@5@'?:@\xff++note+9'");
    assert_eq!(
        result.result,
        Some(VerificationResult::Report {
            descriptor: "pain.002".into(),
            data: b"'?:@\xff".to_vec(),
        })
    );
    let oversized = format!("HIVPP:4:1++++{}+@1@x'", "x".repeat(257));
    assert!(parsed(oversized.as_bytes()).decode_as::<Hivpp1>().is_err());
}

/// Checks the dependencies between expiry, result forms, statuses and reasons.
#[test]
fn response_constraints() {
    decode(b"HIVPP:4:1:3+@1@x+++++DE123::::RVNA:timeout'");
    for body in [
        "++20280101",
        "+@1@x+20270229",
        "+@1@x+20281231:125960",
        "+@1@x+20281231:12345",
        "++++pain.002",
        "+++++@1@x",
        "++++pain.002+@1@x+DE::::PDNG",
        "++++++DE::::PNDG",
        "++++++DE::::RCVC",
        "+@1@x+++++DE::::PDNG",
        "+@1@x+++++DE::::RVMC",
        "+@1@x+++++DE::N:ID:RVMC",
        "+@1@x+++++DE::N::RCVC",
        "+@1@x+++++DE::::RVNM:reason",
        "++++++++10",
    ] {
        let wire = format!("HIVPP:4:1:3{body}'");
        assert!(
            parsed(wire.as_bytes()).decode_as::<Hivpp1>().is_err(),
            "accepted {wire}"
        );
    }
}

/// Pending results must not release an ID or carry oversized account details.
#[test]
fn invalid_outbound_single_result() {
    let mut pending = decode(b"HIVPP:4:1:3++++++DE123::::PDNG'");
    pending.vop_id = Some(vec![1]);
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    assert!(writer.write_payload(4, Some(3), &pending).is_err());

    pending.vop_id = None;
    let Some(VerificationResult::Single(single)) = &mut pending.result else {
        panic!("expected pending transaction");
    };
    single.iban_details = Some("x".repeat(141));
    assert!(writer.write_payload(4, Some(3), &pending).is_err());
}
