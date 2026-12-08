"""Inventory the bundled GV text, not protocol implementation or dispatch. Run with python3."""

import hashlib
import json
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = Path("spec/FinTS_3.0_Messages_Geschaeftsvorfaelle.md")
PREFIX = re.compile(r"^\s*(\d+)\s+(\S.*?)\s+(?:(\d+)\s+)?(DEG?)\s+(.*)$")
CELLS = re.compile(
    r"(?:([a-z]+)\s+)?(?:(#|[.\d-]+)\s+)?([MOCNK#])(?:\s+(n|[.\d-]+))?(?:\s+(.*))?$"
)


def metadata(lines, start, stop, key):
    """Find a labeled value, not a column in a running page header."""
    for i in range(start, stop):
        if m := re.fullmatch(r"\s*" + key + r"\s*:\s*(.*?)\s*", lines[i]):
            return m[1] or None
    return None


def rows(lines, start, stop, issues):
    """Read numbered fields independently of page fences; keep uncertain cells auditable."""
    result = []
    for i in range(start, stop):
        m = PREFIX.match(lines[i])
        split = re.fullmatch(r"\s*(\d+)\s+[\w^]", lines[i - 1])
        if not m and split and re.match(r"^\s+\S.*\sDEG?\s", lines[i]):
            width = len(lines[i]) - len(lines[i].lstrip())
            m = PREFIX.match(split[1].ljust(width) + lines[i].lstrip())
        if not m:
            continue
        number, name, version, kind, tail = m.groups()
        row = {
            "line": i + 1,
            "number": int(number),
            "name": name,
            "version": version,
            "kind": kind,
        }
        if split:
            row["number_line"] = i
        result.append(row)
        c = CELLS.fullmatch(tail)
        if c:
            fmt, length, status, count, restriction = c.groups()
            row.update(
                format=fmt,
                length=length,
                status=status,
                cardinality=count,
                restrictions=restriction,
            )
        if c and (not count or status not in "MOCN" or bool(fmt) != bool(length)):
            issues.append(
                {"line": i + 1, "reason": "missing or nonstandard cell", "text": tail}
            )
        if not c:
            row["raw_cells"] = tail
        if not c or not version:
            issues.append(
                {
                    "line": i + 1,
                    "reason": "irregular cells" if not c else "missing field version",
                }
            )
        if len(result) != int(number):
            issues.append(
                {"line": i + 1, "reason": "field number differs from position"}
            )
        j = i + 1
        while (
            j < stop
            and lines[j].startswith(" ")
            and lines[j].strip()
            and not PREFIX.match(lines[j])
        ):
            text = lines[j]
            if re.match(r"^\s*(?:\w+\s*:|Nr\.|\d+\s+\S)", text) and not re.match(
                r"^\s*[OMNC]\s*:", text
            ):
                break
            for chunk in re.finditer(r"\S+(?: \S+)*", text):
                col, word = chunk.start(), chunk.group()
                if m.start(2) - 1 <= col < (m.start(3) if version else m.start(4)) - 2:
                    row["name"] += ("" if row["name"].endswith("-") else " ") + word
                elif c and col > m.start(5) + (c.end(4) if count else c.end(3)):
                    row["restrictions"] = " ".join(
                        filter(None, (row["restrictions"], word))
                    )
                elif (
                    c
                    and c[2]
                    and word.isdecimal()
                    and abs(col - m.start(5) - c.start(2)) <= 2
                ):
                    row["length"] += word
                else:
                    issues.append(
                        {
                            "line": j + 1,
                            "reason": "unassigned continuation",
                            "text": word,
                        }
                    )
            j += 1
        if j != i + 1:
            row["end_line"] = j
    return result


def sections(lines, start, stop, pattern):
    """Yield source ranges delimited by matching opening lines."""
    starts = [i for i in range(start, stop) if re.match(pattern, lines[i])]
    return zip(starts, starts[1:] + [stop])


