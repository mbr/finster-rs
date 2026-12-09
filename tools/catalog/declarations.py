"""Read the catalog macros in the wire-prefix segment modules."""

import re
from pathlib import Path

SEGMENTS = Path(__file__).resolve().parents[2] / "src/segments"


def catalog_declarations():
    """Yield the family and ordered boolean fields for each declared wire key."""
    macros = (
        r"\b(catalog_parameter_types|catalog_layouts)!\s*\{((?:[^{}]|\{[^{}]*\})*)\}"
    )
    row = r'(\w+)\s*,\s*"(H[A-Z]+)"\s*,\s*(\d+)\s*,\s*(.+)'
    seen = set()
    families = set()
    for source in sorted(SEGMENTS.glob("*.rs")):
        for macro, block in re.findall(macros, source.read_text()):
            for item in block.split(";"):
                item = item.strip()
                if not item or re.fullmatch(r"reference\s*=\s*(?:true|false)", item):
                    continue
                match = re.fullmatch(row, item, re.DOTALL)
                if not match:
                    raise ValueError(f"unrecognized catalog declaration: {item}")
                name, code, version, body = match.groups()
                key = code, version
                if key in seen or name != f"{code.capitalize()}{version}":
                    raise ValueError(f"duplicate or misnamed catalog payload: {item}")
                seen.add(key)
                fields = []
                if macro == "catalog_parameter_types":
                    family = "parameters"
                    group = re.fullmatch(r"\{([^{}]*)\}", body, re.DOTALL)
                    if not group:
                        raise ValueError(f"expected boolean field group: {item}")
                    fields = [f.strip() for f in group[1].split(",") if f.strip()]
                else:
                    path = re.match(r"catalog_(retention|turnover|sepa)::", body)
                    if not path:
                        raise ValueError(f"unrecognized catalog body: {item}")
                    family = path[1]
                families.add(family)
                yield key, family, fields
    if families != {"parameters", "retention", "turnover", "sepa"}:
        raise ValueError(f"incomplete catalog: found {sorted(families)}")
