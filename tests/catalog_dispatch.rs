//! Checks that catalog coverage claims agree with public dispatch.

use finster::{
    catalog::{CatalogError, CatalogSegment},
    parse_message,
};

/// Probes every documented key without needing a positive body from the encoder.
#[test]
fn unimplemented_keys_pass_through_and_known_keys_validate() {
    for row in include_str!("../tools/catalog/coverage.tsv")
        .lines()
        .skip(1)
    {
        let mut cells = row.split('\t');
        let id = cells.next().expect("identifier column");
        let version = cells.next().expect("version column");
        let status = cells.next().expect("status column");
        let reference = if id.starts_with("HI") { ":1" } else { "" };
        let wire = format!("{id}:1:{version}{reference}'");
        let s = parse_message(wire.as_bytes()).expect("valid table header");
        let expected = if status == "implemented" {
            Err(CatalogError)
        } else {
            Ok(None)
        };
        assert_eq!(CatalogSegment::decode(&s[0]), expected, "{row}");
    }
}
