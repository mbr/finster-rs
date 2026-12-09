//! Byte fixtures for the FinTS 3.0 administrative segments.

use finster::{
    administration::{
        envelope::{Hnhbk3, Hnhbs1},
        misc::{Hkidn2, Hksyn3, Hkvvb3},
    },
    dialog::{Dialog, DialogConfig, init::InitRequest},
    parse_message,
    segments::{Segment, SegmentPayload},
    wire::writer::{MessageWriter, WriteError},
};
use sec::Secret;

/// Encodes one typed segment without using the parser as an oracle.
fn bytes<T: SegmentPayload>(seg: Segment<T>) -> Vec<u8> {
    let mut out = vec![];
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

#[test]
fn header_and_trailer_sizes_and_numbers() {
    let trailer = bytes(Segment::new(5, Hnhbs1::new(9999)));
    assert_eq!(trailer, b"HNHBS:5:1+9999'");
    let header = bytes(Hnhbk3::new("G\u{fc}+", 9999, trailer.len()).expect("valid header"));
    assert_eq!(header, b"HNHBK:1:3+000000000052+300+G\xfc?++9999'");
    assert_eq!(header.len() + trailer.len(), 52);
    let reply = Hnhbk3::reply("4711", 3, 278, "4711", 3).expect("valid reply");
    assert_eq!(bytes(reply), b"HNHBK:1:3+000000000319+300+4711+3+4711:3'");
}

#[cfg(target_pointer_width = "64")]
#[test]
fn header_supports_full_wire_size_width() {
    let body_len = 999_999_999_999usize - b"HNHBK:1:3+999999999999+300+0+1'".len();
    let header = Hnhbk3::new("0", 1, body_len).expect("largest dig 12");
    assert_eq!(bytes(header), b"HNHBK:1:3+999999999999+300+0+1'");
    assert_eq!(
        Hnhbk3::new("0", 1, body_len + 1),
        Err(WriteError::MessageTooLarge)
    );
}

/// Adding even a minimal header to this body would overflow `usize`.
#[test]
fn header_rejects_body_size_overflow() {
    assert_eq!(
        Hnhbk3::new("0", 1, usize::MAX),
        Err(WriteError::MessageTooLarge)
    );
}

/// Measures the quoted Latin-1 header rather than its input string length.
#[test]
fn measured_size_matches_assembled_message() {
    let trailer = bytes(Segment::new(4, Hnhbs1::new(2)));
    let header = Hnhbk3::new(" Gr\u{fc}n+ ", 2, trailer.len()).expect("valid header");
    let declared_size = header.inner.message_size;
    let mut message = bytes(header);
    assert!(message.ends_with(b"+Gr\xfcn?++2'"));
    message.extend(trailer);
    assert_eq!(declared_size, message.len() as u64);
    let parsed = parse_message(&message).expect("message boundaries");
    assert_eq!(parsed.len(), 2);
    assert_eq!(
        parsed[0].decode_as::<Hnhbk3>().expect("header").dialog_id,
        "Gr\u{fc}n+"
    );
    assert_eq!(
        parsed[1]
            .decode_as::<Hnhbs1>()
            .expect("trailer")
            .message_number,
        2
    );
}

#[test]
fn message_field_boundaries() {
    for id in ["   ".to_owned(), "x".repeat(31)] {
        assert!(Hnhbk3::new(&id, 1, 0).is_err());
        assert!(Hnhbk3::reply("4711", 1, 0, id, 1).is_err());
    }
    assert!(Hnhbk3::new("\u{fc}".repeat(30), 1, 0).is_ok());
    for n in [0, 10_000, u16::MAX] {
        assert!(Hnhbk3::new("0", n, 0).is_err());
        assert!(Hnhbk3::reply("4711", 1, 0, "4711", n).is_err());
        rejects(Hnhbs1::new(n));
    }
}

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

#[test]
fn identification_and_sync_modes() {
    let mut id = Hkidn2::new("01020030", "J\u{f6}rg+?", "0");
    assert_eq!(
        bytes(Segment::new(3, id.clone())),
        b"HKIDN:3:2+280:01020030+J\xf6rg?+??+0+1'"
    );
    id.system_required = false;
    id.customer = "9999999999".into();
    assert_eq!(
        bytes(Segment::new(2, id)),
        b"HKIDN:2:2+280:01020030+9999999999+0+0'"
    );
    for (mode, expected) in [
        (0, b"HKSYN:5:3+0'"),
        (1, b"HKSYN:5:3+1'"),
        (2, b"HKSYN:5:3+2'"),
    ] {
        assert_eq!(bytes(Segment::new(5, Hksyn3 { mode })), expected);
    }
    rejects(Hksyn3 { mode: 3 });
}

/// Appends several typed requests containing escaped text and checks framing.
#[test]
fn writes_quoted_initialization_requests_in_sequence() {
    let mut out = vec![];
    let mut msg = MessageWriter::new(&mut out);
    Segment::new(3, Hkidn2::new("01234567", "J\u{f6}rg+?", "@'"))
        .write_to(&mut msg)
        .expect("identification");
    Segment::new(4, Hkvvb3::new("Pr\u{fc}f+?", "1:2@'"))
        .write_to(&mut msg)
        .expect("product metadata");
    Segment::new(5, Hksyn3::new_system_id())
        .write_to(&mut msg)
        .expect("synchronization");
    assert_eq!(out, b"HKIDN:3:2+280:01234567+J\xf6rg?+??+?@?'+1'HKVVB:4:3+0+0+0+Pr\xfcf?+??+1?:2?@?''HKSYN:5:3+0'");
    let parsed = parse_message(&out).expect("framed requests");
    assert_eq!(parsed.len(), 3);
    assert_eq!(parsed[0].de(2, 0), Some(b"@'".as_slice()));
    assert!(!parsed[0].is_binary(2, 0));
    assert_eq!(parsed[1].de(4, 0), Some(b"1:2@'".as_slice()));
    assert_eq!(parsed[2].de(0, 0), Some(b"0".as_slice()));
}

/// Unencodable user and product fields must not affect earlier segments.
#[test]
fn invalid_initialization_text_leaves_written_segments_intact() {
    let mut out = bytes(Segment::new(2, Hksyn3::new_system_id()));
    assert!(matches!(
        Segment::new(3, Hkidn2::new("12345678", "user", "bad\u{20ac}"))
            .write_to(&mut MessageWriter::new(&mut out)),
        Err(WriteError::Payload(_))
    ));
    assert_eq!(out, b"HKSYN:2:3+0'");
    assert!(matches!(
        Segment::new(4, Hkvvb3::new("finster", "1\n2")).write_to(&mut MessageWriter::new(&mut out)),
        Err(WriteError::Payload(_))
    ));
    assert_eq!(out, b"HKSYN:2:3+0'");
}

#[test]
fn identification_rejects_malformed_required_fields() {
    for bank in ["", "1002003", "100200300", "0000000+"] {
        rejects(Hkidn2::new(bank, "u", "0"));
    }
    for id in [" ".into(), "x".repeat(31)] {
        rejects(Hkidn2::new("10020030", &id, "0"));
        rejects(Hkidn2::new("10020030", "u", id));
    }
}

#[test]
fn preparation_carries_five_required_groups() {
    let mut vvb = Hkvvb3::new(" Gen\u{e8}ve+ ", " 1234? ");
    assert_eq!(
        bytes(Segment::new(4, vvb.clone())),
        b"HKVVB:4:3+0+0+0+Gen\xe8ve?++1234??'"
    );
    vvb.bpd = 999;
    vvb.upd = 998;
    for (lang, code) in [(1, b'1'), (2, b'2'), (3, b'3')] {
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

#[test]
fn preparation_field_boundaries() {
    let valid = Hkvvb3::new("\u{fc}".repeat(25), "+".repeat(5));
    let _ = bytes(Segment::new(4, valid.clone()));
    rejects(Hkvvb3 {
        bpd: 1000,
        ..valid.clone()
    });
    rejects(Hkvvb3 {
        upd: 1000,
        ..valid.clone()
    });
    rejects(Hkvvb3 {
        language: 4,
        ..valid
    });
    for name in [" ".into(), "\u{fc}".repeat(26)] {
        rejects(Hkvvb3::new(name, "1"));
    }
    for version in [" ", "123456"] {
        rejects(Hkvvb3::new("name", version));
    }
}
