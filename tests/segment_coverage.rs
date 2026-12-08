//! Checks recognition by the compiled public dispatcher, not codec conformance.
//!
//! A typed result or `Error::Payload` means an exact-version codec was reached.
//! An unknown result is `known-unimplemented` for a declared format or alias,
//! and `source-only` for an inventory reference without a local definition.
//! References with version `?` cannot be probed and are always `source-only`.
//! Qualifying rules do not introduce new pairs. All pages are physical PDF pages.
//!
//! Run `cargo test --offline --test segment_coverage -- --nocapture` for totals.
//! To refresh the report after reviewing inventory or dispatch changes, run
//! `cargo test --offline --test segment_coverage refresh -- --ignored`, then
//! inspect the diff. The ordinary test never writes to the repository.

use std::{collections::BTreeMap, fmt::Write as _, fs};

use finster::typed::{Body, Error, parse_message};

const INVENTORY: &str = include_str!("../spec/segment-inventory.tsv");
const SNAPSHOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/spec/segment-coverage.tsv");

/// Returns whether a header-only probe reached a codec, not whether it was valid.
fn recognized(id: &str, version: u16) -> bool {
    let input = format!("{id}:1:{version}'");
    match parse_message(input.as_bytes()) {
        Ok(segments) => {
            let [segment] = segments.as_slice() else {
                panic!("expected one segment for {id}:{version}");
            };
            assert_eq!(
                (segment.header.id.as_str(), segment.header.version),
                (id, version)
            );
            !matches!(segment.body, Body::Unknown(_))
        }
        Err(Error::Payload { header, .. }) => {
            assert_eq!((header.id.as_str(), header.version), (id, version));
            true
        }
        Err(Error::Wire(error)) => panic!("invalid probe for {id}:{version}: {error}"),
    }
}

/// Creates a compact row per inventory key, retaining multiple declaration pages.
fn report() -> String {
    let mut pairs = BTreeMap::<(&str, Option<u16>), (&str, Vec<String>)>::new();
    let mut lines = INVENTORY.lines();
    assert_eq!(
        lines.next(),
        Some("segment_id\tversion\tstatus\tpdf\tpage\tnote")
    );
    for line in lines {
        let fields: Vec<_> = line.splitn(6, '\t').collect();
        let [id, version, kind, pdf, page, _note] = fields[..] else {
            panic!("invalid inventory row: {line}");
        };
        match kind {
            "delegation" | "profile-rule" | "usage-rule" => continue,
            "alias" | "definition" | "reference-only" => (),
            _ => panic!("unknown inventory status: {kind}"),
        }
        let version = (version != "?").then(|| version.parse().expect("numeric segment version"));
        let (source, pages) = pairs
            .entry((id, version))
            .or_insert_with(|| (kind, Vec::new()));
        assert_eq!(*source, kind, "conflicting provenance: {line}");
        pages.push(format!("{pdf}#page={page}"));
    }

    let mut report = String::from("segment_id\tversion\tcoverage\tinventory_status\tpdf_pages\n");
    let mut totals = BTreeMap::new();
    for ((id, version), (source, pages)) in pairs {
        let status = if version.is_some_and(|v| recognized(id, v)) {
            "recognized"
        } else if source == "reference-only" {
            "source-only"
        } else {
            assert!(version.is_some(), "definition without a version: {id}");
            "known-unimplemented"
        };
        *totals.entry((status, source)).or_insert(0_u32) += 1;
        let version = version.map_or_else(|| "?".to_owned(), |v| v.to_string());
        writeln!(
            report,
            "{id}\t{version}\t{status}\t{source}\t{}",
            pages.join(";")
        )
        .expect("write to string");
    }
    for ((status, source), count) in totals {
        println!("{status:20} {source:15} {count:4}");
    }
    report
}

/// Detects stale pair classifications as well as added and removed inventory keys.
#[test]
fn compiled_dispatch_matches_report() {
    assert!(!recognized("XLOCAL", 1), "unknown ID reached a codec");
    assert!(!recognized("HIRMG", 999), "unknown version reached a codec");
    let actual = report();
    let expected = fs::read_to_string(SNAPSHOT).expect("read coverage snapshot");
    if expected != actual {
        let index = expected
            .lines()
            .zip(actual.lines())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| expected.lines().count().min(actual.lines().count()));
        panic!(
            "coverage changed at row {}: expected {:?}, observed {:?}; refresh and review the diff",
            index + 1,
            expected.lines().nth(index),
            actual.lines().nth(index)
        );
    }
}

/// Writes the report only when explicitly selected.
#[test]
#[ignore = "rewrites spec/segment-coverage.tsv"]
fn refresh() {
    fs::write(SNAPSHOT, report()).expect("write coverage snapshot");
}
