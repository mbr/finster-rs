//! Offline wire fixtures for Security PIN/TAN C.3.1.1 and E.2.1.

use finster::{
    parse_message,
    security::{
        SecurityError,
        media::{
            Hihsi1, Hihsis1, Hitab1, Hitab2, Hitab3, Hitab4, Hitab5, Hitabs1, Hitabs2, Hitabs3,
            Hitabs4, Hitabs5, Hkhsi1, Hktab1, Hktab2, Hktab3, Hktab4, Hktab5, Selection,
        },
    },
    segments::{Segment, SegmentPayload},
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};
use serde::{Serialize, de::DeserializeOwned};

/// Checks both decoders' values against the fixture using the opposite writer.
fn fixture<T>(bytes: &[u8]) -> T
where
    T: SegmentPayload<DecodeError = SecurityError> + DeserializeOwned + Serialize,
{
    let segments = parse_message(bytes).expect("syntactically valid fixture");
    let s = &segments[0];
    let value = s.decode_as::<T>().expect("valid media segment");
    let segment = bytes.strip_suffix(b"'").expect("segment terminator");
    let start = segment
        .iter()
        .position(|&b| b == b'+')
        .unwrap_or(segment.len());
    let body = &segment[start..];
    assert_eq!(to_body(&value).expect("encode legacy value"), body);
    let decoded = s.decode_serde_as::<T>().expect("valid serde media segment");
    assert_eq!(legacy_wire(s, &decoded), bytes);
    assert_eq!(legacy_wire(s, &value), bytes);
    decoded
}

/// Rebuilds the fixture header and writes the payload with the legacy codec.
fn legacy_wire<T: SegmentPayload>(s: &ParsedSegment, value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut out);
        let mut seg = match s.reference() {
            Some(r) => writer.segment_with_reference(T::TYPE, s.seg_num(), T::VERSION, r),
            None => writer.segment(T::TYPE, s.seg_num(), T::VERSION),
        }
        .expect("valid header");
        value.write(&mut seg).expect("valid outbound data");
    }
    out
}

/// Checks the change of meaning of code 2 and the introduction of class filters.
#[test]
fn inventory_request_versions() {
    assert_eq!(
        fixture::<Hktab1>(b"HKTAB:4:1+3'").selection,
        Selection::Available
    );
    assert_eq!(
        fixture::<Hktab2>(b"HKTAB:4:2+2'").selection,
        Selection::Active
    );
    assert_eq!(
        fixture::<Hktab3>(b"HKTAB:4:3+2'").selection,
        Selection::Available
    );
    let request = fixture::<Hktab4>(b"HKTAB:4:4+1+S'");
    assert_eq!((request.selection, request.class), (Selection::Active, 'S'));
    let request = fixture::<Hktab5>(b"HKTAB:4:5+2+B'");
    assert_eq!(
        (request.selection, request.class),
        (Selection::Available, 'B')
    );
}

