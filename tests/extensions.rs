//! Header policy and timestamp precision shared by extension payloads.

use finster::{
    extensions::{
        Expiry,
        vop::{Hkvoo1, parameters::Hivpas1, result::Hivpp1},
    },
    parse_message,
    segments::DecodeError,
    wire::writer::MessageWriter,
};

/// Unlike directional layouts, extension headers admit a referenced request
/// and an unreferenced response. The transmitted ID and version still matter.
#[test]
fn extension_references_do_not_select_the_layout() {
    let segments = parse_message(b"HKVOO:2:1:1'HIVPAS:3:1+9+1+2'HIVPAS:4:2+9+1+2'")
        .expect("valid message framing");
    segments[0]
        .decode_as::<Hkvoo1>()
        .expect("referenced request");
    segments[1]
        .decode_as::<Hivpas1>()
        .expect("unreferenced response");
    for wrong in [&segments[0], &segments[2]] {
        assert!(matches!(
            wrong.decode_as::<Hivpas1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// A nonrepresentable expiry must not truncate the time or append a partial reply.
#[test]
fn fractional_expiry_leaves_the_message_unchanged() {
    let payload = Hivpp1 {
        vop_id: Some(vec![1]),
        expiry: Some(Expiry {
            date: "2028-02-29".parse().expect("fixture date"),
            time: Some("12:23:34.1".parse().expect("fixture time")),
        }),
        ..Default::default()
    };
    let prefix = b"HKVOO:1:1'";
    let mut output = prefix.to_vec();
    assert!(
        MessageWriter::new(&mut output)
            .write_payload(2, Some(1), &payload)
            .is_err()
    );
    assert_eq!(output, prefix);
}
