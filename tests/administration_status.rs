//! Independent wire fixtures for Formals C.7 and C.9.

use finster::{
    administration::{
        NumberedPayload,
        envelope::MessageReference,
        feedback::{FeedbackEntry, FeedbackMessage},
        status::{DecodeError, Hipro4, Hipros4, Hklif1, Hkpro4},
    },
    field::job::{JobParameters, SecurityClass},
    parse_message,
    serde::{de::from_body, ser::to_body},
    wire::writer::MessageWriter,
};
use jiff::civil::{date, time};
use serde::{Serialize, de::DeserializeOwned};

/// Checks decoding and encoding independently against the given fixture.
fn fixture<T>(body: T, reference: Option<u16>, wire: &[u8])
where
    T: NumberedPayload<DecodeError = DecodeError>
        + std::fmt::Debug
        + PartialEq
        + Serialize
        + DeserializeOwned,
{
    let segments = parse_message(wire).expect("valid wire");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment")
    };
    assert_eq!(segment.decode_as::<T>().expect("valid typed body"), body);
    let mut output = Vec::new();
    body.encode(&mut MessageWriter::new(&mut output), 3, reference)
        .expect("valid outbound body");
    assert_eq!(output, wire);
    let body_start = output
        .iter()
        .position(|&b| b == b'+' || b == b'\'')
        .expect("framed segment");
    assert_eq!(
        to_body(&body).expect("serde encode"),
        &output[body_start..output.len() - 1]
    );
    assert_eq!(segment.decode_serde_as::<T>().expect("serde decode"), body);
}

/// Checks errors at the schema layer rather than in the wire lexer.
fn rejects<T: NumberedPayload + DeserializeOwned>(wires: &[&[u8]]) {
    for &wire in wires {
        let seg = parse_message(wire).expect("lexically valid fixture");
        assert!(seg[0].decode_as::<T>().is_err(), "accepted {wire:?}");
        assert!(
            seg[0].decode_serde_as::<T>().is_err(),
            "serde accepted {wire:?}"
        );
        if seg[0].version() == T::VERSION && seg[0].reference().is_some() == T::REQUIRES_REFERENCE {
            assert!(
                from_body::<T>(&seg[0]).is_err(),
                "serde body accepted {wire:?}"
            );
        }
    }
}

/// Confirms a failed writer did not append even the header.
fn rejects_write<T: NumberedPayload + Serialize>(value: T, reference: Option<u16>) {
    if reference.is_some() == T::REQUIRES_REFERENCE {
        assert!(to_body(&value).is_err());
    }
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
    fixture(Hkpro4::default(), None, b"HKPRO:3:4'");
    fixture(
        Hkpro4 {
            from: Some(date(2024, 1, 1)),
            ..Default::default()
        },
        None,
        b"HKPRO:3:4+20240101'",
    );
    fixture(
        Hkpro4 {
            until: Some(date(2024, 2, 29)),
            max_entries: Some(25),
            continuation: Some("p:+\u{fc}".into()),
            ..Default::default()
        },
        None,
        b"HKPRO:3:4++20240229+25+p?:?+\xfc'",
    );
    rejects::<Hkpro4>(&[
        b"HKPRO:3:3'",
        b"HKPRO:3:4:2'",
        b"HKPRO:3:4+20230229'",
        b"HKPRO:3:4+++0'",
        b"HKPRO:3:4+++0002'",
        b"HKPRO:3:4+++@1@1'",
        b"HKPRO:3:4+:20240101'",
        b"HKPRO:3:4++++a+b'",
        b"HKPRO:3:4++++ cursor'",
        b"HKPRO:3:4++++123456789012345678901234567890123456'",
    ]);
    rejects_write(
        Hkpro4 {
            max_entries: Some(10000),
            ..Default::default()
        },
        None,
    );
}

/// C.7 response binds to this request while describing an earlier message.
#[test]
fn historical_status() {
    let whole = Hipro4 {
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
        whole.clone(),
        Some(2),
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::Auftrag erledigt'",
    );
    let order = Hipro4 {
        order: Some(5),
        feedback: FeedbackEntry {
            message: FeedbackMessage::new("9210".into(), "Kontof\u{fc}hrung".into()),
            element: Some("3,1".into()),
            parameters: vec![String::new(), "a:b".into()],
        },
        ..whole.clone()
    };
    fixture(
        order,
        Some(2),
        b"HIPRO:3:4:2+4711:3+5+20020210+113025+9210:3,1:Kontof\xfchrung::a?:b'",
    );
    rejects::<Hipro4>(&[
        b"HIPRO:3:4+4711:3+4+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3+0+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:03++20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3+1000+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+1020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113060+0020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020:1:OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::@2@OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::OK+0020::OK'",
    ]);
    rejects_write(whole.clone(), None);
    rejects_write(
        Hipro4 {
            order: Some(1000),
            ..whole.clone()
        },
        Some(2),
    );
    rejects_write(
        Hipro4 {
            time: time(11, 30, 25, 1),
            ..whole
        },
        Some(2),
    );
}

/// C.7 bank parameters are three scalar groups with no extra parameter DEG.
#[test]
fn status_parameters() {
    fixture(
        Hipros4 {
            parameters: JobParameters::new(12, 3, SecurityClass::CertifiedNonRepudiation)
                .expect("valid limits"),
        },
        Some(1),
        b"HIPROS:3:4:1+12+3+4'",
    );
    rejects::<Hipros4>(&[
        b"HIPROS:3:4+12+3+4'",
        b"HIPROS:3:4:1+12:3:4'",
        b"HIPROS:3:4:1+12+3+5'",
        b"HIPROS:3:4:1+012+3+4'",
        b"HIPROS:3:4:1+12+4+4'",
        b"HIPROS:3:4:1+1000+3+4'",
        b"HIPROS:3:4:1+12+@1@3+4'",
        b"HIPROS:3:4:1+12+3+4+0'",
    ]);
    assert!(JobParameters::new(12, 4, SecurityClass::CertifiedNonRepudiation).is_err());
}

/// C.9 life indicator consists solely of its unreferenced customer header.
#[test]
fn life_indicator() {
    fixture(Hklif1, None, b"HKLIF:3:1'");
    rejects::<Hklif1>(&[b"HKLIF:3:2'", b"HKLIF:3:1:2'", b"HKLIF:3:1+'"]);
    rejects_write(Hklif1, Some(2));
}
