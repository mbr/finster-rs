# GV dictionary review notes

Line numbers refer to the Messages business companion Markdown; negative numbers refer to the PIN/TAN companion. Page numbers are physical PDF pages. These are historical review decisions, not a description extracted from current Rust.

## Nonliteral segment rows

- Orderanzeige rows `9954`, `9974`, `10107`, `10117` retain the versions of the formats at `9807` and `9818` (alternately `3` and `1`).
- On p298, the wrapped Freitextmeldung row `15456` reads `txt`, `..2048`, `M`, `1`.
- Rows `15952`, `16109`, `16285`, `16403`, `16573`, `16693`, `19411`, `19554` print `DE` with a group format. The review used `DEG`; at `16403` it used version `1`. For Freistellungsbetrag at `16406` it used version `3` (dictionary line `39098`).
- Rows `18594` (p363) and `20361` (p393) wrap the upper length bound `..65535` into the restrictions cell.
- On p384 both the header and first body row are numbered `1`; rows `19842`, `19845` through `19849` occupy positions `2` through `7` including the header at position `1`.
- In group members, the missing version at `40021` was read as `1` (chapter B and `41551`); `.2` at `40567` as `..2` (`40576`); legacy status `K` at `44032` and `44034` as optional (Formals change history); and `DEG` at `46202` as a scalar yes/no flag (`41297`, p827).

## Row-to-definition links

These dictionary links were resolved individually rather than by choosing a nearby version. In Saldenrückmeldung the printed `btg` is an amount; Überziehung in Kontodetails refers to a rate table. Parameters sometimes use a different grammatical form in the dictionary heading. The TAN-Medium-Liste group is defined in a different volume.

| Consuming lines | Definition line |
| --- | --- |
| `3775`, `3950`, `4125`, `16406` | `1401` |
| `4757` | `52193` |
| `9954`, `10107` | `1459` |
| `9974`, `10117`, `19411`, `19554` | `1639` |
| `10612` (explicit V4 suffix) | `35742` |
| `11149` | `45284` |
| `15006` | `45309` |
| `15952`, `16109`, `16285`, `16403`, `16573`, `16693` | `1421` |
| `18536` | `45024` |
| `20214` | `-8335` |
| `24354` | `48525` |
| `24489` | `47322` |
| `25915` | `46595` |
| `26613` | `47795` |
| `26763` | `47775` |
| `30542` | `52463` |
| `32649` | `45564` |
| `34024`, `34146` | `45516` |
| `35589` (Habenszinsatz) | `39681` |
| `35620`, `52200` | `52220` |
| `40021` | `1493` |

## Value domains outside the row cell

These rules constrain a present value; they do not establish when the field is required.

| Use site | Evidence | Wire values |
| --- | --- | --- |
| `HIKAU:1/2/3` field 3 (`3183`, `3319`, `3447`; pp64, 67, 69) | Quittierung v1, `49969`, p888 | `0`, `1`, `2` |
| `HKWEK:1` field 2 (`18592`, p363) | Ergebnis Kundeninteraktion v1, `38193`, p707 | `1`, `2`, `3` |
| `HKDSW:1` field 11 (`23818`, p463) | Rueckgabegrund v1, `50284`, p893 | `MD01`, `MD06` |
| `HKPVL:1` field 5 (`32583`, p620) | TPP-Rolle v1, `51860`, p917 | `1`, `2`, `3`, `9` |
| `HIFPB:1` field 5 (`33132`, p629) | Use-site rule `33155`, p630 | `9` |
