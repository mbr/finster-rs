"""Audit GV chapter B/D grids, including illustrative rows and repaired groups.

Run `python3 -B tools/schema/pdf_groups.py` with PyMuPDF 1.27.2.3. Physical
page numbers are one-based; negative source lines denote the PIN/TAN volume.
This checks printed members, not every consuming field's dictionary linkage.
A zero exit means the transcription agrees, not that all rows are usable.
"""

import hashlib
import json
import re
from bisect import bisect_right
from collections import Counter
from itertools import zip_longest

import pymupdf
from pdf_dictionary import repair_definitions
from pdf_verify import FIELDS, PDF, ROOT, compact, events

# Intentional departures from literal cells, never corrections to the raw inventory.
INTERPRETATIONS = {
    (40021, "version"): ("", "1"),
    (40567, "length"): (".2", "..2"),
    (44032, "status"): ("K", "O"),
    (44034, "status"): ("K", "O"),
    (46202, "kind"): ("DEG", "DE"),
}


# Reviewed sets for printed group-member intervals, keyed by companion row.
INTERVAL_DOMAINS = {
    34863: range(1, 11),
    35723: range(1, 12),
    35749: range(1, 18),
    38864: (*range(1, 8), 9),
    38882: range(1, 10),
    **dict.fromkeys((46013, 46041, 46115, 46159, 46651, 46688, 49204, 49255), range(9)),
}


def grids(doc, pages):
    """Split ruled tables independently at printed headers, retaining page continuations."""
    result = []
    heading = None
    for p in pages:
        for y, label, values in events(doc[p - 1]):
            if label != "cells":
                continue
            if values[:2] == ["Nr.", "Name"]:
                heading = p, y
                continue
            keys = [k for k in FIELDS if len(values) == 9 or k != "version"]
            row = dict(zip(keys, values, strict=True))
            if not row["number"]:
                if not result or heading or any(values[:-1]):
                    raise ValueError(f"p{p}: unexplained fragment {values}")
                result[-1][-1][1]["restrictions"] += row["restrictions"]
                continue
            if heading:
                # A repeated header can continue the prior grid at the page top.
                if not (
                    result
                    and heading[1] < 110
                    and result[-1][-1][0] == p - 1
                    and int(row["number"]) == int(result[-1][-1][1]["number"]) + 1
                ):
                    result.append([])
                heading = None
            result[-1].append((p, row))
    return result


def normalized(value):
    """Drop layout whitespace and decode the Symbol-font comparison glyph."""
    return compact(value).replace("\uf020", "").replace("\uf0a3", "\u2264")


def members(entry):
    """Include scalar examples for extraction coverage, not as wire group definitions."""
    return entry["rows"] or entry.get("illustrative_rows", [])


def compare(entry, grid, page_lines, external=False):
    """Check the transcription and the cited cells underlying reviewed interpretations."""
    errors = []
    for row, physical in zip_longest(members(entry), grid):
        if row is None or physical is None:
            errors.append(
                f"definition {entry['line']}: inventory/PDF row counts {len(members(entry))}/{len(grid)}"
            )
            break
        p, cells = physical
        n = row["line"]
        if bisect_right(page_lines, abs(n)) != p:
            errors.append(f"{n}: companion line does not cite PDF p{p}")
        for k in FIELDS:
            printed, raw = normalized(cells.get(k)), normalized(row.get(k))
            if external:
                if k == "format":
                    printed = printed.lower()
                if k == "name":
                    printed, raw = printed.replace("-", ""), raw.replace("-", "")
                # The imported group models wire shapes, not sibling presence clauses.
                if k == "restrictions" and printed.startswith(("M:", "O:")) and not raw:
                    continue
            if raw != printed:
                errors.append(f"{n} p{p}: {k} inventory={raw!r} PDF={printed!r}")
            if (n, k) in INTERPRETATIONS:
                cited, reading = INTERPRETATIONS[n, k]
                if printed != cited:
                    errors.append(
                        f"{n} p{p}: {k} reading {reading!r} cites {cited!r}, found {printed!r}"
                    )
        domain = normalized(cells["restrictions"])
        interval = re.fullmatch(r"(\d+)-(\d+)((?:,\d+)*)", domain)
        if interval or n in INTERVAL_DOMAINS:
            printed_codes = set()
            if interval:
                printed_codes.update(range(int(interval[1]), int(interval[2]) + 1))
                printed_codes.update(int(s) for s in interval[3].split(",")[1:])
            if not interval or printed_codes != set(INTERVAL_DOMAINS.get(n, ())):
                errors.append(
                    f"{n} p{p}: reviewed domain differs from printed {domain!r}"
                )
        if not cells.get("cardinality") or cells["status"] == "#":
            print(
                f"BLOCK definition {entry['line']}, row {n}, PDF p{p}: status {cells['status']!r}, count {cells['cardinality']!r}"
            )
        if not cells.get("version"):
            print(f"NOTE row {n}, PDF p{p}: no member version printed")
    return errors


