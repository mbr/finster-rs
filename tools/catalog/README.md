# Business segment catalog

`coverage.tsv` lists the disposition of each identified chapter C or appendix E.1 `(id, version)` pair in the bundled Geschaeftsvorfaelle Markdown. Its scope is `finster::catalog`, not the whole crate. In particular, balance inquiry belongs to `finster::business`, and a `not-in-catalog` body may have a decoder in another module. Only `implemented` rows have concrete catalog payloads. An appendix reference alone is not a schema.

`inventory.json` preserves the extracted segment, group and element tables, source line numbers, lengths, cardinalities, restriction text, group candidates and extraction ambiguities. A candidate is not a verified group expansion. Missing or irregular cells, unresolved dictionary links, and narrative or bank-dependent conditions must not be interpreted as permission to accept arbitrary bytes. E.1 also contains historical entries. Its version list does not always agree with the body: for example neither candidate for `HICANS` has a catalog payload, while `HIFDBS:3` uses the explicit chapter C body and does not imply support for `HIFDBS:2`.

`generate.py` compiles the mandatory common BPD prefix alone or with a uniquely matched, versioned parameter group consisting of mandatory singleton `jn` fields. `src/catalog/parameters.rs` and its Rust macro produce the concrete named structs and their codecs. The compiler is pinned to the audited Markdown revision. The other catalog modules implement separately reviewed layouts, including optional and repeated fields. They check wire representation and local restrictions, not message sequencing, bank entitlements, or the validity of embedded payment and statement XML. Use `parse_message` on transmitted bytes; `ParsedSegment::from_raw` cannot recover binary framing.

From the repository root:

```sh
python3 tools/catalog/inventory.py
python3 -B tools/catalog/inventory_test.py
python3 tools/catalog/generate.py --check
python3 tools/catalog/coverage.py
python3 tools/catalog/sepa_verify.py
cargo test --offline --test 'catalog*'
```

Omit `--check` to regenerate the Rust declarations. The SEPA cross-check requires `pdftotext`; Rust generation requires `rustfmt`. The packet fixtures include the Formals `HIKIFS:2` example and CAMT examples adapted from GV E.7. `inventory_test.py` checks the compiler's ordered boolean fields against `bpd_groups.tsv`, an independent transcription of the numbered GV PDF rows with chapter C/D page references. No live banking data is needed.
