//! Offline wire fixtures for Security PIN/TAN C.3.1 and E.2.1.

mod schema_support;

use finster::{
    field::security::media::Selection,
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hihsis1, Hitab1, Hitab2, Hitab3, Hitab4, Hitab5, Hitabs5},
        hk::{Hkhsi1, Hktab1, Hktab2, Hktab3, Hktab4, Hktab5},
    },
    serde::de::from_body,
    wire::writer::MessageWriter,
};
use schema_support::{decode, encoded};

/// Code 2 changes from active to available in version 3.
#[test]
fn inventory_request_versions() {
    assert_eq!(
        decode::<Hktab2>(b"HKTAB:4:2+2'").expect("v2").selection,
        Selection::Active
    );
    assert_eq!(
        decode::<Hktab3>(b"HKTAB:4:3+2'").expect("v3").selection,
        Selection::Available
    );
    let request = Hktab5 {
        selection: Selection::Available,
        class: 'B',
    };
    assert_eq!(
        encoded(&request, 4, None).expect("bilateral filter in v5"),
        b"HKTAB:4:5+2+B'"
    );
}

/// List numbers are identifiers; zero and 99 media are both permitted.
#[test]
fn inventory_replies() {
    let list = decode::<Hitab1>(b"HITAB:5:1:4+2+L:1:::007:5:20240229:20240101+G:2:CARD:2'")
        .expect("archived list and card");
    assert_eq!(
        list.entries[0]
            .list_number
            .as_ref()
            .expect("list number")
            .reveal(),
        "007"
    );
    let empty = decode::<Hitab5>(b"HITAB:5:5:4+2'").expect("empty inventory");
    assert!(empty.entries.is_empty());
    let full = format!("HITAB:5:4:4+0{}'", "+S:1".repeat(99));
    let full = decode::<Hitab4>(full.as_bytes()).expect("full inventory");
    assert_eq!(full.entries.len(), 99);
    let bilateral = decode::<Hitab5>(b"HITAB:5:5:4+2+B:1:975'").expect("bilateral medium");
    assert_eq!(bilateral.entries[0].security_function, Some(975));
}

/// Flattened account positions shift as the phone and security-function slots appear.
#[test]
fn sparse_accounts() {
    let card =
        decode::<Hitab2>(b"HITAB:5:2:4+1+G:1:CARD:01:2:123::280:10020030:20240101:20241231'")
            .expect("card with ordering account");
    assert_eq!(
        card.entries[0].ordering_account[0]
            .as_ref()
            .expect("ordering account")
            .reveal(),
        "123"
    );
    decode::<Hitab2>(b"HITAB:5:2:4+0+M:1:::::::::::Desk'").expect("no phone slot in v2");
    let masked =
        decode::<Hitab3>(b"HITAB:5:3:4+0+M:1:::::::::::Desk:***12'").expect("masked mobile number");
    assert!(masked.entries[0].masked_phone.is_some());
    decode::<Hitab4>(b"HITAB:5:4:4+0+M:1:::::::::::Desk::?+44123'").expect("plain phone in v4");
    let mobile = decode::<Hitab5>(
        b"HITAB:5:5:4+0+M:1::::::::::::Desk::?+44123:DE02120300000000202051:BYLADEM1001:::::23'",
    )
    .expect("mobile with billing account");
    let entry = &mobile.entries[0];
    assert!(entry.phone.is_some());
    let account = entry.sms_account.as_ref().expect("billing account");
    assert_eq!(account.bic.as_ref().expect("BIC").reveal(), "BYLADEM1001");
    assert_eq!(entry.free_tans, Some(23));
}

/// HHD IDs are sensitive; Secoder confirmations occupy the slot after the absent ID.
#[test]
fn reader_segments() {
    let reader = decode::<Hkhsi1>(b"HKHSI:7:1+G+private-id+N'").expect("HHD reader");
    assert!(matches!(
        reader,
        Hkhsi1::Generator {
            reader_id: Some(_),
            ..
        }
    ));
    assert!(!format!("{reader:?}").contains("private"));
    let secoder = Hkhsi1::Secoder {
        confirmation: Some(true),
    };
    assert_eq!(
        encoded(&secoder, 7, None).expect("Secoder confirmation"),
        b"HKHSI:7:1+S++J'"
    );
}

