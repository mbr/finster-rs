//! Offline wire fixtures for Security PIN/TAN C.3.1.1 and E.2.1.

use finster::{
    parse_message,
    security::media::{Media, Selection, decode},
    wire::writer::MessageWriter,
};

/// Decodes and writes a hand-authored segment without losing its header.
fn fixture(bytes: &[u8]) -> Media {
    let segments = parse_message(bytes).expect("syntactically valid fixture");
    let s = &segments[0];
    let media = decode(s).expect("valid media segment");
    let mut out = Vec::new();
    media
        .write(
            &mut MessageWriter::new(&mut out),
            s.seg_num(),
            s.reference(),
        )
        .expect("valid outbound data");
    assert_eq!(out, bytes);
    media
}

/// Checks the change of meaning of code 2 and the introduction of class filters.
#[test]
fn inventory_request_versions() {
    for (bytes, active, expected_class) in [
        (b"HKTAB:4:1+3'".as_slice(), false, None),
        (b"HKTAB:4:2+2'", true, None),
        (b"HKTAB:4:3+2'", false, None),
        (b"HKTAB:4:4+1+S'", true, Some('S')),
        (b"HKTAB:4:5+2+B'", false, Some('B')),
    ] {
        let Media::Request {
            selection, class, ..
        } = fixture(bytes)
        else {
            panic!("expected request")
        };
        assert_eq!(
            selection,
            if active {
                Selection::Active
            } else {
                Selection::Available
            }
        );
        assert_eq!(class, expected_class);
    }
}

/// Checks the invariant bank-parameter prefix in every version.
#[test]
fn inventory_parameters() {
    for version in 1..=5 {
        let bytes = format!("HITABS:7:{version}:2+123+3+4'");
        let Media::Parameters { header, .. } = fixture(bytes.as_bytes()) else {
            panic!("expected parameters")
        };
        assert_eq!(
            (
                header.max_orders(),
                header.min_signatures(),
                header.security_class as u8
            ),
            (123, 3, 4)
        );
    }
}

/// Checks media groups and usage options for current and archived layouts.
#[test]
fn inventory_replies() {
    for (bytes, count) in [
        (
            b"HITAB:5:1:4+2+L:1:::LIST:5:20240229:20240101+G:2:CARD:2'".as_slice(),
            2,
        ),
        (b"HITAB:5:2:4+2+G:2:CARD:2:1'", 1),
        (b"HITAB:5:3:4+2+S:3'", 1),
        (b"HITAB:5:4:4+2+A:1'", 1),
        (b"HITAB:5:5:4+2+B:1:975'", 1),
        (b"HITAB:5:5:4+2'", 0),
    ] {
        let Media::Inventory { usage, entries, .. } = fixture(bytes) else {
            panic!("expected inventory")
        };
        assert_eq!(usage, 2);
        assert_eq!(entries.len(), count);
    }
    let full = format!("HITAB:5:4:4+0{}'", "+S:1".repeat(99));
    fixture(full.as_bytes());
}

/// Verifies flattened account boundaries and the mobile number alternatives.
#[test]
fn sparse_accounts_and_dates() {
    let generator = fixture(b"HITAB:5:2:4+1+G:1:CARD:01:2:123::280:10020030:20240101:20241231'");
    let Media::Inventory { entries, .. } = generator else {
        panic!("expected inventory")
    };
    assert_eq!(
        entries[0].ordering_account[0]
            .as_ref()
            .expect("ordering account")
            .reveal(),
        "123"
    );
    assert_eq!(
        entries[0].valid_until.expect("card expiry").to_string(),
        "2024-12-31"
    );
    for (bytes, masked, phone) in [
        (b"HITAB:5:2:4+0+M:1:::::::::::Desk:DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'".as_slice(), false, false),
        (b"HITAB:5:3:4+0+M:1:::::::::::Desk:***12:DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'", true, false),
        (b"HITAB:5:4:4+0+M:1:::::::::::Desk::?+44123:DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'", false, true),
        (b"HITAB:5:5:4+0+M:1::::::::::::Desk:***12::DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'", true, false),
    ] {
        let Media::Inventory { entries, .. } = fixture(bytes) else { panic!("expected inventory") };
        let entry = &entries[0];
        assert_eq!(entry.masked_phone.is_some(), masked);
        assert_eq!(entry.phone.is_some(), phone);
        assert_eq!(entry.free_tans, Some(23));
        assert_eq!(entry.activated.expect("activation").to_string(), "2020-01-01");
        assert_eq!(entry.sms_account.as_ref().expect("billing account").bic.as_ref().expect("BIC").reveal(), "BYLADEM1001");
    }
}

/// Requires well-formed wire to be rejected by the schema rather than lexer.
fn reject(bytes: &[u8]) {
    let parsed = parse_message(bytes).expect("wire syntax valid");
    assert!(decode(&parsed[0]).is_err(), "accepted invalid fixture");
}

/// Rejects wrong versions, scalar shapes, domains and nested field conditions.
#[test]
fn malformed_media_segments() {
    for bytes in [
        b"HKTAB:1:1+1'".as_slice(),
        b"HKTAB:1:3+3'",
        b"HKTAB:1:2+2+A'",
        b"HKTAB:1:4+1'",
        b"HKTAB:1:4+1+B'",
        b"HKTAB:1:5+1+@1@B'",
        b"HKTAB:1:6+0+A'",
        b"HKTAB:1:1:2+0'",
        b"HITAB:1:5+0'",
        b"HITABS:1:5+1+0+0'",
        b"HITABS:1:1:2+1000+0+0'",
        b"HITABS:1:3:2+1+4+1'",
        b"HITABS:1:4:2+1+1+5'",
        b"HITABS:1:5:2+1:2+0+0'",
        b"HITABS:1:5:2+1+0+0+1'",
        b"HITAB:1:1:2+3'",
        b"HITAB:1:1:2+0+G:1'",
        b"HITAB:1:2:2+0+S:1'",
        b"HITAB:1:3:2+0+M:1'",
        b"HITAB:1:3:2+0+M:1:::::::::::Desk'",
        b"HITAB:1:5:2+0+M:1::::::::::::Desk'",
        b"HITAB:1:1:2+0+G:1:CARD:1:@0@'",
        b"HITAB:1:1:2+0+L:1:::L:5:20240101:20240102:x'",
        b"HITAB:1:4:2+0+S:5'",
        b"HITAB:1:4:2+0+B:1:999'",
        b"HITAB:1:5:2+0+B:1'",
        b"HITAB:1:5:2+0+B:1:999'",
        b"HITAB:1:5:2+0+S:1:975'",
        b"HITAB:1:1:2+0+L:1:::N:5:20230229'",
    ] {
        reject(bytes);
    }
    let over = format!("HITAB:5:4:4+0{}'", "+S:1".repeat(100));
    reject(over.as_bytes());
}

/// Refuses caller-constructed incompatible filters before changing the message.
#[test]
fn outbound_version_guards() {
    let request = Media::Request {
        version: 4,
        selection: Selection::Active,
        class: Some('B'),
    };
    let mut out = b"prefix".to_vec();
    assert!(
        request
            .write(&mut MessageWriter::new(&mut out), 2, None)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
