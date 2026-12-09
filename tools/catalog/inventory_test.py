"""Regression checks against the bundled GV text. Run with python3 -B."""

import csv
import json
import re
import unittest
from pathlib import Path

import generate
import inventory


class SourceInventoryTest(unittest.TestCase):
    """Check reproducibility and coverage independently of the extractor's field grammar."""

    def test_boolean_group_dictionary_order(self):
        """Check compiled fields against numbered rows transcribed from the GV PDF."""
        with Path(__file__).with_name("bpd_groups.tsv").open(
            encoding="utf-8"
        ) as source:
            rows = csv.DictReader(source, delimiter="\t")
            expected = {
                (row["id"], int(row["version"])): row[
                    "boolean fields in PDF order"
                ].split()
                for row in rows
            }
        actual = {
            (code, version): fields
            for code, version, fields in generate.schemas(
                generate.SOURCE.read_text(encoding="utf-8")
            )
            if fields
        }
        self.assertEqual(actual, expected)

    def test_bundled_report(self):
        """Account for every typed table line, including split row numbers and scalar illustrations."""
        report = inventory.inventory()
        self.assertEqual(
            report,
            json.loads(
                Path(inventory.__file__)
                .with_suffix(".json")
                .read_text(encoding="utf-8")
            ),
        )
        definitions = report["definitions"]
        fields = {
            r["line"]: r
            for d in definitions
            for r in d.get("illustrative_rows", d["rows"])
        }
        lines = (
            (inventory.ROOT / inventory.SOURCE).read_text(encoding="utf-8").split("\n")
        )
        for i in range(
            lines.index("B. MEHRFACH VERWENDETE ELEMENTE"), lines.index("E.  ANLAGEN")
        ):
            if re.match(r"^\s*\d+\s+.*\sDEG?\s", lines[i]) or re.search(
                r"\sDEG?\s+.*\b[MOC]\s+\d+\b", lines[i]
            ):
                self.assertIn(i + 1, fields, lines[i])
        by_line = {r["line"]: r for r in definitions}
        account = fields[1773]
        self.assertEqual(by_line[account["format_candidates"][0]]["code"], "ktv")
        self.assertEqual(
            by_line[account["dictionary_candidates"][0]]["name"], account["name"]
        )
        self.assertEqual(fields[48039]["length"], "..256")
        self.assertIn("N: sonst", fields[1778]["restrictions"])
        check = report["segment_summary_check"]
        self.assertEqual([r["number"] for r in check["rows"]], list(range(1, 482)))
        self.assertEqual(
            len(check["body_only"]) + check["matched_pairs"],
            len(
                {
                    (d["code"], d["version"])
                    for d in definitions
                    if d["kind"] == "Segment"
                }
            ),
        )


if __name__ == "__main__":
    unittest.main()
