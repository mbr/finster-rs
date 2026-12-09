//! Concrete administrative responses retain their request references.

use finster::{
    administration::{
        envelope::{Hisyn4, Hnhbs1},
        feedback::{Hirmg2, Hirms2},
    },
    parse_message,
    segments::{DecodeError, Segment},
    wire::writer::MessageWriter,
};

#[test]
fn writes_a_sequence_with_distinct_request_references() {
    let input = b"HIRMG:2:2+0010::OK'HISYN:3:4:5+new'HIRMS:4:2:5+0020::OK'HNHBS:5:1+3'";
    let raw = parse_message(input).expect("wire grammar");
    let mut output = Vec::new();
    let mut writer = MessageWriter::new(&mut output);
    raw[0]
        .decode_as::<Hirmg2>()
        .expect("message feedback")
        .encode(&mut writer, 2)
        .expect("encode");
    let sync = raw[1].decode_as::<Hisyn4>().expect("synchronization");
    sync.write_to(&mut writer).expect("referenced sync");
    raw[2]
        .decode_as::<Hirms2>()
        .expect("segment feedback")
        .encode(&mut writer, 4)
        .expect("encode");
    Segment::new(5, raw[3].decode_as::<Hnhbs1>().expect("trailer"))
        .write_to(&mut writer)
        .expect("encode");
    assert_eq!(output, input);
}

#[test]
fn distinguishes_wrong_layouts_from_malformed_supported_bodies() {
    let raw = parse_message(b"HIRMS:2:1'XYZ:3:2'HIRMS:4:2'").expect("common headers");
    for segment in &raw[..2] {
        assert!(matches!(
            segment.decode_as::<Hirms2>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
    assert!(matches!(
        raw[2].decode_as::<Hirms2>(),
        Err(DecodeError::Payload(_))
    ));
}
