//! Field and group rules for Formals administrative segments.

use finster::{
    field::administration::misc::Access,
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hikim2, Hikom4, Hikoms4},
        hk::{Hkend1, Hkidn2, Hkkom4, Hksyn3, Hkvvb3},
    },
    wire::writer::MessageWriter,
};

/// Decodes the first segment without involving the typed writer.
fn decode<T: SegmentPayload>(bytes: &[u8]) -> Result<T, DecodeError> {
    parse_message(bytes).expect("valid common syntax")[0].decode_as::<T>()
}

/// Each malformed literal must fail in the typed codec, not the lexer.
fn rejects<T: SegmentPayload>(fixtures: &[&[u8]]) {
    for literal in fixtures {
        assert!(
            decode::<T>(literal).is_err(),
            "accepted {}",
            String::from_utf8_lossy(literal)
        );
    }
}

/// Rejects invalid identification and preparation fields.
#[test]
fn invalid_initialization() {
    rejects::<Hkidn2>(&[
        b"HKIDN:3:2+280:123X1234+c+0+1'",
        b"HKIDN:3:2+280:12341234+c+0+2'",
    ]);
    assert!(decode::<Hksyn3>(b"HKSYN:5:3+3'").is_err());
    rejects::<Hkvvb3>(&[
        b"HKVVB:4:3+1+0+4+p+v'",
        b"HKVVB:4:3+1+0+0+p+123456'",
        b"HKVVB:4:2+1+0+0+p+v'",
    ]);
}

/// Identification errors do not include the rejected customer's wire text.
#[test]
fn identification_errors_redact_customer() {
    let error = decode::<Hkidn2>(b"HKIDN:3:2+280:12341234+private-customer +0+1'")
        .expect_err("padded customer");
    assert!(!format!("{error} {error:?}").contains("private-customer"));
}

/// Announcements preserve multiline text without relaxing subject validation.
#[test]
fn announcement_text_profile() {
    let body = decode::<Hikim2>(b"HIKIM:10:2+subject+  Neu\r\n  '").expect("multiline text");
    assert_eq!(body.text, "  Neu\r\n  ");
    rejects::<Hikim2>(&[
        b"HIKIM:1:2:1+subject+text'",
        b"HIKIM:1:2+bad\nsubject+text'",
        b"HIKIM:1:2+s+\x80'",
        b"HIKIM:1:2+s+@3@abc'",
    ]);
}

/// Dialog end carries a bounded identifier and no reference.
#[test]
fn invalid_dialog_end() {
    rejects::<Hkend1>(&[
        b"HKEND:1:1:2+4711'",
        b"HKEND:1:1+1234567890123456789012345678901'",
    ]);
}

/// Rejects invalid ranges, service-specific slots, counts and filter combinations.
#[test]
fn invalid_communication() {
    rejects::<Hkkom4>(&[
        b"HKKOM:2:4+280:10020030+250:X'",
        b"HKKOM:2:4+280:10020030+280:00000000'",
        b"HKKOM:2:4+++0'",
    ]);
    rejects::<Hikom4>(&[
        b"HIKOM:3:4:2+280:10020030+0+3:a'",
        b"HIKOM:3:4:2+280:10020030+1'",
        b"HIKOM:3:4:2+280:10020030+1+1:a'",
        b"HIKOM:3:4:2+280:10020030+1+2:a:suffix:UUE'",
        b"HIKOM:3:4:2+280:10020030+1+2:a::ZIP'",
        b"HIKOM:3:4:2+280:10020030+1+2:a::MIM+2:b::UUE'",
        b"HIKOM:3:4:2+280:10020030+1+3:a:@0@'",
        b"HIKOM:3:4:2+280:10020030+1+2:a::MIM:1000'",
        b"HIKOM:3:4:2+280:10020030+1+3:a::UUE'",
        b"HIKOM:3:4:2+280:10020030+1+3:a+3:b+3:c+3:d+3:e+3:f+3:g+3:h+3:i+3:j'",
    ]);
    rejects::<Hikoms4>(&[b"HIKOMS:11:4+1+0+0'"]);
}

/// Recognizes explicitly empty bank bounds and shortens unused service slots.
#[test]
fn communication_groups() {
    let range = decode::<Hkkom4>(b"HKKOM:2:4+:+:+12'").expect("omitted bounds");
    assert_eq!((range.from, range.to, range.limit), (None, None, Some(12)));

    let body = decode::<Hikom4>(b"HIKOM:3:4:2+280:10020030+2+1:a:00+2:b::MIM:1+3:c:::'")
        .expect("service groups");
    assert!(matches!(
        body.access.as_slice(),
        [
            Access::TOnline { .. },
            Access::Tcp {
                version: Some(1),
                ..
            },
            Access::Https(_)
        ]
    ));
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(3, Some(2), &body)
        .expect("write services");
    assert_eq!(out, b"HIKOM:3:4:2+280:10020030+2+1:a:00+2:b::MIM:1+3:c'");
}

/// An oversized announcement body must not append a header or subject.
#[test]
fn oversized_announcement_is_atomic() {
    let body = Hikim2 {
        subject: "s".into(),
        text: "x".repeat(2049),
    };
    let mut out = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(1, None, &body)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
