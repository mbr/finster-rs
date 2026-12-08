# GV schema evidence outside the specialized catalog

`tools/schema/coverage.tsv` records fallback dispatch; `tools/catalog/coverage.tsv` covers only `finster::catalog`. The references here are physical pages in `FinTS_3.0_Messages_Geschaeftsvorfaelle.pdf`, not printed chapter page numbers.

The companion Markdown's empty cells are not necessarily extraction errors. The following cases were checked independently against the PDF. None establishes a safe default for a missing slot count, status or group version:

| Body                 | Field                     | Evidence                                                                                                                                                                 |
| -------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `HIAUPS:1`           | `Scheckzahlungen erlaubt` | Page 797 prints `#` in the status column. The next field's condition governs the permitted delivery methods, not whether the flag is mandatory.                          |
| `HIUTA:1/2`          | Second name line          | Pages 111 and 114 leave the count blank in both tables. The numbered labels distinguish the two fields but supply no wire repetition bound.                              |
| `HKWOA:4`            | `Limitwährung`            | Page 174 leaves the count blank. Pages 766-767 define a common currency, not a wire count. The Formals example on p159 is v3 with a different layout.                    |
| `HKPOF:2`, `HIPOF:2` | `Dokumentenstatus`        | Pages 373-374 put the codes in the restrictions column and leave the count blank. Page 696 defines code meanings; one response segment per message is not a field count. |
| `HIWSO:4/5`          | `Orderanzeigeinformation` | Pages 201 and 205 explicitly request v1. The dictionary on p792 defines only v2. A reference to the MT 502 payload doesn't define its wrapper.                           |

For resolved name differences, use the row-to-definition links in `tools/schema/overrides.py`. For example, `HIDVKS:2` on p289 refers to the separate `Parameter Devisenkurse` table on p813; the preceding `Depotumsätze` table must not absorb its rows. `HKISS:1` on p587 consumes a DEG; p926 gives the repeated descriptor member table despite the `Typ: DE` footer. Neither resolution relies on guessing by similar spelling alone.

`tools/schema/catalog_overrides.py` interprets full value-domain clauses, not numbers found inside conditional prose. `tools/schema/catalog_code_domains.py` cites the dictionary or per-use rule for seven present-value domains missing from their row's restrictions column. These rules do not validate BPD-dependent presence, external document contents or arbitrary prose.
