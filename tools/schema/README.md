# Business schema evidence

`coverage.tsv` records the historical disposition of each GV chapter C declaration, keyed by segment ID, version and companion Markdown line. The detail column identifies a blocking row where applicable. Count distinct `(segment_id, version)` pairs for wire coverage: `HISPA:1` occurs three times with identical body rows (GV PDF pp. 408, 411 and 414). Appendix E.1 is an index, not another source of body definitions.

The Rust payload declarations are in `src/segments/`, organized by wire prefix. Shared schema field logic lives in `src/field/schema/`. Neither the coverage labels nor the PDF checks prove that today's codecs are equivalent to the manuals. For codec behavior and coverage, run `cargo test --test schema_original --test schema_encode --test catalog_overrides --test payload_coverage`.

From the repository root, with the original PDFs, their companion Markdown files and PyMuPDF installed (tested with `1.27.2.3`):

- `python3 -B tools/schema/pdf_verify.py` compares chapter C declarations outside the historical specialized set with `tools/catalog/inventory.json`. It reads the ruled cells independently, matches exact keys and declaration occurrences, and reports original physical pages and companion lines. **Exit 1 is expected for the bundled sources**: 36 declarations or keys need review out of 428 declarations (2,770 rows). Inspect the findings rather than treating every nonzero exit as expected.
- `python3 -B tools/schema/pdf_groups.py` compares chapter B/D grids and headings, including repaired table boundaries, with inventory members. It also checks printed cells cited by reviewed readings, member code intervals against reviewed sets, and a separate transcription of the imported PIN/TAN group. Conditional PIN/TAN prose is not part of that transcription. For the bundled sources it exits zero after comparing 301 GV grids (1,215 rows) and 16 PIN/TAN rows. Notes about missing versions and unusable status/count cells do not indicate transcription errors.

See [review notes](review-notes.md) for historical dictionary links, nonliteral readings and their sources, and the [schema audit](../catalog/schema-audit.md) for blocked layouts. These checks do not resolve every field's dictionary reference or validate sibling-dependent presence, permissions or external document contents.