/// Checks the invariant bank-parameter prefix in every version.
#[test]
fn inventory_parameters() {
    for header in [
        fixture::<Hitabs1>(b"HITABS:7:1:2+123+3+4'").header,
        fixture::<Hitabs2>(b"HITABS:7:2:2+123+3+4'").header,
        fixture::<Hitabs3>(b"HITABS:7:3:2+123+3+4'").header,
        fixture::<Hitabs4>(b"HITABS:7:4:2+123+3+4'").header,
        fixture::<Hitabs5>(b"HITABS:7:5:2+123+3+4'").header,
    ] {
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
    let list = fixture::<Hitab1>(b"HITAB:5:1:4+2+L:1:::LIST:5:20240229:20240101+G:2:CARD:2'");
    assert_eq!((list.usage, list.entries.len()), (2, 2));
    fixture::<Hitab2>(b"HITAB:5:2:4+2+G:2:CARD:2:1'");
    fixture::<Hitab3>(b"HITAB:5:3:4+2+S:3'");
    fixture::<Hitab4>(b"HITAB:5:4:4+2+A:1'");
    fixture::<Hitab5>(b"HITAB:5:5:4+2+B:1:975'");
    assert!(fixture::<Hitab5>(b"HITAB:5:5:4+2'").entries.is_empty());
    let full = format!("HITAB:5:4:4+0{}'", "+S:1".repeat(99));
    assert_eq!(fixture::<Hitab4>(full.as_bytes()).entries.len(), 99);
}

/// Verifies flattened account boundaries and the mobile number alternatives.
#[test]
fn sparse_accounts_and_dates() {
    let generator =
        fixture::<Hitab2>(b"HITAB:5:2:4+1+G:1:CARD:01:2:123::280:10020030:20240101:20241231'");
    assert_eq!(
        generator.entries[0].ordering_account[0]
            .as_ref()
            .expect("ordering account")
            .reveal(),
        "123"
    );
    assert_eq!(
        generator.entries[0]
            .valid_until
            .expect("card expiry")
            .to_string(),
        "2024-12-31"
    );
    for (entries, masked, phone) in [
        (fixture::<Hitab2>(b"HITAB:5:2:4+0+M:1:::::::::::Desk:DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'").entries, false, false),
        (fixture::<Hitab3>(b"HITAB:5:3:4+0+M:1:::::::::::Desk:***12:DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'").entries, true, false),
        (fixture::<Hitab4>(b"HITAB:5:4:4+0+M:1:::::::::::Desk::?+44123:DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'").entries, false, true),
        (fixture::<Hitab5>(b"HITAB:5:5:4+0+M:1::::::::::::Desk:***12::DE02120300000000202051:BYLADEM1001:::::23:20221231:20200101'").entries, true, false),
    ] {
        let entry = &entries[0];
        assert_eq!(entry.masked_phone.is_some(), masked);
        assert_eq!(entry.phone.is_some(), phone);
        assert_eq!(entry.free_tans, Some(23));
        assert_eq!(entry.activated.expect("activation").to_string(), "2020-01-01");
        assert_eq!(entry.sms_account.as_ref().expect("billing account").bic.as_ref().expect("BIC").reveal(), "BYLADEM1001");
    }
}

/// Checks the shared PIN/TAN and Secoder reader layouts.
#[test]
fn reader_segments() {
    let generator = fixture::<Hkhsi1>(b"HKHSI:7:1+G+private?+id+N'");
    assert!(!format!("{generator:?}").contains("private"));
    let Hkhsi1::Generator {
        reader_id: Some(id),
        confirmation: Some(false),
    } = generator
    else {
        panic!("expected HHD")
    };
    assert_eq!(id.reveal(), "private+id");
    assert!(matches!(
        fixture::<Hkhsi1>(b"HKHSI:7:1+S++J'"),
        Hkhsi1::Secoder {
            confirmation: Some(true)
        }
    ));
    let empty = fixture::<Hihsi1>(b"HIHSI:7:1:3'");
    assert!(matches!(
        empty,
        Hihsi1 {
            reader_id: None,
            manufacturer: None,
            device_class: None,
            model: None,
            firmware: None,
        }
    ));
    let device = fixture::<Hihsi1>(b"HIHSI:7:1:3++M\xfcller++M?:2+1.4'");
    assert!(device.reader_id.is_none() && device.device_class.is_none());
    assert_eq!(
        device.manufacturer.expect("manufacturer").reveal(),
        "M\u{fc}ller"
    );
    assert_eq!(device.model.expect("model").reveal(), "M:2");
    assert_eq!(device.firmware.expect("firmware").reveal(), "1.4");
    let params = fixture::<Hihsis1>(b"HIHSIS:7:1:3+999+3+4+N:J'");
    assert_eq!(params.header.max_orders(), 999);
    assert!(!params.reader_id_required && params.confirmation_required);
}

/// Requires both decoders to reject a malformed body under its proper header.
fn reject<T: SegmentPayload + DeserializeOwned>(bytes: &[u8]) {
    let parsed = parse_message(bytes).expect("wire syntax valid");
    assert!(
        parsed[0].decode_as::<T>().is_err(),
        "legacy accepted invalid body: {bytes:?}"
    );
    assert!(
        parsed[0].decode_serde_as::<T>().is_err(),
        "serde accepted invalid body: {bytes:?}"
    );
}

/// Verifies that only the header, not the body, prevents checked decoding.
fn reject_header<T: SegmentPayload + DeserializeOwned>(bytes: &[u8]) {
    let parsed = parse_message(bytes).expect("wire syntax valid");
    from_body::<T>(&parsed[0]).expect("valid body independent of header");
    assert!(
        parsed[0].decode_as::<T>().is_err(),
        "legacy accepted invalid header: {bytes:?}"
    );
    assert!(
        parsed[0].decode_serde_as::<T>().is_err(),
        "serde accepted invalid header: {bytes:?}"
    );
}

/// Rejects wrong identities, versions and direction-specific references.
#[test]
fn malformed_media_headers() {
    reject_header::<Hktab1>(b"HKTAB:1:2+0'");
    reject_header::<Hktab1>(b"HKHSI:1:1+0'");
    reject_header::<Hktab5>(b"HKTAB:1:6+0+A'");
    reject_header::<Hktab1>(b"HKTAB:1:1:2+0'");
    reject_header::<Hitab5>(b"HITAB:1:5+0'");
    reject_header::<Hitabs5>(b"HITABS:1:5+1+0+0'");
    reject_header::<Hkhsi1>(b"HKHSI:1:2+G'");
}

/// Rejects invalid scalar shapes, domains and nested field conditions.
#[test]
fn malformed_media_segments() {
    reject::<Hktab1>(b"HKTAB:1:1+1'");
    reject::<Hktab3>(b"HKTAB:1:3+3'");
    reject::<Hktab2>(b"HKTAB:1:2+2+A'");
    reject::<Hktab4>(b"HKTAB:1:4+1'");
    reject::<Hktab4>(b"HKTAB:1:4+1+B'");
    reject::<Hktab5>(b"HKTAB:1:5+1+@1@B'");
    reject::<Hitabs2>(b"HITABS:1:2:2+1+0'");
    reject::<Hitabs1>(b"HITABS:1:1:2+1000+0+0'");
    reject::<Hitabs3>(b"HITABS:1:3:2+1+4+1'");
    reject::<Hitabs4>(b"HITABS:1:4:2+1+1+5'");
    reject::<Hitabs5>(b"HITABS:1:5:2+1:2+0+0'");
    reject::<Hitabs5>(b"HITABS:1:5:2+1+0+0+1'");
    reject::<Hitab1>(b"HITAB:1:1:2+3'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+G:1'");
    reject::<Hitab2>(b"HITAB:1:2:2+0+S:1'");
    reject::<Hitab3>(b"HITAB:1:3:2+0+M:1'");
    reject::<Hitab3>(b"HITAB:1:3:2+0+M:1:::::::::::Desk'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+M:1::::::::::::Desk'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+G:1:CARD:1:@0@'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+L:1:::L:5:20240101:20240102:x'");
    reject::<Hitab4>(b"HITAB:1:4:2+0+S:5'");
    reject::<Hitab4>(b"HITAB:1:4:2+0+B:1:999'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+B:1'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+B:1:999'");
    reject::<Hitab5>(b"HITAB:1:5:2+0+S:1:975'");
    reject::<Hitab1>(b"HITAB:1:1:2+0+L:1:::N:5:20230229'");
    let over = format!("HITAB:5:4:4+0{}'", "+S:1".repeat(100));
    reject::<Hitab4>(over.as_bytes());
}

/// Rejects invalid reader classes, attributes and BPD requirements.
#[test]
fn malformed_reader_segments() {
    reject::<Hkhsi1>(b"HKHSI:1:1+M'");
    reject::<Hkhsi1>(b"HKHSI:1:1+S+private'");
    reject::<Hkhsi1>(b"HKHSI:1:1+G++Y'");
    reject::<Hkhsi1>(b"HKHSI:1:1+G+1234567890123456789012345678901'");
    reject::<Hkhsi1>(b"HKHSI:1:1+G+@0@'");
    reject::<Hihsi1>(b"HIHSI:2:1:1++A:B'");
    reject::<Hihsi1>(b"HIHSI:2:1:1++++++extra'");
    reject::<Hihsis1>(b"HIHSIS:2:1:1+1+4+1+N:J'");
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
    assert!(to_body(&request).is_err());
    let mut out = b"prefix".to_vec();
    assert!(
        Segment::new(2, request)
            .write_to(&mut MessageWriter::new(&mut out))
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
