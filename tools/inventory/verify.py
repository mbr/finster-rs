"""Verify spec/segment-inventory.tsv offline using Python 3 and pdftotext on PATH.

Pages are one-based PDF positions. Definitions cite the Kennung, even when the
version is printed on the next page. Keep multiple genuine declarations and
literal source conflicts. An alias has a wire ID but shares another format.
Delegations point to a format elsewhere. Profile and usage rules annotate an
existing format; their notes are curated, not an index of all business rules.

Reference-only rows cite a single witness per otherwise undefined pair. Prefer
an overview over a wire example over prose. '?' means that the bundle names
the ID but supplies no concrete segment version; a default #0 in a Secoder
parameter table is not a wire version. This is a segment (not DEG, message,
response-code, XML element, diagram-label or wildcard) inventory.
"""

import csv
import re
import subprocess
from collections import Counter
from pathlib import Path

SPEC = Path(__file__).resolve().parents[2] / "spec"
# DK private IDs occur in the return-code volume. HKXXX is a placeholder.
ID = r"\b(H[IKN][A-Z]{3,4}|DK(?:PAE|PSA|PSP))\b"
DECL = re.compile(r"\bKennung:[ \t]+" + ID)
VERSION = re.compile(
    r"^[ \t]*(?:Segmentversion|Version):[ \t]+(\d+|s\.)[ \t]*(?:$|(?<=s\.))",
    re.MULTILINE,
)
INDEX = re.compile(ID + r"[ \t]+(?:K/I|I|K)[ \t]+(\d+(?:[,.]\s*\d+)*)")
HEADER = re.compile(ID + r":\d+:(\d+)")
HASH = re.compile(ID + r"[ \t]*#[ \t]*([1-9]\d*)")


def evidence():
    """Return PDF pages, formal declarations, and candidate reference citations."""
    pages, declared, aliases, refs = {}, set(), set(), {}
    for pdf in sorted(SPEC.glob("*.pdf")):
        text = subprocess.check_output(["pdftotext", "-layout", str(pdf), "-"]).decode()
        locations = list(DECL.finditer(text))
        formats = re.findall(r"\bTyp:[ \t]+Segment\b", text)
        if len(formats) != len(locations):
            raise ValueError(f"Unmatched format header in {pdf.name}")
        for i, match in enumerate(locations):
            stop = locations[i + 1].start() if i + 1 < len(locations) else len(text)
            ver = VERSION.search(text, match.end(), stop)
            if not ver:
                raise ValueError(f"No version for {match.group(1)} in {pdf.name}")
            declared.add(
                (match[1], ver[1], pdf.name, 1 + text.count("\f", 0, match.start()))
            )
            previous = locations[i - 1].end() if i else 0
            for alias in re.finditer(
                r"mit der Segmentkennung\s+" + ID + r" verwendet werden",
                text[previous : match.start()],
            ):
                aliases.add(
                    (
                        alias[1],
                        ver[1],
                        pdf.name,
                        1 + text.count("\f", 0, previous + alias.start(1)),
                    )
                )
        md = pdf.with_suffix(".md").read_text()
        companions = re.split(r"(?m)^## \[Seite \d+\]\([^\n]+\)\s*\n", md)[1:]
        physical = text.rstrip("\f").split("\f")
        if len(companions) != len(physical):
            raise ValueError(f"Page count mismatch for {pdf}")
        for n, (page, companion) in enumerate(zip(physical, companions), 1):
            pages[pdf.name, n] = page
            for source in (page, companion):
                for pattern, rank, kind in [
                    (INDEX, 0, "Segment overview"),
                    (HEADER, 1, "Wire header"),
                    (HASH, 2, "Version mention"),
                    (re.compile(ID), 3, "Unversioned mention"),
                ]:
                    for m in pattern.finditer(source):
                        if m[1] == "HKXXX":
                            continue
                        versions = (
                            re.findall(r"\d+", m[2]) if m.lastindex == 2 else ["?"]
                        )
                        for v in versions:
                            key = (m[1], v)
                            citation = rank, pdf.name, n, kind
                            refs[key] = min(refs.get(key, citation), citation)
    return pages, declared, aliases, refs


def unresolved(refs, known):
    """Select one witness per missing version, or per ID if no version is known."""
    versioned = {sid for sid, v in refs if v != "?"} | {sid for sid, _ in known}
    return {
        (sid, v): citation
        for (sid, v), citation in refs.items()
        if (sid, v) not in known and (v != "?" or sid not in versioned)
    }


def verify():
    """Compare source-derived sets rather than accepting a matching row count."""
    pages, declared, aliases, refs = evidence()
    with (SPEC / "segment-inventory.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    actual, known, missing, delegated = set(), set(), {}, set()
    seen, qualifiers, actual_aliases = set(), set(), set()
    for row in rows:
        sid, v, role, pdf, p, note = (
            row[k] for k in ("segment_id", "version", "status", "pdf", "page", "note")
        )
        page = int(p)
        if (pdf, page) not in pages or not note:
            raise ValueError(f"Missing source or note: {row}")
        identity = sid, v, role, pdf, page
        if identity in seen:
            raise ValueError(f"Duplicate row: {identity}")
        seen.add(identity)
        if role in {"profile-rule", "usage-rule", "delegation"}:
            qualifiers.add((sid, v))
        elif role not in {"definition", "reference-only", "alias"}:
            raise ValueError(f"Unknown status: {role}")
        if role == "definition":
            actual.add((sid, v, pdf, page))
        if role in {"definition", "alias"}:
            known.add((sid, v))
        if role == "reference-only":
            if (sid, v) in missing:
                raise ValueError(f"Duplicate missing reference {sid} {v}")
            missing[sid, v] = (pdf, page)
        if role == "delegation":
            delegated.add((sid, "s.", pdf, page))
        if role == "alias":
            actual_aliases.add((sid, v, pdf, page))
    if actual_aliases != aliases or qualifiers - known:
        raise ValueError(
            f"Alias or qualification mismatch: {actual_aliases ^ aliases}, {qualifiers - known}"
        )
    if actual | delegated != declared:
        raise ValueError(f"Definition mismatch: {(actual | delegated) ^ declared}")
    expected = {
        key: (pdf, p) for key, (_, pdf, p, _) in unresolved(refs, known).items()
    }
    if missing != expected:
        raise ValueError(f"Reference mismatch: {missing.items() ^ expected.items()}")
    print(
        f"{len(pages)} pages; {len(known)} defined/aliased pairs; {dict(Counter(r['status'] for r in rows))}"
    )


if __name__ == "__main__":
    verify()
