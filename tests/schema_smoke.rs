//! Round-trips synthetic structural examples for every generated business table.

use std::collections::{BTreeMap, BTreeSet};

use finster::{
    parse_message,
    schema::{Error, layouts},
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Writes one concrete table with the caller's numbering.
type Encoder<T> = fn(&T, &mut MessageWriter<'_>, u16, Option<u16>) -> Result<(), WriteError>;

/// Validates the concrete decoder and writer against one fixture's exact bytes.
fn check<T: SegmentPayload<DecodeError = Error>>(
    segment: &ParsedSegment,
    wire: &str,
    encode: Encoder<T>,
) {
    let body = segment.decode_as::<T>().expect("valid fixture body");
    let mut bytes = Vec::new();
    let mut out = MessageWriter::new(&mut bytes);
    let wrong = segment.reference().is_none().then_some(1);
    assert!(encode(&body, &mut out, segment.seg_num(), wrong).is_err());
    encode(&body, &mut out, segment.seg_num(), segment.reference()).expect("valid layout");
    assert_eq!(bytes, wire.as_bytes(), "{} v{}", T::TYPE, T::VERSION);

    let tail = wire.find(['+', '\'']).expect("segment terminator");
    let wrong_header = format!(
        "{}:{}:{}{}{}",
        T::TYPE,
        segment.seg_num(),
        T::VERSION,
        if wrong.is_some() { ":1" } else { "" },
        &wire[tail..]
    );
    let message = parse_message(wrong_header.as_bytes()).expect("valid header framing");
    assert!(
        message[0].decode_as::<T>().is_err(),
        "{} v{}",
        T::TYPE,
        T::VERSION
    );
}

/// Indexes generic fixture checks without erasing any production payloads.
macro_rules! smoke_layouts {
    ($($name:ident,)*) => {
        BTreeMap::from([$(
            ((layouts::$name::TYPE, layouts::$name::VERSION),
             (|s, w| check(s, w, layouts::$name::encode)) as fn(&ParsedSegment, &str))
        ),*])
    };
}

/// Checks that every compiled table has at least one canonical fixture.
#[test]
fn round_trip_schema_layouts() {
    let checks = include!("../tools/schema/smoke_layouts.rs");
    for unresolved in [
        ("HIAUPS", 1),
        ("HIPOF", 2),
        ("HIUTA", 1),
        ("HIUTA", 2),
        ("HIWSO", 4),
        ("HIWSO", 5),
        ("HKPOF", 2),
        ("HKWOA", 4),
        ("HICANS", 1),
    ] {
        assert!(!checks.contains_key(&unresolved), "{unresolved:?}");
    }
    let mut seen = BTreeSet::new();
    for wire in include_str!("../tools/schema/smoke.txt")
        .lines()
        .filter(|w| !w.starts_with('#'))
    {
        let message = parse_message(wire.as_bytes()).expect("fixture framing");
        let [segment] = message.as_slice() else {
            panic!("expected one segment");
        };
        let key = (segment.seg_type(), segment.version());
        checks.get(&key).expect("known fixture layout")(segment, wire);
        seen.insert((key.0.to_owned(), key.1));
    }
    assert_eq!(seen.len(), checks.len(), "not every layout has a fixture");
}
