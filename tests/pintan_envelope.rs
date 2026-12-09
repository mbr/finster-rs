//! Outbound envelope vectors from FinTS 3.0 PIN/TAN B.9 and F.2.2.

use finster::{
    field::security::envelope::fields::KeyType,
    parse_message,
    segments::{
        Segment, SegmentPayload,
        hn::{Hnsha2, Hnshk4, Hnvsd1, Hnvsk3},
    },
    wire::writer::{MessageWriter, WriteError},
};
use jiff::civil::date;
use sec::Secret;

/// Encodes one complete segment.
fn wire<T: SegmentPayload>(value: &Segment<T>) -> Result<Vec<u8>, WriteError> {
    let mut out = vec![];
    value.write_to(&mut MessageWriter::new(&mut out))?;
    Ok(out)
}

/// Supplies the inputs of the F.2.2 customer initialization example.
fn header() -> Segment<Hnvsk3> {
    Hnvsk3::pin_tan(
        "10020030",
        "12345",
        "2",
        date(2002, 6, 10).at(10, 20, 44, 123),
    )
}

#[test]
fn header_matches_customer_example() {
    let mut value = header();
    let expected = b"HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'";
    assert_eq!(wire(&value).expect("one step"), expected);
    value.inner.profile.version = 2;
    let mut two_step = expected.to_vec();
    two_step[b"HNVSK:998:3+PIN:".len()] = b'2';
    assert_eq!(wire(&value).expect("two step"), two_step);
}

#[test]
fn rejects_inconsistent_security_fields() {
    let mutations: &[fn(&mut Hnvsk3)] = &[
        |h| h.profile.version = 3,
        |h| h.function = "999".into(),
        |h| h.role = "3".into(),
        |h| h.identification.cid = Some(Secret::new(vec![7])),
        |h| h.timestamp.kind = 6,
        |h| h.key_name.key_type = KeyType::Signature,
    ];
    for mutate in mutations {
        let mut h = header();
        mutate(&mut h.inner);
        let mut out = vec![];
        assert!(h.write_to(&mut MessageWriter::new(&mut out)).is_err());
        assert!(out.is_empty());
    }
}

#[test]
fn container_carries_unescaped_inner_wire_bytes() {
    let payload = b"HKABC:2:1+@6@\xff\0'?:+'";
    let value = Hnvsd1::new(999, payload.to_vec());
    let bytes = wire(&value).expect("container");
    assert_eq!(bytes, b"HNVSD:999:1+@20@HKABC:2:1+@6@\xff\0'?:+''");
    let parsed = parse_message(&bytes).expect("wire framing");
    assert!(parsed[0].is_binary(0, 0));
    assert_eq!(
        parsed[0]
            .decode_as::<Hnvsd1>()
            .expect("container")
            .data
            .reveal(),
        payload
    );
    assert_eq!(
        format!("{value:?}"),
        format!("{:?}", Hnvsd1::new(999, b"other".to_vec()))
    );
}

/// Writes both envelope levels using the public request constructors.
#[test]
fn signed_segments_survive_the_binary_container() {
    let when = date(2024, 3, 1).at(12, 0, 0, 0);
    let signing = Hnshk4::one_step(2, "SECREF", 1, "12345678", "user", "0", when);
    let mut inner = wire(&signing).expect("signature header");
    Hnsha2::pin_only(3, "SECREF", "private-pin")
        .write_to(&mut MessageWriter::new(&mut inner))
        .expect("signature trailer");
    let data = Hnvsd1::new(999, inner);
    assert!(!format!("{data:?}").contains("private-pin"));
    let mut outer =
        wire(&Hnvsk3::pin_tan("12345678", "user", "0", when)).expect("encryption header");
    data.write_to(&mut MessageWriter::new(&mut outer))
        .expect("binary container");
    let parsed = parse_message(&outer).expect("outer segments");
    assert_eq!(parsed.len(), 2);
    assert_eq!((parsed[0].seg_type(), parsed[0].seg_num()), ("HNVSK", 998));
    assert!(parsed[0].is_binary(5, 3));
    assert_eq!(parsed[0].de(5, 3), Some([0; 8].as_slice()));
    assert_eq!((parsed[1].seg_type(), parsed[1].seg_num()), ("HNVSD", 999));
    assert!(parsed[1].is_binary(0, 0));
    let container = parsed[1].decode_as::<Hnvsd1>().expect("binary container");
    let signed = parse_message(container.data.reveal()).expect("inner segments");
    assert_eq!(signed.len(), 2);
    assert_eq!((signed[0].seg_type(), signed[0].seg_num()), ("HNSHK", 2));
    assert_eq!((signed[1].seg_type(), signed[1].seg_num()), ("HNSHA", 3));
    let header = signed[0].decode_as::<Hnshk4>().expect("signature header");
    let trailer = signed[1].decode_as::<Hnsha2>().expect("signature trailer");
    assert_eq!(trailer.control_reference, header.control_reference);
    assert_eq!(signed[1].de(2, 0), Some(b"private-pin".as_slice()));
}

#[test]
fn rejects_empty_data_and_incorrect_envelope_numbers() {
    let mut h = header();
    h.seg_num = 2;
    let mut out = b"previous'".to_vec();
    let mut msg = MessageWriter::new(&mut out);
    assert_eq!(h.write_to(&mut msg), Err(WriteError::InvalidHeader));
    assert_eq!(
        Hnvsd1::new(998, b"HKABC:2:1'".to_vec()).write_to(&mut msg),
        Err(WriteError::InvalidHeader)
    );
    assert!(Hnvsd1::new(999, vec![]).write_to(&mut msg).is_err());
    assert_eq!(out, b"previous'");
}
