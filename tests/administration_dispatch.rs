//! Version dispatch and common-header binding for typed administration.

use finster::{
    administration::{Body, try_decode},
    parse_message,
};

#[test]
fn dispatches_and_writes_a_sequence_with_distinct_request_references() {
    let input = b"HIRMG:2:2+0010::OK'HISYN:3:4:5+new'HIRMS:4:2:5+0020::OK'HNHBS:5:1+3'";
    let mut output = Vec::new();
    let raw = parse_message(input).expect("wire grammar");
    for seg in &raw {
        let body = try_decode(seg).expect("valid body").expect("supported");
        body.encode(&mut output, seg.seg_num(), seg.reference())
            .expect("encode");
    }
    assert_eq!(output, input);
    let body = try_decode(&raw[1]).expect("valid").expect("supported");
    assert!(matches!(body, Body::Synchronization(_)));
    assert!(body.encode(&mut output, 3, Some(4)).is_err());
    assert_eq!(output, input);
}

#[test]
fn distinguishes_unknown_versions_from_malformed_supported_bodies() {
    let raw = parse_message(b"HIRMS:2:1'XYZ:3:2'HIRMS:4:2'").expect("common headers");
    for segment in &raw[..2] {
        assert_eq!(try_decode(segment).expect("unknown layout"), None);
    }
    assert!(try_decode(&raw[2]).is_err());
}
