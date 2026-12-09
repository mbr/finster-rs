//! Checks concrete security decoding before profile negotiation.

use finster::{
    parse_message,
    security::{envelope::Hnsha2, media::Hihsis1, pins::Hipins1, secoder},
    segments::{DecodeError, SegmentPayload},
    wire::writer::MessageWriter,
};

#[test]
fn distinguishes_future_versions_from_corrupt_credentials() {
    let input =
        b"HNSHA:7:2+R++@3@pin'HNSHA:7:3+R++@3@pin'HIPINS:2:1:1+3+1+0+::6'HIPINS:2:2:1+3+1+0+::6'";
    let segments = parse_message(input).expect("valid FinTS framing");
    assert!(matches!(
        segments[0].decode_as::<Hnsha2>(),
        Err(DecodeError::Payload(_))
    ));
    assert!(matches!(
        segments[1].decode_as::<Hnsha2>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    segments[2]
        .decode_as::<Hipins1>()
        .expect("valid PIN parameters");
    assert!(matches!(
        segments[3].decode_as::<Hipins1>(),
        Err(DecodeError::WrongLayout { .. })
    ));
}

#[test]
fn leaves_profile_dependent_reader_policy_to_the_caller() {
    for (input, allowed) in [
        (b"HIHSIS:4:1:2+1+1+0+N:J'", false),
        (b"HIHSIS:4:1:2+1+1+0+N:N'", true),
    ] {
        let segments = parse_message(input).expect("valid FinTS framing");
        let reader = segments[0]
            .decode_as::<Hihsis1>()
            .expect("shared reader layout");
        assert_eq!(secoder::validate_reader(&reader).is_ok(), allowed);
        let mut bytes = Vec::new();
        let mut message = MessageWriter::new(&mut bytes);
        let mut segment = message
            .segment_with_reference(Hihsis1::TYPE, 4, Hihsis1::VERSION, 2)
            .expect("reply header");
        reader.write(&mut segment).expect("wire layout");
        drop(segment);
        assert_eq!(bytes, input);
    }
}
