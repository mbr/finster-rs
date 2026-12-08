//! Byte fixtures for the FinTS 3.0 administrative segments.

use finster::{
    dialog::{Dialog, DialogConfig, init::InitRequest},
    segments::{
        Segment, SegmentPayload,
        hkidn::Hkidn,
        hksyn::{Hksyn, SynchronizationMode},
        hkvvb::{Hkvvb, Language},
        hnhbk::Hnhbk,
        hnhbs::Hnhbs,
    },
    wire::writer::MessageWriter,
};
use sec::Secret;

/// Encodes one typed segment without using the parser as an oracle.
fn bytes<T: SegmentPayload>(seg: Segment<T>) -> Vec<u8> {
    let mut out = Vec::new();
    seg.write_to(&mut MessageWriter::new(&mut out))
        .expect("valid segment");
    out
}

/// A failed segment must not append even its header to the previous message.
fn rejects<T: SegmentPayload>(payload: T) {
    let mut out = b"prefix".to_vec();
    assert!(
        Segment::new(4, payload)
            .write_to(&mut MessageWriter::new(&mut out))
            .is_err()
    );
    assert_eq!(out, b"prefix");
}

/// Formals B.5.2-3: count the actual framed bytes, not text characters.
#[test]
fn header_and_trailer_sizes_and_numbers() {
    let trailer = bytes(Segment::new(5, Hnhbs::new(9999)));
    assert_eq!(trailer, b"HNHBS:5:1+9999'");
    let header = bytes(Hnhbk::new("G\u{fc}+", 9999, trailer.len()).expect("valid header"));
    assert_eq!(header, b"HNHBK:1:3+000000000052+300+G\xfc?++9999'");
    assert_eq!(header.len() + trailer.len(), 52);
}

/// Exercises the twelve-digit size limit without allocating the body.
#[cfg(target_pointer_width = "64")]
#[test]
fn header_supports_full_wire_size_width() {
    let body_len = 999_999_999_999usize - b"HNHBK:1:3+999999999999+300+0+1'".len();
    let header = Hnhbk::new("0", 1, body_len).expect("largest dig 12");
    assert_eq!(bytes(header), b"HNHBK:1:3+999999999999+300+0+1'");
    assert!(Hnhbk::new("0", 1, body_len + 1).is_err());
}

/// Checks the Formals H.2.2 bank header against its literal example.
#[test]
fn bank_header_size_includes_reference() {
    let header = Hnhbk::reply("4711", 3, 278, "4711", 3).expect("valid header");
    assert_eq!(bytes(header), b"HNHBK:1:3+000000000319+300+4711+3+4711:3'");
}

/// Formals B.5.3: invalid message numbers must not reach the wire.
#[test]
fn trailer_rejects_out_of_range_numbers() {
    for n in [0, 10_000, u16::MAX] {
        rejects(Hnhbs::new(n));
    }
}

/// Formals B.4.2, B.5.2-3: id ..30 and num ..4 >0.
#[test]
fn message_field_boundaries() {
    for id in ["   ".to_owned(), "x".repeat(31)] {
        assert!(Hnhbk::new(id, 1, 0).is_err());
    }
    assert!(Hnhbk::new("\u{fc}".repeat(30), 1, 0).is_ok());
    for id in [" ".into(), "x".repeat(31)] {
        assert!(Hnhbk::reply("4711", 1, 0, id, 1).is_err());
    }
    for n in [0, 10_000, u16::MAX] {
        assert!(Hnhbk::new("0", n, 0).is_err());
        assert!(Hnhbk::reply("4711", 1, 0, "4711", n).is_err());
    }
}

/// Checks the administrative bytes emitted by an actual PIN/TAN initialization.
#[test]
fn dialog_wraps_fresh_and_cached_system_ids() {
    for (system_id, inner, trailer) in [
        (
            None,
            b"HKIDN:3:2+280:10020030+12345+0+1'HKVVB:4:3+0+0+0+Test+1.0.0'HKSYN:5:3+0'".as_slice(),
            b"HNHBS:7:1+1'",
        ),
        (
            Some("2"),
            b"HKIDN:3:2+280:10020030+12345+2+1'HKVVB:4:3+0+0+0+Test+1.0.0'".as_slice(),
            b"HNHBS:6:1+1'",
        ),
    ] {
        let mut dialog = Dialog::new(DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("12345".into()),
            system_id: system_id.map(str::to_owned),
        });
        let (_, message) = dialog
            .init_request(&InitRequest::with_product_id("Test"))
            .expect("offline init");
        let wire = message.reveal().as_bytes();
        let header = format!("HNHBK:1:3+{:012}+300+0+1'", wire.len());
        assert!(wire.starts_with(header.as_bytes()));
        assert!(wire.ends_with(trailer));
        assert!(wire.windows(inner.len()).any(|s| s == inner));
        assert_eq!(
            wire.windows(6).filter(|s| *s == b"HKSYN:").count(),
            usize::from(system_id.is_none())
        );
    }
}

