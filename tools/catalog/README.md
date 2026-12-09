# Business segment catalog

`coverage.tsv` lists the disposition of each identified chapter C or appendix E.1 `(id, version)` pair in the bundled Geschaeftsvorfaelle Markdown. Its scope is the specialized catalog codecs, not the whole crate. Balance inquiry, for example, has a business codec outside this catalog. Only `implemented` rows have concrete catalog payloads. An appendix reference alone is not a schema.

`inventory.json` preserves the extracted segment, group and element tables, source line numbers, lengths, cardinalities, restriction text, group candidates and extraction ambiguities. A candidate is not a verified group expansion. Missing or irregular cells, unresolved dictionary links, and narrative or bank-dependent conditions must not be interpreted as permission to accept arbitrary bytes. E.1 also contains historical entries. Its version list does not always agree with the body: for example neither candidate for `HICANS` has a catalog payload, while `HIFDBS:3` uses the explicit chapter C body and does not imply support for `HIFDBS:2`.

The BPD declarations in `src/segments/hi.rs` specify the common mandatory prefix, optionally followed by a group of mandatory singleton `jn` fields in wire order. Other catalog declarations refer to separately reviewed field types in `src/field/catalog/`, including optional and repeated fields. They check wire representation and local restrictions, not message sequencing, bank entitlements, or the validity of embedded payment and statement XML. `parse_message` preserves binary framing for the typed codecs.

From the repository root:

```sh
python3 tools/catalog/inventory.py
python3 -B tools/catalog/inventory_test.py
python3 tools/catalog/coverage.py
python3 tools/catalog/sepa_verify.py
cargo test --offline --test 'catalog*'
```

`inventory.py` and `coverage.py` refresh the inventory and coverage reports, respectively; neither edits Rust. The SEPA cross-check requires `pdftotext`. The packet fixtures include the Formals `HIKIFS:2` example and CAMT examples adapted from GV E.7. `inventory_test.py` checks the boolean field order in the Rust declarations against `bpd_groups.tsv`, an independent transcription of the numbered GV PDF rows with chapter C/D page references. No live banking data is needed.