def definitions(lines, b, d, e, issues):
    """Collect labeled formats and dictionary entries without collapsing duplicate definitions."""
    entries = []
    for start, stop in sections(lines, b, d, r"^\s*Name\s*:"):
        fields = {
            k: metadata(lines, start, stop, label)
            for k, label in [
                ("name", "Name"),
                ("kind", "Typ"),
                ("code", "Kennung"),
                ("version", "(?:Segmentversion|Version)"),
                ("sender", "Sender"),
            ]
        }
        for extra in lines[start + 1 : stop]:
            if not extra.startswith(" ") or not extra.strip() or ":" in extra:
                break
            fields["name"] += (
                "" if fields["name"].endswith("-") else " "
            ) + extra.strip()
        entries.append(
            dict(line=start + 1, **fields, rows=rows(lines, start, stop, issues))
        )
    for start, stop in sections(lines, d, e, r"^### "):
        kinds = [
            i
            for i in range(start, stop)
            if re.fullmatch(r"\s*Typ:\s*DEG?\s*", lines[i])
        ]
        fields = rows(lines, start, stop, issues)
        if not kinds and not fields:
            continue
        if len(kinds) != 1:
            issues.append(
                {
                    "line": start + 1,
                    "reason": "dictionary heading has nonunique or missing type block",
                }
            )
        k = kinds[0] if len(kinds) == 1 else stop
        detail = {}
        if len(kinds) != 1:
            detail["type_blocks"] = [
                dict(
                    line=n + 1,
                    **{
                        key: metadata(lines, n, end, label)
                        for key, label in [
                            ("kind", "Typ"),
                            ("version", "Version"),
                            ("format", "Format"),
                            ("length", "Länge"),
                        ]
                    },
                )
                for n, end in zip(kinds, kinds[1:] + [stop])
            ]
        if fields and metadata(lines, k, stop, "Typ") == "DE":
            detail["illustrative_rows"] = fields
            detail["exclusion"] = "Table within scalar DE description, not DEG members."
            fields = []
        entries.append(
            dict(
                line=start + 1,
                name=lines[start][4:],
                kind=metadata(lines, k, stop, "Typ"),
                version=metadata(lines, k, stop, "Version"),
                format=metadata(lines, k, stop, "Format"),
                length=metadata(lines, k, stop, "Länge"),
                rows=fields,
                **detail,
            )
        )
    return entries


def resolve(entries):
    """Link named DEGs by spelling and version; keep shared format references distinct."""

    def key(name):
        """Ignore whitespace and printed hyphens in wrapped labels."""
        return re.sub(r"[\s-]", "", name).casefold()

    names, formats = defaultdict(list), defaultdict(list)
    for entry in entries:
        if entry["kind"] == "DEG":
            names[key(entry["name"]), entry["version"]].append(entry["line"])
        if entry["kind"] == "Mehrfach verwendetes Element":
            formats[entry["code"]].append(entry["line"])
    for entry in entries:
        if entry["kind"] == "DEG" and entry.get("format"):
            entry["format_candidates"] = formats.get(entry["format"], [])
        for row in entry["rows"]:
            if row["kind"] == "DEG":
                row["dictionary_candidates"] = names.get(
                    (key(row["name"]), row["version"]), []
                )
                row["format_candidates"] = formats.get(row.get("format"), [])


def audit_tables(lines, start, stop, entries, issues):
    """Surface stray text in field tables, including fragments following a page break."""
    used = {
        i
        for entry in entries
        for row in entry.get("illustrative_rows", entry["rows"])
        for i in range(
            row.get("number_line", row["line"]), row.get("end_line", row["line"]) + 1
        )
    }
    for first, last in sections(lines, start, stop, r"^```text"):
        end = next((i for i in range(first + 1, last) if lines[i] == "```"), last)
        if not any(i + 1 in used for i in range(first, end)):
            continue
        in_table = False
        for i in range(first + 1, end):
            text = lines[i].strip()
            if i + 1 in used or re.match(r"Nr\.\s+Name|.*Abschnitt:", text):
                in_table = True
            elif re.match(r"(?:Typ|Name|Version|Sender)\s*:", text):
                in_table = False
            elif (
                in_table
                and text
                and not re.search(r"(?:mat\s+ge\s+tus\s+zahl|^Nr\.)", text)
            ):
                issues.append(
                    {
                        "line": i + 1,
                        "reason": "unassigned text in table block",
                        "text": text,
                    }
                )


