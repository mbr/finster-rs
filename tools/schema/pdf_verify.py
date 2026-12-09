"""Audit GV fallback segment tables offline: python3 tools/schema/pdf_verify.py.

Tested with PyMuPDF 1.27.2.3. Column and row boundaries come from drawn PDF rules,
not Markdown, inventory row positions or dictionary links.
Report physical PDF pages and companion Markdown line numbers. Nonzero status
means the raw inventory needs review; no row interpretations are applied.
This covers segment rows, not their transitive dictionary definitions.
"""

import csv
import hashlib
import json
from bisect import bisect_right
from collections import defaultdict
from pathlib import Path

import pymupdf

ROOT = Path(__file__).resolve().parents[2]
PDF = ROOT / "spec/FinTS_3.0_Messages_Geschaeftsvorfaelle.pdf"
FIELDS = [
    "number",
    "name",
    "version",
    "kind",
    "format",
    "length",
    "status",
    "cardinality",
    "restrictions",
]


def events(page):
    """Yield metadata and cell text in visual reading order."""
    words = page.get_text("words")
    found = []
    for x, y, _, _, label, *_ in words:
        if label in {"Kennung:", "Version:", "Segmentversion:"} and y > 85:
            values = sorted(
                (w[0], w[4]) for w in words if abs(w[1] - y) < 2 and w[0] > x
            )
            if values:
                found.append((y, label, values[0][1]))
    rules = defaultdict(set)
    for draw in page.get_cdrawings():
        x, y, right, bottom = draw["rect"]
        if 60 < x < 550 and right - x < 2 and bottom - y > 8:
            rules[round(y, 1), round(bottom, 1)].add(round(x, 1))
    for (y, bottom), xs in rules.items():
        if len(xs) not in (9, 10):
            continue
        xs = sorted(xs)
        cells = [""] * (len(xs) - 1)
        for left, top, right, end, text, *_ in words:
            col = bisect_right(xs, (left + right) / 2) - 1
            if y <= (top + end) / 2 < bottom and 0 <= col < len(cells):
                cells[col] += text
        found.append((y, "cells", cells))
    return sorted(found)


def tables():
    """Locate physical declaration keys, retaining duplicate bodies and page continuations."""
    result = defaultdict(list)
    code = version = rows = None
    if (
        hashlib.sha256(PDF.read_bytes()).hexdigest()
        != "a3db32dc27b596f67dea0d4447d07011d8945dc589aafcacb869018ea7d94afd"
    ):
        raise ValueError("recheck chapter C page and drawing boundaries for this PDF")
    with pymupdf.open(PDF) as doc:
        for p in range(38, 648):
            for _, label, value in events(doc[p]):
                if label == "Kennung:":
                    code, version, rows = value, None, None
                elif label.endswith("version:") or label == "Version:":
                    version = value
                elif value[0] == "Nr." and value[1] in {"Beschreibung", "Name"}:
                    if code and version:
                        rows = []
                        result[code, version].append((p + 1, rows))
                        code = None
                elif rows is not None and value[0].isdecimal():
                    keys = [k for k in FIELDS if k != "version" or len(value) == 9]
                    rows.append(defaultdict(str, zip(keys, value, strict=True)))
    return result


def compact(s):
    """Discard layout whitespace while preserving punctuation and spelling."""
    return "".join(str(s or "").split())


def main():
    """Compare fallback bodies by exact key and occurrence in document order."""
    source = tables()
    data = json.loads((ROOT / "tools/catalog/inventory.json").read_text())
    if (
        hashlib.sha256((ROOT / data["source"]).read_bytes()).hexdigest()
        != data["sha256"]
    ):
        raise ValueError(
            "inventory line numbers no longer match the companion Markdown"
        )
    with Path(__file__).with_name("coverage.tsv").open() as f:
        specialized = {
            (r["segment_id"], r["version"])
            for r in csv.DictReader(f, delimiter="\t")
            if r["status"] == "specialized"
        }
    bodies = defaultdict(list)
    for entry in data["definitions"]:
        if entry["kind"] == "Segment":
            bodies[entry["code"], entry["version"]].append(entry)
    shared = {
        e["code"]
        for e in data["definitions"]
        if e["kind"] == "Mehrfach verwendetes Element"
    }
    failures = checked = checked_rows = 0
    rejects = []
    for key in sorted((source.keys() | bodies.keys()) - specialized):
        records, grids = bodies[key], source[key]
        if len(records) != len(grids):
            print(
                *key,
                "declaration count differs",
                [e["line"] for e in records],
                [p for p, _ in grids],
            )
            failures += 1
        for entry, (page, rows) in zip(records, grids):
            issues = []
            checked += 1
            checked_rows += len(rows)
            if any(other != rows for _, other in grids):
                issues.append("ambiguous wire key")
            if len(entry["rows"]) != len(rows):
                issues.append(
                    f"inventory/PDF row counts {len(entry['rows'])}/{len(rows)}"
                )
            for i, (row, cells) in enumerate(zip(entry["rows"], rows), 1):
                diffs = [
                    f"{k}={cells[k]!r}"
                    for k in FIELDS
                    if compact(row.get(k))
                    != compact(
                        cells[k].replace("\uf0a3", "\u2264").replace("\uf020", " ")
                    )
                ]
                if int(cells["number"]) != int(rows[0]["number"]) + i - 1:
                    diffs.append("nonconsecutive ordinal")
                if cells["kind"] == "DE" and cells["format"] in shared:
                    diffs.append("printed scalar with group format: review kind")
                if not cells["version"]:
                    diffs.append("no version printed: do not infer a group target")
                if not cells["cardinality"] or cells["status"] not in {
                    "M",
                    "O",
                    "C",
                    "N",
                }:
                    diffs.append("BLOCK: incomplete status/count")
                    rejects.append(row["line"])
                if diffs:
                    issues.append(f"row {row['line']}: {', '.join(diffs)}")
            if issues:
                failures += 1
                print(
                    f"{entry['line']} {key[0]}:{key[1]} PDF p{page}: "
                    + "; ".join(issues)
                )
    print(
        f"{checked} fallback declarations; {checked_rows} printed rows; {failures} declarations or keys need review"
    )
    print("Block for incomplete status/count:", *sorted(rejects))
    return bool(failures)


if __name__ == "__main__":
    raise SystemExit(main())
