//! CAMT turnover fixtures independent of the catalog writer.

use finster::{
    catalog::{
        CatalogError,
        turnover::{Hican1, Hicaz1, Hicazs1, ReportAccount},
    },
    parse_message,
    segments::DecodeError,
    wire::ParsedSegment,
};

/// Parses one fixture while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("valid FinTS framing")
        .pop()
        .expect("segment")
}

/// Checks the parameter DEG against Messages C.2.3.1.1.1(c) and its dictionary.
#[test]
fn formats_repeat_inside_parameter_group() {
    let wire=b"HICAZS:8:1:3+999+3+4+90:N:J:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.02:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08'";
    let value = segment(wire)
        .decode_as::<Hicazs1>()
        .expect("valid parameters");
    let p = &value.0;
    assert_eq!(
        (
            p.common.max_orders(),
            p.common.min_signatures(),
            p.common.security_class as u8,
            p.retention_days
        ),
        (999, 3, 4, 90)
    );
    assert!(!p.permits_entry_limit && p.permits_all_accounts);
    assert_eq!(
        p.formats,
        [
            "urn:iso:std:iso:20022:tech:xsd:camt.052.001.02",
            "urn:iso:std:iso:20022:tech:xsd:camt.052.001.08"
        ]
    );
    assert_eq!(value.encode(8, Some(3)).expect("encode parameters"), wire);
    let mut invalid = p.clone();
    invalid.formats = vec!["x".to_owned(); 100];
    assert!(Hicazs1(invalid).encode(8, Some(3)).is_err());
}

/// Uses the account and descriptor from Messages E.7, with shortened documents.
#[test]
fn example_account_and_binary_statements() {
    let body=b"+DE06940594210000027227:TESTDETT421:::280:+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.02+@5@:+?'@:@1@\xff+@2@\x00+'";
    macro_rules! report {
        ($layout:ty, $header:literal) => {{
            let wire = [$header.as_bytes(), body].concat();
            let value = segment(&wire).decode_as::<$layout>().expect("valid report");
            assert_eq!(value.encode(5, Some(3)).expect("encode report"), wire);
            value.0
        }};
    }
    for r in [
        report!(Hicaz1, "HICAZ:5:1:3"),
        report!(Hican1, "HICAN:5:1:3"),
    ] {
        let ReportAccount::InternationalWithGermanCountry(a) = &r.account else {
            panic!("lost E.7 country suffix")
        };
        assert_eq!(a.iban.as_str(), "DE06940594210000027227");
        assert_eq!(a.bic.as_str(), "TESTDETT421");
        assert_eq!(
            r.descriptor,
            "urn:iso:std:iso:20022:tech:xsd:camt.052.001.02"
        );
        assert_eq!(r.booked, [b":+?'@".as_slice(), b"\xff"]);
        assert_eq!(r.pending.as_deref(), Some(b"\x00+".as_slice()));
    }
}

/// Checks the mandatory reference to HKVVB, HKCAZ, or HKCAN, respectively.
#[test]
fn requires_reference_on_parameters_and_reports() {
    macro_rules! check {
        ($layout:ty, $header:literal, $body:literal) => {{
            let value = segment(concat!($header, ":1", $body).as_bytes())
                .decode_as::<$layout>()
                .expect("valid segment");
            assert!(matches!(
                segment(concat!($header, $body).as_bytes()).decode_as::<$layout>(),
                Err(DecodeError::Payload(CatalogError))
            ));
            assert_eq!(value.encode(2, None), Err(CatalogError));
        }};
    }
    check!(Hicazs1, "HICAZS:2:1", "+1+0+0+1:N:J:x'");
    check!(Hicaz1, "HICAZ:2:1", "+iban:bic+urn+@1@x'");
    check!(Hican1, "HICAN:2:1", "+iban:bic+urn+@1@x'");
}

/// Distinguishes unsupported versions from malformed fields in known versions.
#[test]
fn rejects_layout_and_framing_mismatches() {
    for wire in ["HICAZS:1:2'", "HICAZ:1:2'", "HICANS:1:7'", "HISALS:1:1'"] {
        assert!(matches!(
            segment(wire.as_bytes()).decode_as::<Hicaz1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
    for body in [
        "+01+0+0+1:N:J:x",
        "+1+4+0+1:N:J:x",
        "+1+0+5+1:N:J:x",
        "+1+0+0+0:N:J:x",
        "+1+0+0+1:Y:J:x",
        "+1+0+0+1:N:J",
        "+1+0+0+1:N:J+x",
        "+1+0+0+1:N:J:x:",
        "+1+0+0+1:N:J:@1@x",
    ] {
        assert!(
            matches!(
                segment(format!("HICAZS:1:1:3{body}'").as_bytes()).decode_as::<Hicazs1>(),
                Err(DecodeError::Payload(CatalogError))
            ),
            "{body}"
        );
    }
    for body in [
        "+iban+urn+@1@x",
        "+iban:bic:::826:+urn+@1@x",
        "+::account::280:123+urn+@1@x",
        "+iban:bic+urn+@0@",
        "+iban:bic+urn+@1@x+@0@",
        "+iban:bic+urn+x",
        "+iban:bic+urn+@1@x:y",
        "+iban:bic+@3@urn+@1@x",
        "+iban:bic+urn+@1@x+y",
        "+iban:bic+urn+@1@x+@1@y+@1@z",
    ] {
        assert!(
            matches!(
                segment(format!("HICAZ:1:1:3{body}'").as_bytes()).decode_as::<Hicaz1>(),
                Err(DecodeError::Payload(CatalogError))
            ),
            "{body}"
        );
    }
}
