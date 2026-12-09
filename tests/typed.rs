//! Exercises typed dispatch across independent families and unknown layouts.

use finster::{
    administration,
    schema::layouts::HkdvkV2,
    typed::{Body, Error, parse_message},
};

#[test]
fn decodes_mixed_families_and_keeps_unrecognized_layouts_in_place() {
    let segments = parse_message(
        concat!(
            "HIRMS:1:2:5+0010::private-text'",
            "HIRMS:2:99:5++@4@a'+b'",
            "HKSAL:3:6+1234567::280:10020030+N'",
            "HKPAE:4:1+123456'",
            "HIVPAS:5:1:3+999+3+4'",
            "HIADRS:6:1:2+1+0+0'",
            "XLOCAL:7:1+private-text'",
            "HKDVK:8:2+CHF+EUR'",
        )
        .as_bytes(),
    )
    .expect("valid mixed message");
    let [
        admin,
        newer,
        business,
        security,
        extension,
        catalog,
        private,
        schema,
    ] = segments.as_slice()
    else {
        panic!("expected one result per input segment");
    };
    let Body::Administration(administration::Body::Feedback(feedback)) = &admin.body else {
        panic!("expected a typed feedback body");
    };
    assert_eq!(feedback.entries[0].message.text(), Some("private-text"));
    assert_eq!(admin.header.reference, Some(5));
    assert_eq!(newer.header.number, 2);
    let Body::Unknown(raw) = &newer.body else {
        panic!("unsupported version was not retained");
    };
    assert_eq!((raw.seg_type(), raw.version()), ("HIRMS", 99));
    assert!(raw.deg(0).expect("omitted group position").0.is_empty());
    assert_eq!(raw.de(1, 0), Some(b"a'+b".as_slice()));
    assert!(raw.is_binary(1, 0));
    assert!(matches!(business.body, Body::Business(_)));
    assert!(matches!(security.body, Body::Security(_)));
    assert!(matches!(extension.body, Body::Extension(_)));
    assert!(matches!(catalog.body, Body::Catalog(_)));
    assert!(matches!(private.body, Body::Unknown(_)));
    let Body::Schema(layout) = &schema.body else {
        panic!("expected a table-defined body");
    };
    assert_eq!(
        layout
            .get::<HkdvkV2>()
            .expect("exchange rates")
            .abrechnungswaehrung
            .as_str(),
        "EUR"
    );
    let debug = format!("{segments:#?}");
    assert!(!debug.contains("123456"));
    assert!(!debug.contains("private-text"));
    assert_eq!(format!("{:?}", private.body), "Unknown(..)");
}

#[test]
fn distinguishes_wire_errors_from_rejected_supported_payloads() {
    let malformed = b"XLOCAL:1:1'HIRMS:2:2:1+0010::@6@secret'";
    let error = parse_message(malformed).expect_err("feedback text cannot be binary");
    assert!(!format!("{error:?}").contains("secret"));
    let Error::Payload { header, .. } = error else {
        panic!("valid wire encoding should reach the family decoder");
    };
    assert_eq!(
        (header.id.as_str(), header.number, header.version),
        ("HIRMS", 2, 2)
    );
    assert!(matches!(
        parse_message(b"HIRMS:2:99+unterminated"),
        Err(Error::Wire(_))
    ));
}
