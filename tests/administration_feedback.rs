//! Typed return-message checks against Formals H.2 examples and wire variants.

use finster::{
    administration::{
        Body,
        feedback::{Feedback, Scope},
        try_decode,
    },
    parse_message,
    wire::writer::MessageWriter,
};

/// Parses exactly one wire segment and applies the feedback schema.
fn decode(wire: &[u8]) -> Result<Feedback, finster::administration::feedback::FeedbackError> {
    let segments = parse_message(wire).expect("valid common syntax");
    assert_eq!(segments.len(), 1);
    Feedback::decode(&segments[0])
}

/// Serializes a response using a caller-supplied sequence number.
fn encode(feedback: &Feedback, number: u16) -> Vec<u8> {
    let mut bytes = Vec::new();
    feedback
        .encode(&mut MessageWriter::new(&mut bytes), number)
        .expect("encode feedback");
    bytes
}

#[test]
fn decodes_global_and_bound_responses_and_writes_the_spec_layouts() {
    let message = b"HIRMG:3:2+0010::Nachricht entgegengenommen'";
    let global = decode(message).expect("global response");
    assert_eq!(global.scope, Scope::Message);
    assert_eq!(global.entries[0].message.code(), "0010");
    assert_eq!(global.entries[0].element, None);
    assert_eq!(encode(&global, 3), message);

    let segment =
        b"HIRMS:5:2:6+9210:15:Kontonummer existiert nicht+3950:3,4:Pr\xfcfung?: A?+B:abc??:x?@y'";
    let bound = decode(segment).expect("segment response");
    assert_eq!(bound.scope, Scope::Segment(6));
    assert_eq!(bound.entries.len(), 2);
    let entry = &bound.entries[1];
    assert_eq!(entry.message.code(), "3950");
    assert_eq!(entry.element.as_deref(), Some("3,4"));
    assert_eq!(entry.message.text(), Some("Pr\u{fc}fung: A+B"));
    assert_eq!(entry.parameters, ["abc?", "x@y"]);
    assert_eq!(encode(&bound, 5), segment);
    let positions = b"HIRMG:2:2+3950::Umstellung:0::20261101'";
    let feedback = decode(positions).expect("omitted parameter");
    assert_eq!(feedback.entries[0].parameters, ["0", "", "20261101"]);
    assert_eq!(encode(&feedback, 2), positions);
    assert_eq!(
        decode(b"HIRMG:3:2+0010::Nachricht entgegengenommen::'").expect("optional tail"),
        global
    );
}

#[test]
fn rejects_bad_scope_codes_layouts_repertoires_and_binary_substitution() {
    for wire in [
        b"HIRMG:2:1+0010::OK'".as_slice(),
        b"HIRMS:2:2+0010::OK'",
        b"HIRMG:2:2:1+0010::OK'",
        b"HIRMG:2:2+0010:1:OK'",
        b"HIRMS:2:2:3+9210:1,0:Bad'",
        b"HIRMS:2:2:3+9210:3,1,1:Bad'",
        b"HIRMG:2:2'",
        b"HIRMG:2:2+0010:OK'",
        b"HIRMG:2:2+010::OK'",
        b"HIRMG:2:2+0x10::OK'",
        b"HIRMG:2:2+1010::FinTS4'",
        b"HIRMG:2:2+0010::'",
        b"HIRMG:2:2+0010::a\nb'",
        b"HIRMG:2:2+0010:: OK'",
        b"HIRMG:2:2+0010::OK:a:b:c:d:e:f:g:h:i:j:k'",
        b"HIRMG:2:2+0010::OK+0010::@2@OK'",
        b"HIRMG:2:2+0010:@0@:OK'",
        b"HIRMG:2:2+0010::OK:@0@'",
    ] {
        assert!(decode(wire).is_err(), "{wire:?}");
    }
    let many = format!("HIRMG:2:2{}'", "+0010::OK".repeat(100));
    assert!(decode(many.as_bytes()).is_err());
}

/// Push return text is a credential, including when replayed in a status report.
#[test]
fn push_password_roundtrips_without_leaking_through_feedback_or_report_debug() {
    for input in [
        b"HIRMS:3:2:5+3090::private-password?+?@\xfc'".as_slice(),
        b"HIPRO:3:4:5+4711:3+5+20020210+113025+3090::private-password?+?@\xfc'",
    ] {
        let raw = parse_message(input).expect("wire grammar");
        let body = try_decode(&raw[0]).expect("valid").expect("supported");
        let entry = match &body {
            Body::Feedback(feedback) => &feedback.entries[0],
            Body::Status(finster::administration::status::Status::Hipro(report)) => {
                &report.feedback
            }
            _ => panic!("expected a feedback group"),
        };
        assert_eq!(
            entry.message.push_token().expect("3090 token").reveal(),
            "private-password+@\u{fc}"
        );
        assert_eq!(entry.message.text(), None);
        for rendered in [
            format!("{entry:?}"),
            format!("{:?}", entry.message),
            entry.message.to_string(),
            format!("{body:#?}"),
        ] {
            assert!(!rendered.contains("private-password"));
        }
        let mut bytes = Vec::new();
        body.encode(&mut bytes, 3, Some(5))
            .expect("serialize original credential");
        assert_eq!(bytes, input);
    }
}

#[test]
fn invalid_late_feedback_does_not_append_partial_segment() {
    let mut feedback = decode(b"HIRMS:2:2:3+0010::OK+3010::Warn'").expect("valid");
    feedback.entries[1].parameters.push("x".repeat(36));
    let mut out = b"prefix".to_vec();
    assert!(
        feedback
            .encode(&mut MessageWriter::new(&mut out), 2)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
