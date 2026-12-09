//! CAMT turnover fixtures independent of the catalog writer.

use finster::{
    field::catalog::{CatalogError, turnover::ReportAccount},
    parse_message,
    segments::{
        DecodeError,
        hi::{Hican1, Hicaz1, Hicazs1},
    },
    wire::ParsedSegment,
};

/// Parses one fixture while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("valid FinTS framing")
        .pop()
        .expect("segment")
}

/// Checks that formats repeat inside the parameter group (Messages C.2.3.1).
#[test]
fn formats_repeat_inside_parameter_group() {
    let mut value = segment(b"HICAZS:8:1:3+999+3+4+90:N:J:urn?:first:urn?:second'")
        .decode_as::<Hicazs1>()
        .expect("valid parameters");
    assert_eq!(value.0.formats, ["urn:first", "urn:second"]);
    value.0.formats.resize(100, "x".into());
    assert!(value.encode(8, Some(3)).is_err());
}

/// Preserves the E.7 account suffix and distinguishes booked from pending data.
#[test]
fn example_account_and_binary_statements() {
    let wire = b"HICAZ:5:1:3+DE06940594210000027227:TESTDETT421:::280:+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.02+@5@:+?'@:@1@\xff+@2@\x00+'";
    let value = segment(wire).decode_as::<Hicaz1>().expect("E.7 report");
    assert!(matches!(
        value.0.account,
        ReportAccount::InternationalWithGermanCountry(_)
    ));
    assert_eq!(value.0.booked, [b":+?'@".as_slice(), b"\xff"]);
    assert_eq!(value.0.pending.as_deref(), Some(b"\x00+".as_slice()));
    assert_eq!(
        value.encode(5, Some(3)).expect("preserve E.7 spelling"),
        wire
    );
}

/// Requires a booked document and allows pending data to be absent, not empty.
#[test]
fn report_document_constraints() {
    let mut value = segment(b"HICAN:5:1:3+iban:bic+urn+@1@x'")
        .decode_as::<Hican1>()
        .expect("standard report without pending data");
    assert!(matches!(value.0.account, ReportAccount::Standard(_)));
    assert!(value.0.pending.is_none());
    assert!(matches!(
        segment(b"HICAN:5:1+iban:bic+urn+@1@x'").decode_as::<Hican1>(),
        Err(DecodeError::Payload(_))
    ));
    assert_eq!(value.encode(5, None), Err(CatalogError));
    value.0.pending = Some(Vec::new());
    assert!(value.encode(5, Some(3)).is_err());
    value.0.pending = None;
    value.0.booked.clear();
    assert!(value.encode(5, Some(3)).is_err());
}

/// Rejects invalid CAMT parameters, document framing, and extra outer groups.
#[test]
fn rejects_malformed_payloads() {
    for group in [
        "0:N:J:x",
        "1:Y:J:x",
        "1:N:J",
        "1:N:J+x",
        "1:N:J:x:",
        "1:N:J:@1@x",
    ] {
        let wire = format!("HICAZS:1:1:3+1+0+0+{group}'");
        assert!(
            matches!(
                segment(wire.as_bytes()).decode_as::<Hicazs1>(),
                Err(DecodeError::Payload(_))
            ),
            "{group}"
        );
    }
    for body in [
        "iban:bic:::826:+urn+@1@x",
        "iban:bic+@3@urn+@1@x",
        "iban:bic+urn+@0@",
        "iban:bic+urn+@1@x:y",
        "iban:bic+urn+@1@x+@0@",
        "iban:bic+urn+@1@x+@1@y+@1@z",
    ] {
        let wire = format!("HICAZ:1:1:3+{body}'");
        assert!(
            matches!(
                segment(wire.as_bytes()).decode_as::<Hicaz1>(),
                Err(DecodeError::Payload(_))
            ),
            "{body}"
        );
    }
}
