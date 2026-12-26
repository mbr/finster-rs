//! Verifies the source classifications and PDF pages behind the coverage report.
//!
//! `payload_coverage` independently compares its concrete codecs to the report.
//! Profile qualifications do not introduce new pairs.
//!
//! Run `cargo test --offline --test segment_coverage -- --nocapture` for totals.
//! To refresh the report after reviewing inventory or schema changes, run
//! `cargo test --offline --test segment_coverage refresh -- --ignored`, then
//! inspect the diff. The ordinary test never writes to the repository.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
};

const INVENTORY: &str = include_str!("../spec/segment-inventory.tsv");
const SNAPSHOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/spec/segment-coverage.tsv");

/// Reads the business tables whose layouts could not be resolved from source.
fn unsupported_layouts() -> BTreeSet<(&'static str, u16)> {
    include_str!("../tools/schema/coverage.tsv")
        .lines()
        .skip(1)
        .filter_map(|row| {
            let fields: Vec<_> = row.splitn(5, '\t').collect();
            let [id, version, _, status, _] = fields[..] else {
                panic!("invalid schema report row: {row}")
            };
            (status == "unsupported")
                .then(|| (id, version.parse().expect("numeric schema version")))
        })
        .collect()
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
    let mut unsupported = unsupported_layouts();
    for ((id, version), (source, pages)) in pairs {
        let status = match (source, id, version) {
            // HITAUS v3 has a concrete PIN/TAN codec despite its provenance.
            ("reference-only", "HITAUS", Some(3)) => "recognized",
            // The indexed HISPA versions share the printed version 1 body.
            ("reference-only", "HISPA", Some(2 | 3)) => "recognized",
            ("reference-only", _, _) => "source-only",
            (_, _, None) => panic!("definition without a version: {id}"),
            (_, _, Some(v)) if unsupported.remove(&(id, v)) => "known-unimplemented",
            _ => "recognized",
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
    assert!(unsupported.is_empty(), "not in inventory: {unsupported:?}");
    for ((status, source), count) in totals {
        println!("{status:20} {source:15} {count:4}");
    }
    report
}

/// Detects stale pair classifications as well as added and removed inventory keys.
#[test]
fn inventory_classifications_match_report() {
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
