#!/usr/bin/env python3
"""Check transaction layout declarations against the bundled FinTS format tables.

Run with Python 3 from any working directory. Unknown layouts are not inferred:
this check compares every numbered row of each selected table, across PDF page
breaks. Contextual BPD and dialog conditions remain the caller's responsibility.
"""

from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "spec/FinTS_3.0_Messages_Geschaeftsvorfaelle.md"
SOURCE = ROOT / "src/business/transactions.rs"
HEADER = "Segmentkopf 1 DEG M 1"
ACCOUNT = "Kontoverbindung 1 DEG kti # M 1"
FLAG = "Alle Konten 1 DE jn # M 1"
COUNT = "Maximale Anzahl 1 DE num ..4 {} 1 >0"
CURSOR = "Aufsetzpunkt 1 DE an ..35 C 1"
ORDER = "Auftragsidentifika- 1 DE an ..99 {} 1"


def expected(body, code):
    """Return the ordered rows, excluding numbering and contextual prose."""
    if body == "OrderReceipt":
        return [HEADER, ORDER.format("O")]
    if body == "ChangedOrder":
        return [HEADER, ORDER.format("M"), ORDER.format("O")]
    if body not in {"Inquiry", "PeriodInquiry"}:
        raise ValueError(f"unknown layout: {body}")
    rows = [HEADER, ACCOUNT, FLAG]
    if body == "PeriodInquiry":
        rows.extend(["Von Datum 1 DE dat # O 1", "Bis Datum 1 DE dat # O 1"])
    rows.extend([COUNT.format("O" if code == "HKKIF" else "C"), CURSOR])
    return rows


def table_rows(table):
    """Extract numbered rows while excluding running page headers."""
    rows = []
    for line in table.splitlines():
        match = re.match(r"^\s*(\d+)\s+(\S.*)", line)
        if not match or "Abschnitt:" in line or "15.04.2022" in line:
            continue
        number, row = match.groups()
        if int(number) != len(rows) + 1:
            raise ValueError(f"unexpected table row: {line}")
        rows.append(re.split(r"\s+[MON]:", " ".join(row.split()))[0].lower())
    return rows


def main():
    """Check all registered layouts, rejecting missing or ambiguous tables."""
    spec = SPEC.read_text()
    count = 0
    declarations = SOURCE.read_text().split("\nlayouts! {\n", 1)[1].split("\n}", 1)[0]
    for line in declarations.splitlines():
        declaration = re.fullmatch(r'\s*(\w+)\((\w+)\) = \("(\w+)", (\d+)\);', line)
        if declaration is None:
            raise ValueError(f"unrecognized transaction declaration: {line}")
        payload, body, code, version = declaration.groups()
        if payload != f"{code.capitalize()}{version}":
            raise ValueError(f"incorrect payload name for {code}:{version}: {payload}")
        headers = list(re.finditer(
            rf"^Kennung:\s+{code}\s+Bezugssegment:[^\n]*\nVersion:\s+{version}\s*$",
            spec, re.M,
        ))
        if len(headers) != 1:
            raise ValueError(f"missing or ambiguous {code}:{version}")
        table = re.split(r"\n#{1,4} (?!\[Seite)", spec[headers[0].end():], maxsplit=1)[0]
        if table_rows(table) != [row.lower() for row in expected(body, code)]:
            raise ValueError(f"{code}:{version} differs from {body}: {table_rows(table)}")
        count += 1
    if count == 0:
        raise ValueError("no layout declarations found")
    print(f"Verified {count} transaction layout tables.")


if __name__ == "__main__":
    main()