/// Verifies that only the header, not the body, prevents checked decoding.
fn reject_header<T: SegmentPayload>(bytes: &[u8]) {
    let parsed = parse_message(bytes).expect("wire syntax valid");
    from_body::<T>(&parsed[0]).expect("valid body independent of header");
    assert!(
        parsed[0].decode_as::<T>().is_err(),
        "accepted invalid header: {bytes:?}"
    );
}

/// Rejects an unexpected request reference and a missing response reference.
#[test]
fn media_reference_direction() {
    reject_header::<Hktab1>(b"HKTAB:1:1:2+0'");
    reject_header::<Hitab5>(b"HITAB:1:5+0'");
}

/// Rejects a malformed body under its proper header.
fn reject<T: SegmentPayload>(bytes: &[u8]) {
    assert!(
        matches!(decode::<T>(bytes), Err(DecodeError::Payload(_))),
        "expected invalid body: {bytes:?}"
    );
}

/// Rejects invalid domains and nested field conditions.
#[test]
fn malformed_media_segments() {
    reject::<Hktab1>(b"HKTAB:1:1+1'");
    reject::<Hktab3>(b"HKTAB:1:3+3'");
    reject::<Hktab2>(b"HKTAB:1:2+2+A'");
    reject::<Hktab4>(b"HKTAB:1:4+1'");
    reject::<Hktab4>(b"HKTAB:1:4+1+B'");
    reject::<Hitabs5>(b"HITABS:1:5:2+1+0+0+1'");
    reject::<Hitab1>(b"HITAB:1:1:2+3'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+G:1'");
    reject::<Hitab2>(b"HITAB:1:2:2+0+S:1'");
    reject::<Hitab3>(b"HITAB:1:3:2+0+M:1::::::::::::***12'");
    reject::<Hitab3>(b"HITAB:1:3:2+0+M:1:::::::::::Desk'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+M:1::::::::::::Desk'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+G:1:CARD:1:@0@'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+L:1:::L:5:20240101:20240102:x'");
    reject::<Hitab4>(b"HITAB:1:4:2+0+S:5'");
    reject::<Hitab4>(b"HITAB:1:4:2+0+B:1:975'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+B:1'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+B:1:999'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+B:1:0900'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+S:1:975'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+L:1:::N:5:20230229'");
    let over = format!("HITAB:5:4:4+0{}'", "+S:1".repeat(100));
    reject::<Hitab4>(over.as_bytes());
}

/// Allows only the exact cardless app inventory shape, and only on input.
#[test]
fn cardless_app_is_a_read_only_v4_exception() {
    let app = decode::<Hitab4>(b"HITAB:4:4:3+0+G:1:::::::::::Phone'").expect("legacy app");
    assert!(encoded(&app, 4, Some(3)).is_err());
    reject::<Hitab4>(b"HITAB:4:4:3+0+G:1:CARD::::::::::Phone'");
    reject::<Hitab4>(b"HITAB:4:4:3+0+G:2:::::::::::Phone'");
    reject::<Hitab5>(b"HITAB:4:5:3+0+G:1::::::::::::Phone'");
}

/// Rejects invalid reader classes, attributes and BPD requirements.
#[test]
fn malformed_reader_segments() {
    reject::<Hkhsi1>(b"HKHSI:1:1+M'");
    reject::<Hkhsi1>(b"HKHSI:1:1+S+private'");
    reject::<Hkhsi1>(b"HKHSI:1:1+G++Y'");
    reject::<Hkhsi1>(b"HKHSI:1:1+G+1234567890123456789012345678901'");
    reject::<Hihsis1>(b"HIHSIS:2:1:1+1+0+0+J'");
    reject::<Hihsis1>(b"HIHSIS:2:1:1+1+0+0+N:@1@J'");
    reject::<Hihsis1>(b"HIHSIS:2:1:1+1+0+0+J:X'");
}

/// Refuses caller-constructed incompatible filters before changing the message.
#[test]
fn outbound_version_guards() {
    let request = Hktab4 {
        selection: Selection::Active,
        class: 'B',
    };
    let mut out = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(2, None, &request)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
