//! Independent wire fixtures for Formals C.7 and C.9.

use finster::{
    administration::{
        envelope::MessageReference,
        feedback::{FeedbackEntry, FeedbackMessage},
        status::{Hipro, Hipros, Hklif, Hkpro, Status},
    },
    parse_message,
    wire::writer::MessageWriter,
};
use jiff::civil::{date, time};

/// Checks decoding and encoding independently against the given fixture.
fn fixture(body: Status, reference: Option<u16>, wire: &[u8]) {
    let segments = parse_message(wire).expect("valid wire");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment")
    };
    assert_eq!(Status::try_from(segment).expect("valid typed body"), body);
    let mut output = Vec::new();
    body.encode(&mut MessageWriter::new(&mut output), 3, reference)
        .expect("valid outbound body");
    assert_eq!(output, wire);
}

/// Checks errors at the schema layer rather than in the wire lexer.
fn rejects(wires: &[&[u8]]) {
    for &wire in wires {
        let seg = parse_message(wire).expect("lexically valid fixture");
        assert!(Status::try_from(&seg[0]).is_err(), "accepted {wire:?}");
    }
}

/// Confirms a failed writer did not append even the header.
fn rejects_write(value: Status, reference: Option<u16>) {
    let mut out = b"prefix".to_vec();
    assert!(
        value
            .encode(&mut MessageWriter::new(&mut out), 3, reference)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}

/// C.7 request dates and cursor retain omitted positions and Latin-1 escapes.
#[test]
fn status_request() {
    fixture(Status::Hkpro(Hkpro::default()), None, b"HKPRO:3:4'");
    fixture(
        Status::Hkpro(Hkpro {
            until: Some(date(2024, 2, 29)),
            max_entries: Some(25),
            continuation: Some("p:+\u{fc}".into()),
            ..Default::default()
        }),
        None,
        b"HKPRO:3:4++20240229+25+p?:?+\xfc'",
    );
    rejects(&[
        b"HKPRO:3:3'",
        b"HKPRO:3:4:2'",
        b"HKPRO:3:4+20230229'",
        b"HKPRO:3:4+++0'",
        b"HKPRO:3:4+++0002'",
        b"HKPRO:3:4+++@1@1'",
        b"HKPRO:3:4+:20240101'",
        b"HKPRO:3:4++++a+b'",
    ]);
    rejects_write(
        Status::Hkpro(Hkpro {
            max_entries: Some(10000),
            ..Default::default()
        }),
        None,
    );
}

/// C.7 response binds to this request while describing an earlier message.
#[test]
fn historical_status() {
    let whole = Hipro {
        original: MessageReference {
            dialog_id: "4711".into(),
            message_number: 3,
        },
        order: None,
        date: date(2002, 2, 10),
        time: time(11, 30, 25, 0),
        feedback: FeedbackEntry {
            message: FeedbackMessage::new("0020".into(), "Auftrag erledigt".into()),
            element: None,
            parameters: vec![],
        },
    };
    fixture(
        Status::Hipro(whole.clone()),
        Some(2),
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::Auftrag erledigt'",
    );
    let order = Hipro {
        order: Some(5),
        feedback: FeedbackEntry {
            message: FeedbackMessage::new("9210".into(), "Kontof\u{fc}hrung".into()),
            element: Some("3,1".into()),
            parameters: vec![String::new(), "a:b".into()],
        },
        ..whole.clone()
    };
    fixture(
        Status::Hipro(order),
        Some(2),
        b"HIPRO:3:4:2+4711:3+5+20020210+113025+9210:3,1:Kontof\xfchrung::a?:b'",
    );
    rejects(&[
        b"HIPRO:3:4+4711:3+4+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3+0+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113060+0020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020:1:OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::@2@OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::OK+0020::OK'",
    ]);
    rejects_write(Status::Hipro(whole.clone()), None);
    rejects_write(
        Status::Hipro(Hipro {
            time: time(11, 30, 25, 1),
            ..whole
        }),
        Some(2),
    );
}

/// C.7 bank parameters are three scalar groups with no extra parameter DEG.
#[test]
fn status_parameters() {
    fixture(
        Status::Hipros(Hipros {
            max_orders: 12,
            min_signatures: 3,
            security_class: 4,
        }),
        Some(1),
        b"HIPROS:3:4:1+12+3+4'",
    );
    rejects(&[
        b"HIPROS:3:4+12+3+4'",
        b"HIPROS:3:4:1+12:3:4'",
        b"HIPROS:3:4:1+12+3+5'",
        b"HIPROS:3:4:1+12+@1@3+4'",
        b"HIPROS:3:4:1+12+3+4+0'",
    ]);
    rejects_write(
        Status::Hipros(Hipros {
            max_orders: 12,
            min_signatures: 4,
            security_class: 4,
        }),
        Some(1),
    );
}

/// C.9 life indicator consists solely of its unreferenced customer header.
#[test]
fn life_indicator() {
    fixture(Status::Hklif(Hklif), None, b"HKLIF:3:1'");
    rejects(&[b"HKLIF:3:2'", b"HKLIF:3:1:2'", b"HKLIF:3:1+'"]);
    rejects_write(Status::Hklif(Hklif), Some(2));
}
