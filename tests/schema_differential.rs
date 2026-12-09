//! Cross-checks generated Serde layouts against the independent legacy paths.

use finster::{
    parse_message,
    schema::{Error, layouts},
    segments::SegmentPayload,
    serde::{de::from_body, ser::to_body},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};
use serde::{Serialize, de::DeserializeOwned};

/// Parses the framing without invoking either layout decoder.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid framing")
        .try_into()
        .expect("one segment");
    segment
}

/// Writes a legacy segment with explicit numbering and reference.
type Encoder<T> = fn(&T, &mut MessageWriter<'_>, u16, Option<u16>) -> Result<(), WriteError>;

/// Checks each decoder's result with the opposite encoder against the fixture.
fn compare<T>(s: &ParsedSegment, wire: &[u8], encode: Encoder<T>)
where
    T: SegmentPayload<DecodeError = Error> + Serialize + DeserializeOwned,
{
    let context = || format!("{} v{}", T::TYPE, T::VERSION);
    let legacy = s
        .decode_as::<T>()
        .unwrap_or_else(|e| panic!("{} legacy: {e:?}", context()));
    let derived = s
        .decode_serde_as::<T>()
        .unwrap_or_else(|e| panic!("{} serde: {e:?}", context()));
    let mut bytes = Vec::new();
    encode(
        &derived,
        &mut MessageWriter::new(&mut bytes),
        s.seg_num(),
        s.reference(),
    )
    .unwrap_or_else(|e| panic!("{} legacy: {e}", context()));
    assert!(bytes == wire, "legacy bytes: {}", context());

    let start = wire
        .iter()
        .position(|b| matches!(b, b'+' | b'\''))
        .expect("body or terminator");
    let wrong = format!(
        "{}:{}:{}{}",
        T::TYPE,
        s.seg_num(),
        T::VERSION,
        if s.reference().is_some() { "" } else { ":1" },
    );
    let bad_header = parsed(&[wrong.as_bytes(), &wire[start..]].concat());
    assert!(
        bad_header.decode_as::<T>().is_err(),
        "legacy reference: {}",
        context()
    );
    assert!(
        bad_header.decode_serde_as::<T>().is_err(),
        "serde reference: {}",
        context()
    );

    let expected = &wire[start..wire.len() - 1];
    let body = to_body(&legacy).unwrap_or_else(|e| panic!("{} serde: {e}", context()));
    assert!(body == expected, "serde bytes: {}", context());
}

/// Checks non-ASCII text, binary delimiter bytes, and multiline text.
#[test]
fn cross_checks_wire_notation() {
    let transfer = b"HKIPE:7:1+::::028:++\xe4?+?@+@6@@+:'\x00\xff'";
    compare(&parsed(transfer), transfer, layouts::Hkipe1::encode);
    let statement = b"HIEKA:4:3:2+1+20240229+@1@'+line\r\nline'";
    compare(&parsed(statement), statement, layouts::Hieka3::encode);
}

/// Requires rejection by both layout decoders, not the framing parser.
fn rejects<T: SegmentPayload<DecodeError = Error> + DeserializeOwned>(wire: &[u8]) {
    let segment = parsed(wire);
    assert!(segment.decode_as::<T>().is_err(), "legacy {}", T::TYPE);
    assert!(from_body::<T>(&segment).is_err(), "serde {}", T::TYPE);
}

/// Checks invalid scalar domains, binary notation, and excess positional slots.
#[test]
fn rejects_malformed_bodies() {
    rejects::<layouts::Hiszt1>(b"HISZT:3:1+20250131:125960+MEZ'");
    rejects::<layouts::Hkipe1>(b"HKIPE:1:1+::::028:+0.01:EUR+descriptor+@0@'");
    rejects::<layouts::Hkipe1>(b"HKIPE:1:1+::::028:++descriptor+text'");
    rejects::<layouts::Hiipe1>(b"HIIPE:2:1:1+ID+2'");
    rejects::<layouts::Hkfrd2>(b"HKFRD:3:2+++2001+++++++++'");
}

/// Rejects a typed repetition that cannot fit the layout on either write path.
#[test]
fn rejects_overfull_years() {
    let years = layouts::Hkfrd2 {
        kreditinstitutskennung: None,
        konto_depotnummer: None,
        jahr_der_gueltigkeit: vec![2024; 10],
    };
    assert!(
        years
            .encode(&mut MessageWriter::new(&mut Vec::new()), 1, None)
            .is_err()
    );
    assert!(to_body(&years).is_err());
}
