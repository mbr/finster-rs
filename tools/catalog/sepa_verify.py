"""Check single-payment catalog declarations against the bundled GV PDF using Poppler."""

import re
import subprocess
from pathlib import Path

from coverage import payload_modules

ROOT = Path(__file__).resolve().parents[2]
PDF = ROOT / "spec/FinTS_3.0_Messages_Geschaeftsvorfaelle.pdf"
ORDER = [
    "Segmentkopf 1 DEG M 1",
    "Kontoverbindung 1 DEG kti # M 1",
    "SEPA Descriptor 1 DE an ..256 M 1",
    "SEPA pain mes- 1 DE bin .. M 1",
]
KTI = [
    "IBAN 1 DE an ..34 O 1",
    "BIC 1 DE an ..11 O 1",
    "Konto-/Depotnum- 1 DE id # O 1",
    "Unterkontomerkmal 1 DE id # O 1",
    "Kreditinstitutsken- 1 DEG kik # O 1",
]
KIK = ["Länderkennzeichen 1 DE ctr # M 1", "Kreditinstitutscode 1 DE an ..30 C 1"]


def verify():
    """Compare field order, types, lengths, and cardinalities for each order."""
    expected = {
        key: ORDER for key, module in payload_modules().items() if module == "sepa"
    }
    if not expected:
        raise ValueError("Missing single order declarations")
    expected.update({("kti", "1"): KTI, ("kik", "1"): KIK})
    pdf = subprocess.check_output(["pdftotext", "-layout", PDF, "-"]).decode()
    for (sid, ver), rows in expected.items():
        start = re.search(
            rf"\bKennung:\s+{sid}\s+(?:Bezugssegment:\s+-\s+)?Version:\s+{ver}\b", pdf
        )
        if start is None:
            raise ValueError(f"Missing {sid}:{ver}")
        block = (
            pdf[start.end() :]
            .split("Belegungsrichtlinien", 1)[0]
            .split("B.3     Kontoverbindung", 1)[0]
        )
        fields = re.findall(
            r"(?m)^\s*\d+\s+(.+?\b1\s+(?:DE|DEG)\s+.*?\b[MOC]\s+1)\b", block
        )
        actual = [
            " ".join(field.split()).replace("Kontoverbindung in-", "Kontoverbindung")
            for field in fields
        ]
        if actual != rows:
            raise ValueError(f"{sid}:{ver}: {actual!r} != {rows!r}")
        print(
            f"{sid}:{ver} verified on PDF page {1 + pdf.count(chr(12), 0, start.start())}"
        )


if __name__ == "__main__":
    verify()
