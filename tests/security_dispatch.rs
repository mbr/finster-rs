//! Checks security-family dispatch on received segments, before profile negotiation.

use finster::{
    parse_message,
    security::{
        Body,
        secoder::{self, Secoder},
        try_decode,
    },
    wire::writer::MessageWriter,
};

#[test]
fn distinguishes_future_versions_from_corrupt_credentials() {
    let input =
        b"HNSHA:7:2+R++@3@pin'HNSHA:7:3+R++@3@pin'HIPINS:2:1:1+3+1+0+::6'HIPINS:2:2:1+3+1+0+::6'";
    let segments = parse_message(input).expect("valid FinTS framing");
    assert!(try_decode(&segments[0]).is_err());
    assert!(matches!(try_decode(&segments[1]), Ok(None)));
    assert!(matches!(try_decode(&segments[2]), Ok(Some(Body::Pins(_)))));
    assert!(matches!(try_decode(&segments[3]), Ok(None)));
}

#[test]
fn leaves_profile_dependent_reader_policy_to_the_caller() {
    for (input, allowed) in [
        (b"HIHSIS:4:1:2+1+1+0+N:J'", false),
        (b"HIHSIS:4:1:2+1+1+0+N:N'", true),
    ] {
        let segments = parse_message(input).expect("valid FinTS framing");
        assert!(matches!(try_decode(&segments[0]), Ok(Some(Body::Media(_)))));
        let body = secoder::decode(&segments[0]).expect("shared reader layout");
        let Secoder::Reader(reader) = &body else {
            panic!("expected reader parameters")
        };
        assert_eq!(secoder::validate_reader(reader).is_ok(), allowed);
        let mut bytes = Vec::new();
        body.write(&mut MessageWriter::new(&mut bytes), 4, Some(2))
            .expect("wire layout");
        assert_eq!(bytes, input);
    }
}