def repaired_metadata(doc, entries):
    """Check repaired dictionary headings, aliases and version labels against PDF text."""
    by_line = {e["line"]: e for e in entries}
    for line, first, last in (
        (34511, 652, 652),
        (36615, 684, 684),
        (41485, 755, 755),
        (41742, 758, 759),
        (45284, 812, 813),
        (45309, 813, 813),
        (52463, 926, 926),
    ):
        entry = by_line[line]
        text = "\n".join(doc[p - 1].get_text(sort=True) for p in range(first, last + 1))
        heading = re.search(r"(?m)^\s*" + re.escape(entry["name"]) + r"\s*$", text)
        if not heading:
            raise ValueError(f"{line}: repaired heading not found in PDF")
        meta = re.search(
            r"(?m)^\s*Typ:\s+(DEG?)\s*$([\s\S]*?)^\s*Version:\s+(\d+)\s*$",
            text[heading.end() :],
        )
        if (
            not meta
            or meta[3] != entry["version"]
            or (meta[1], entry["kind"])
            != (("DE", "DEG") if line == 52463 else ("DEG", "DEG"))
        ):
            raise ValueError(f"{line}: repaired type/version not supported by PDF")
        fmt = re.search(r"Formatkennung:?\s+(\w+)", meta[2])
        if (fmt[1] if fmt else None) != entry["format"]:
            raise ValueError(f"{line}: repaired format identifier disagrees with PDF")


def pagination(text):
    """Locate physical-page fences solely for checking inventory source citations."""
    return [
        i
        for i, line in enumerate(text.splitlines(), 1)
        if line.startswith("## [Seite ")
    ]


def main():
    """Compare all chapter B/D member grids, a superset of fallback dependencies."""
    data = json.loads((ROOT / "tools/catalog/inventory.json").read_text())
    md = (ROOT / data["source"]).read_bytes()
    if (
        hashlib.sha256(md).hexdigest() != data["sha256"]
        or hashlib.sha256(PDF.read_bytes()).hexdigest()
        != "a3db32dc27b596f67dea0d4447d07011d8945dc589aafcacb869018ea7d94afd"
    ):
        raise ValueError(
            "recheck page ranges and inventory citations for changed sources"
        )
    entries = data["definitions"]
    repair_definitions(entries)
    groups = sorted(
        (e for e in entries if e["line"] > 0 and e["kind"] != "Segment" and members(e)),
        key=lambda e: e["line"],
    )
    pages = pagination(md.decode())
    with pymupdf.open(PDF) as doc:
        repaired_metadata(doc, entries)
        tables = grids(doc, [*range(31, 37), *range(649, 963)])
    if len(groups) != len(tables):
        raise ValueError(f"inventory/PDF table counts: {len(groups)}/{len(tables)}")
    errors = []
    for entry, table in zip(groups, tables, strict=True):
        errors.extend(compare(entry, table, pages))
    print(
        f"{len(tables)} GV tables, {sum(map(len, tables))} numbered rows; kinds: {dict(Counter(e['kind'] for e in groups))}"
    )
    (imported,) = (e for e in entries if e["line"] < 0)
    pin = PDF.with_name("FinTS_3.0_Security_PINTAN.pdf")
    with pymupdf.open(pin) as doc:
        tan, _following = grids(doc, [156, 157])
    errors.extend(
        compare(
            imported, tan, pagination(pin.with_suffix(".md").read_text()), external=True
        )
    )
    print(
        f"{len(tan)} imported PIN/TAN rows; conditional prose not represented in imported restrictions"
    )
    for error in errors:
        print("MISMATCH", error)
    return bool(errors)


if __name__ == "__main__":
    raise SystemExit(main())
