//! Typed return-message checks against Formals H.2 examples and wire variants.

use finster::{
    administration::{
        feedback::{FeedbackEntry, Hirmg2, Hirms2},
        status::Hipro4,
    },
    parse_message,
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses exactly one wire segment without changing its header.
fn segment(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid common syntax")
        .try_into()
        .expect("one segment");
    segment
}

#[test]
fn decodes_global_and_bound_responses_and_writes_the_spec_layouts() {
    let message = b"HIRMG:3:2+0010::Nachricht entgegengenommen'";
    let global = segment(message)
        .decode_as::<Hirmg2>()
        .expect("global response");
    assert_eq!(global.entries[0].message.code(), "0010");
    assert_eq!(global.entries[0].element, None);
    let mut bytes = Vec::new();
    global
        .encode(&mut MessageWriter::new(&mut bytes), 3)
        .expect("encode global response");
    assert_eq!(bytes, message);

    let wire =
        b"HIRMS:5:2:6+9210:15:Kontonummer existiert nicht+3950:3,4:Pr\xfcfung?: A?+B:abc??:x?@y'";
    let bound = segment(wire)
        .decode_as::<Hirms2>()
        .expect("segment response");
    assert_eq!(bound.reference, 6);
    assert_eq!(bound.entries.len(), 2);
    let entry = &bound.entries[1];
    assert_eq!(entry.message.code(), "3950");
    assert_eq!(entry.element.as_deref(), Some("3,4"));
    assert_eq!(entry.message.text(), Some("Pr\u{fc}fung: A+B"));
    assert_eq!(entry.parameters, ["abc?", "x@y"]);
    bytes.clear();
    bound
        .encode(&mut MessageWriter::new(&mut bytes), 5)
        .expect("encode segment response");
    assert_eq!(bytes, wire);

    let positions = b"HIRMG:2:2+3950::Umstellung:0::20261101'";
    let feedback = segment(positions)
        .decode_as::<Hirmg2>()
        .expect("omitted parameter");
    assert_eq!(feedback.entries[0].parameters, ["0", "", "20261101"]);
    bytes.clear();
    feedback
        .encode(&mut MessageWriter::new(&mut bytes), 2)
        .expect("encode omitted parameter");
    assert_eq!(bytes, positions);
    assert_eq!(
        segment(b"HIRMG:3:2+0010::Nachricht entgegengenommen::'")
            .decode_as::<Hirmg2>()
            .expect("optional tail"),
        global
    );
}

/// Explicit trailing omissions survive writing but normalize on input.
#[test]
fn trailing_parameters_are_physical_slots() {
    let mut value = segment(b"HIRMG:3:2+0010::OK'")
        .decode_as::<Hirmg2>()
        .expect("feedback");
    value.entries[0]
        .parameters
        .extend([String::new(), String::new()]);
    let mut wire = Vec::new();
    value
        .encode(&mut MessageWriter::new(&mut wire), 3)
        .expect("encode feedback with trailing omissions");
    assert_eq!(wire, b"HIRMG:3:2+0010::OK::'");
    let decoded = segment(&wire).decode_as::<Hirmg2>().expect("feedback");
    assert!(decoded.entries[0].parameters.is_empty());
}

#[test]
fn rejects_bad_scope_codes_layouts_repertoires_and_binary_substitution() {
    for wire in [
        b"HIRMS:2:2+0010::OK'".as_slice(),
        b"HIRMS:2:2:3+9210:1,0:Bad'",
        b"HIRMS:2:2:3+9210:3,1,1:Bad'",
    ] {
        assert!(segment(wire).decode_as::<Hirms2>().is_err(), "{wire:?}");
    }
    for wire in [
        b"HIRMG:2:1+0010::OK'".as_slice(),
        b"HIRMG:2:2:1+0010::OK'",
        b"HIRMG:2:2+0010:1:OK'",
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
        assert!(segment(wire).decode_as::<Hirmg2>().is_err(), "{wire:?}");
    }
    let many = format!("HIRMG:2:2{}'", "+0010::OK".repeat(100));
    assert!(segment(many.as_bytes()).decode_as::<Hirmg2>().is_err());
}

/// Checks that only explicit token access reveals a push password.
fn check_redaction(entry: &FeedbackEntry, body: &impl std::fmt::Debug) {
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
}

/// Push return text is a credential, including when replayed in a status report.
#[test]
fn push_password_roundtrips_without_leaking_through_feedback_or_report_debug() {
    let input = b"HIRMS:3:2:5+3090::private-password?+?@\xfc'";
    let feedback = segment(input)
        .decode_as::<Hirms2>()
        .expect("segment response");
    check_redaction(&feedback.entries[0], &feedback);
    let mut bytes = Vec::new();
    feedback
        .encode(&mut MessageWriter::new(&mut bytes), 3)
        .expect("serialize original credential");
    assert_eq!(bytes, input);

    let input = b"HIPRO:3:4:5+4711:3+5+20020210+113025+3090::private-password?+?@\xfc'";
    let raw = segment(input);
    let report = raw.decode_as::<Hipro4>().expect("status report");
    check_redaction(&report.feedback, &report);
    bytes.clear();
    MessageWriter::new(&mut bytes)
        .write_payload(raw.seg_num(), raw.reference(), &report)
        .expect("serialize original credential");
    assert_eq!(bytes, input);
}

#[test]
fn invalid_late_feedback_does_not_append_partial_segment() {
    let mut feedback = segment(b"HIRMS:2:2:3+0010::OK+3010::Warn'")
        .decode_as::<Hirms2>()
        .expect("valid");
    let mut out = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(2, Some(4), &feedback)
            .is_err()
    );
    feedback.reference = 0;
    assert!(
        feedback
            .encode(&mut MessageWriter::new(&mut out), 2)
            .is_err()
    );
    feedback.reference = 3;
    feedback.entries[1].parameters.push("x".repeat(36));
    assert!(
        feedback
            .encode(&mut MessageWriter::new(&mut out), 2)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
