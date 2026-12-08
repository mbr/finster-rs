"""Join chapter C bodies and appendix E references to the catalog dispatch tables."""

import csv
import json
import re
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUST = HERE.parents[1] / "src/catalog"


def dispatch():
    """Read exact pairs, never inferring versions by identifier or adjacency."""
    patterns = {
        "parameters": r'\w+V\d+, "(HI[A-Z]{3}S)", (\d+), \{',
        "retention": r'\w+ "(HI[A-Z]{3}S)" (\d+) \w+;',
        "turnover": r'\("(H[A-Z]+)", (\d+)\) =>',
        "sepa": r'\("(H[A-Z]+)", (\d+)\) =>',
    }
    result = {}
    for module, pattern in patterns.items():
        for pair in re.findall(pattern, (RUST / f"{module}.rs").read_text()):
            if pair in result:
                raise ValueError(f"duplicate dispatch: {pair}")
            result[pair] = module
    return result


def classify(pair, bodies, modules):
    """Describe catalog coverage, not the coverage of the entire crate."""
    if pair in modules:
        return "implemented", modules[pair]
    if pair[0] in {"HKSAL", "HISAL", "HISALS"}:
        return "excluded", "balance inquiry"
    if pair[0] == "HICANS":
        return "unresolved", "chapter C version conflicts with E.1"
    if not bodies:
        return "excluded", "index reference without matching body"
    if len(bodies) != 1:
        return "unresolved", "multiple definitions for key"
    fields = bodies[0]["rows"][1:]
    reasons = []
    if any(f["kind"] == "DEG" for f in fields):
        reasons.append("group")
    if any(f.get("status") == "C" for f in fields):
        reasons.append("conditional")
    if any(f.get("cardinality") != "1" for f in fields):
        reasons.append("repetition")
    return "not-in-catalog", "no verified catalog codec" + (
        ": " + ", ".join(reasons) if reasons else ""
    )


def report():
    """Emit one status per identified version and include source line references."""
    data = json.loads((HERE / "inventory.json").read_text())
    bodies, overview = defaultdict(list), defaultdict(list)
    for d in data["definitions"]:
        if d["kind"] == "Segment":
            bodies[d["code"], d["version"]].append(d)
    for entry in data["segment_summary_check"]["rows"]:
        for version in entry["versions"]:
            overview[entry["code"], version.strip()].append(entry["line"])
    implemented = dispatch()
    if missing := implemented.keys() - bodies.keys():
        raise ValueError(f"no segment table: {missing}")
    with (HERE / "coverage.tsv").open("w", newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(
            [
                "id",
                "version",
                "catalog_status",
                "reason_or_module",
                "definition_lines",
                "overview_lines",
            ]
        )
        for pair in sorted(bodies.keys() | overview.keys()):
            entries = bodies.get(pair, [])
            writer.writerow(
                [
                    *pair,
                    *classify(pair, entries, implemented),
                    ",".join(str(e["line"]) for e in entries),
                    ",".join(map(str, overview.get(pair, []))),
                ]
            )


if __name__ == "__main__":
    report()
