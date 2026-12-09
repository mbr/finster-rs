//! Tests the common framing and parameter rules at the public codec boundary.

use finster::{
    extensions::vop::{Hivoo1, parameters::Hivpas1},
    parse_message,
    segments::{DecodeError, SegmentPayload},
    wire::writer::MessageWriter,
};

#[path = "extensions/fixture.rs"]
mod fixture;

/// Checks the requested header without losing message context.
#[test]
fn decodes_matching_header_in_message() {
    let segments = parse_message(b"HIPUAS:2:1+999+3+4'HIVPAS:5:1:3+999+3+4'HIVPAS:6:2+999+3+4'")
        .expect("valid FinTS framing");
    segments[1]
        .decode_as::<Hivpas1>()
        .expect("valid parameters");
    assert_eq!(segments[1].reference(), Some(3));
    for wrong in [&segments[0], &segments[2]] {
        assert!(matches!(
            wrong.decode_as::<Hivpas1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// Preserves distinct wire types even when their bytes are identical.
#[test]
fn vop_payload_retains_binary_and_escaped_text() {
    let input = b"HIVOO:2:1:1+@3@+:@+?+?:?@'";
    let body = fixture::parsed(input)
        .decode_as::<Hivoo1>()
        .expect("valid opt-out");
    assert_eq!(body.vop_id, b"+:@");
    assert_eq!(body.disclosure.as_deref(), Some("+:@"));
    let mut output = Vec::new();
    let mut writer = MessageWriter::new(&mut output);
    body.write(
        &mut writer
            .segment_with_reference(Hivoo1::TYPE, 2, Hivoo1::VERSION, 1)
            .expect("valid header"),
    )
    .expect("valid payload");
    assert_eq!(output, input);
}

/// Rejects invalid field cardinality, repertoire, encodings and ranges.
#[test]
fn rejects_malformed_parameters() {
    for input in [
        b"HIVPAS:5:1:3+01+0+0'".as_slice(),
        b"HIVPAS:5:1:3+1000+0+0'",
        b"HIVPAS:5:1:3+12+4+1'",
        b"HIVPAS:5:1:3+12+1+5'",
        b"HIVPAS:5:1:3+12+1'",
        b"HIVPAS:5:1:3+12:3+1+4'",
        b"HIVPAS:5:1:3+@2@12+1+4'",
        b"HIVPAS:5:1:3+12+1+4+'",
        b"HIVPAS:5:1:3+12+1+4 '",
    ] {
        assert!(
            matches!(
                fixture::parsed(input).decode_as::<Hivpas1>(),
                Err(DecodeError::Payload(_))
            ),
            "accepted {input:?}"
        );
    }
}