/// Formals C.3 and C.8; PIN/TAN B.7: initial sync and assigned-system forms.
#[test]
fn identification_and_sync_modes() {
    assert_eq!(
        bytes(Segment::new(3, Hkidn::new("10020030", "12345", "2"))),
        b"HKIDN:3:2+280:10020030+12345+2+1'"
    );
    assert_eq!(
        bytes(Segment::new(3, Hkidn::new("01020030", "J\u{f6}rg+?", "0"))),
        b"HKIDN:3:2+280:01020030+J\xf6rg?+??+0+1'"
    );
    for (mode, expected) in [
        (SynchronizationMode::NewSystemId, b"HKSYN:5:3+0'"),
        (SynchronizationMode::LastMessage, b"HKSYN:5:3+1'"),
        (SynchronizationMode::SignatureId, b"HKSYN:5:3+2'"),
    ] {
        assert_eq!(bytes(Segment::new(5, Hksyn { mode })), expected);
    }
}

/// Formals C.5: status 0 remains valid in anonymous identification.
#[test]
fn anonymous_identification() {
    let mut id = Hkidn::new("10020030", "9999999999", "0");
    id.system_id_status = 0;
    assert_eq!(
        bytes(Segment::new(2, id)),
        b"HKIDN:2:2+280:10020030+9999999999+0+0'"
    );
}

/// Formals C.3.1.2 and Messages B.2 / E.5 (Germany).
#[test]
fn identification_rejects_malformed_required_fields() {
    let valid = Hkidn::new("10020030", "u", "0");
    for country in ["28", "28A", "0280"] {
        rejects(Hkidn {
            country: country.into(),
            ..valid.clone()
        });
    }
    for bank in ["", "1002003", "100200300", "0000000+"] {
        rejects(Hkidn {
            bank_code: bank.into(),
            ..valid.clone()
        });
    }
    for id in [" ".into(), "x".repeat(31)] {
        rejects(Hkidn {
            customer_id: id.clone(),
            ..valid.clone()
        });
        rejects(Hkidn {
            system_id: id,
            ..valid.clone()
        });
    }
    rejects(Hkidn {
        system_id_status: 2,
        ..valid
    });
}

/// Formals C.3.1.3: absent BPD selects standard; explicit languages use 1..3.
#[test]
fn preparation_carries_five_required_groups() {
    let mut vvb = Hkvvb::new(" Gen\u{e8}ve+ ", " 1234? ");
    assert_eq!(
        bytes(Segment::new(4, vvb.clone())),
        b"HKVVB:4:3+0+0+0+Gen\xe8ve?++1234??'"
    );
    vvb.bpd_version = 999;
    vvb.upd_version = 998;
    for (lang, code) in [
        (Language::German, b'1'),
        (Language::English, b'2'),
        (Language::French, b'3'),
    ] {
        vvb.language = lang;
        let expected = [
            b"HKVVB:4:3+999+998+".as_slice(),
            &[code],
            b"+Gen\xe8ve?++1234??'",
        ]
        .concat();
        assert_eq!(bytes(Segment::new(4, vvb.clone())), expected);
    }
}

/// Product fields count Latin-1 bytes before escaping; versions are num ..3.
#[test]
fn preparation_field_boundaries() {
    let valid = Hkvvb::new("\u{fc}".repeat(25), "+".repeat(5));
    let _ = bytes(Segment::new(4, valid.clone()));
    rejects(Hkvvb {
        bpd_version: 1000,
        ..valid.clone()
    });
    rejects(Hkvvb {
        upd_version: 1000,
        ..valid.clone()
    });
    for name in [" ".into(), "\u{fc}".repeat(26)] {
        rejects(Hkvvb {
            product_name: name,
            ..valid.clone()
        });
    }
    for version in [" ", "123456"] {
        rejects(Hkvvb {
            product_version: version.into(),
            ..valid.clone()
        });
    }
}
