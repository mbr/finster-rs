//! Protocol checks for message-wide and segment-bound feedback.

use finster::{
    dialog::request::{ResponseCode, Severity},
    field::administration::feedback::FeedbackEntry,
    parse_message,
    segments::hi::{Hipro4, Hirmg2, Hirms2},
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

/// Keeps interior parameter positions but discards the omitted input tail.
#[test]
fn positional_parameters() {
    let mut feedback = segment(b"HIRMG:2:2+3950::Umstellung:0::20261101::'")
        .decode_as::<Hirmg2>()
        .expect("positional feedback");
    assert_eq!(feedback.entries[0].parameters, ["0", "", "20261101"]);
    feedback.entries[0].parameters.push(String::new());
    let mut bytes = Vec::new();
    feedback
        .encode(&mut MessageWriter::new(&mut bytes), 2)
        .expect("write one explicit trailing slot");
    assert_eq!(bytes, b"HIRMG:2:2+3950::Umstellung:0::20261101:'");
}

/// Distinguishes the referenced segment from the position within it.
#[test]
fn bound_feedback_positions() {
    let feedback = segment(b"HIRMS:5:2:6+9210:15:Kontonummer existiert nicht+3950:3,4:Warnung'")
        .decode_as::<Hirms2>()
        .expect("bound feedback");
    assert_eq!(feedback.reference, 6);
    assert_eq!(feedback.entries[1].element.as_deref(), Some("3,4"));
}

/// Preserves a BPD update note alongside the message acknowledgement.
#[test]
fn nonstandard_feedback_is_read_only() {
    let wire = b"HIRMG:2:2+0010::OK+1040::Neue BPD+2010::Unknown class'";
    let feedback = segment(wire).decode_as::<Hirmg2>().expect("BPD update");
    let mut bytes = Vec::new();
    assert!(
        feedback
            .encode(&mut MessageWriter::new(&mut bytes), 2)
            .is_err()
    );
    assert!(bytes.is_empty());
    assert_eq!(feedback.entries[0].message.code(), "0010");
    let unknown = ResponseCode::from(feedback.entries[2].clone());
    assert_eq!(unknown.message.code(), "2010");
    assert!(unknown.is_error());
    let note = ResponseCode::from(feedback.entries[1].clone());
    assert_eq!(note.severity, Severity::Note);
    assert!(!note.is_error());
}

/// Rejects invalid scope, position, code, text and repetition counts.
#[test]
fn rejects_invalid_feedback() {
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
        b"HIRMG:2:2+0010:: OK'",
        b"HIRMG:2:2+0010::OK:a:b:c:d:e:f:g:h:i:j:k'",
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
        "private-password"
    );
    assert_eq!(entry.message.text(), None);
    for rendered in [
        format!("{body:#?}"),
        format!("{entry:?}"),
        format!("{:?}", entry.message),
        entry.message.to_string(),
    ] {
        assert!(!rendered.contains("private-password"));
    }
}

/// Treats push return text as a credential in both replies and status reports.
#[test]
fn push_password_is_redacted() {
    let reply = segment(b"HIRMS:3:2:5+3090::private-password'")
        .decode_as::<Hirms2>()
        .expect("segment response");
    check_redaction(&reply.entries[0], &reply);
    let report = segment(b"HIPRO:3:4:5+4711:3+5+20020210+113025+3090::private-password'")
        .decode_as::<Hipro4>()
        .expect("status report");
    check_redaction(&report.feedback, &report);
}

/// Leaves earlier output intact on a header mismatch or an invalid late entry.
#[test]
fn invalid_feedback_does_not_append_partial_segment() {
    let mut feedback = segment(b"HIRMS:2:2:3+0010::OK+3010::Warn'")
        .decode_as::<Hirms2>()
        .expect("valid feedback");
    let mut out = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(2, Some(4), &feedback)
            .is_err()
    );
    feedback.entries[1].parameters.push("x".repeat(36));
    assert!(
        feedback
            .encode(&mut MessageWriter::new(&mut out), 2)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