def crosscheck(lines, start, stop, entries, issues):
    """Compare distinct code/version pairs with clear numeric versions in appendix E.1."""
    summary = []
    for i in range(start, stop):
        m = re.fullmatch(r"\s*(\d+)\s+(.+?)(H[A-Z]{4,5})\s+([IK])\s*(.*?)\s*", lines[i])
        if not m:
            continue
        versions = m[5]
        end = i
        if versions.endswith(",") and re.fullmatch(r"\s+[\d, ]+", lines[i + 1]):
            end += 1
            versions += lines[end].strip()
        valid = re.fullmatch(r"\d+(?:,\s*\d+)*", versions)
        if not valid:
            issues.append(
                {"line": i + 1, "reason": "unclear E.1 version", "text": versions}
            )
        summary.append(
            {
                "line": i + 1,
                "end_line": end + 1,
                "number": int(m[1]),
                "code": m[3],
                "sender": m[4],
                "versions": [v.strip() for v in versions.split(",")] if valid else [],
            }
        )

    def index(pairs):
        """Retain every source location for each key."""
        result = defaultdict(list)
        for code, version, line in pairs:
            result[f"{code}:{version.strip()}"].append(line)
        return result

    seen = index((r["code"], v, r["line"]) for r in summary for v in r["versions"])
    body = index(
        (r["code"], r["version"], r["line"])
        for r in entries
        if r["kind"] == "Segment" and r["version"]
    )
    return {
        "rows": summary,
        "missing_summary_numbers": sorted(
            set(range(1, summary[-1]["number"] + 1)) - {r["number"] for r in summary}
        ),
        "summary_only": {k: v for k, v in seen.items() if k not in body},
        "body_only": {k: v for k, v in body.items() if k not in seen},
        "repeated_body_pairs": {k: v for k, v in body.items() if len(v) > 1},
        "repeated_summary_pairs": {k: v for k, v in seen.items() if len(v) > 1},
        "matched_pairs": len(seen.keys() & body.keys()),
    }


def inventory():
    """Build a deterministic report with references to one immutable source snapshot."""
    data = (ROOT / SOURCE).read_bytes()
    lines = data.decode().split("\n")
    b, d, e, s, t = [
        next(i for i, l in enumerate(lines) if l.strip() == marker)
        for marker in [
            "B. MEHRFACH VERWENDETE ELEMENTE",
            "D. DATA DICTIONARY",
            "E.  ANLAGEN",
            "### E.1 Übersicht der Segmente",
            "### E.2 Geschäftsvorfallunterstützung",
        ]
    ]
    issues = []
    entries = definitions(lines, b, d, e, issues)
    by_line = {r["line"]: r for r in entries if r["kind"] == "Segment"}
    exclusions = []
    for i in range(b, d):
        text = lines[i]
        if text.startswith("### C."):
            heading = i + 1
        elif i + 1 in by_line:
            entry = by_line[i + 1]
            entry["section_line"] = heading
            version = re.search(r"Segmentversion (\d+)", lines[heading - 1])
            if version and version[1] != entry["version"]:
                issues.append(
                    {
                        "line": i + 1,
                        "reason": "section and segment versions differ",
                        "section_line": heading,
                    }
                )
        elif text.removeprefix("### ").strip() in (
            "Gelöscht",
            "Nicht mehr zur Umsetzung empfohlen.",
        ):
            exclusions.append(
                {
                    "line": i + 1,
                    "section_line": heading,
                    "text": text.removeprefix("### "),
                }
            )
    resolve(entries)
    audit_tables(lines, b, e, entries, issues)
    check = crosscheck(lines, s, t, entries, issues)
    return {
        "source": str(SOURCE),
        "sha256": hashlib.sha256(data).hexdigest(),
        "scope": "Numbered DE/DEG format rows in B-D, dictionary type blocks and E.1 identifiers. "
        "Lines are 1-based. Excludes narrative, examples, other manuals and non-E.1 appendices. "
        "Restrictions are table text, not interpreted rules. Candidates are source lines, not "
        "recursive expansions; empty means unresolved in this volume. Shared format code matches "
        "do not imply version equivalence. E.1 deletion typography is not inferred.",
        "definitions": entries,
        "source_exclusion_notices": exclusions,
        "ambiguities": issues,
        "segment_summary_check": check,
    }


if __name__ == "__main__":
    Path(__file__).with_suffix(".json").write_text(
        json.dumps(inventory(), ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
