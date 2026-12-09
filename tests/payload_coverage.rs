//! Checks recognized wire identities against the public concrete payload types.

use std::{any::type_name, collections::BTreeSet};

use finster::segments::{SegmentPayload, hi, hk, hn};

/// Registers a payload and checks its canonical path and wire identity.
fn register<T: SegmentPayload>(
    pairs: &mut BTreeSet<(&'static str, u16)>,
    module: &str,
    name: &str,
) {
    assert_eq!(
        type_name::<T>(),
        format!("finster::segments::{module}::{name}")
    );
    assert!(name.to_ascii_lowercase().starts_with(module));
    assert_eq!(
        format!("{}{}", T::TYPE, T::VERSION),
        name.to_ascii_uppercase()
    );
    assert!(
        pairs.insert((T::TYPE, T::VERSION)),
        "duplicate payload: {name}"
    );
}

/// Requires exactly one correctly named public payload per recognized pair.
#[test]
fn recognized_layouts_have_versioned_segment_payloads() {
    let mut pairs = BTreeSet::new();
    macro_rules! payloads {
        ($($module:ident => { $($name:ident)+ })+) => {{
            $($(register::<$module::$name>(&mut pairs, stringify!($module), stringify!($name));)+)+
        }};
    }
    include!("payload_coverage/payload_names.rs");

    let expected: BTreeSet<_> = include_str!("../spec/segment-coverage.tsv")
        .lines()
        .skip(1)
        .filter_map(|row| {
            let mut fields = row.split('\t');
            let id = fields.next()?;
            let version = fields.next()?;
            (fields.next()? == "recognized")
                .then(|| (id, version.parse().expect("numeric version")))
        })
        .collect();
    assert!(
        expected == pairs,
        "missing: {:?}; unexpected: {:?}",
        expected.difference(&pairs).collect::<Vec<_>>(),
        pairs.difference(&expected).collect::<Vec<_>>(),
    );
    assert_eq!(pairs.len(), 715);
}
