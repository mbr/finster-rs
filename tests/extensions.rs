//! Tests the common framing and parameter rules at the public codec boundary.

use finster::{
    extensions::{Extension, decode, vop::parameters::Hivpas},
    parse_message,
};

/// Routes known segments without claiming unrelated FinTS traffic.
#[test]
fn dispatches_extensions_without_losing_header_context() {
    let segments =
        parse_message(b"HNSHK:2:4'HIVPAS:5:1:3+999+3+4'HKVOO:6:2'").expect("valid FinTS framing");
    assert!(matches!(Extension::decode(&segments[0]), Ok(None)));
    assert!(matches!(
        Extension::decode(&segments[1]),
        Ok(Some(Extension::Hivpas(_)))
    ));
    assert_eq!(segments[1].reference(), Some(3));
    assert!(matches!(Extension::decode(&segments[2]), Ok(None)));
}

/// Rejects invalid framing, cardinality, repertoire, encodings and ranges.
#[test]
fn rejects_malformed_parameters_and_wrong_schemas() {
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
        b"HIVPAS:5:1:3+12+1+4",
        b"HIPUAS:5:1:3+12+1+4'",
        b"HIVPAS:5:1:3+12+1+4'HKVOO:6:1'",
        b"",
    ] {
        assert!(decode::<Hivpas>(input).is_err(), "accepted {input:?}");
    }
}
