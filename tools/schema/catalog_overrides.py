"""Translate local scalar value restrictions from the bundled FinTS 3.0 GV tables.

Presence clauses depend on sibling fields, BPDs, or dialog state. They are
not value sets. Do not scan prose or examples for numbers to accept as codes.
"""

import re

from catalog_code_domains import VERIFIED_CODES

# A status label starts a new clause, including in a wrapped restriction cell.
_PRESENCE = re.compile(r"(?:^|[\s;])(?:M|O|C|N)\s*:")
# GV pp. 152, 376: inclusive decimal code intervals may appear beside literals.
_INTERVAL = re.compile(r"([0-9]+)\s*-\s*([0-9]+)")
_TOKEN = re.compile(r"[A-Za-z0-9]+")
_COMPARISON = re.compile(
    r"(>=|<=|>|<|\N{LESS-THAN OR EQUAL TO}|\N{GREATER-THAN OR EQUAL TO})\s*([0-9]+)"
)


def _enum(text):
    """Expand a full table cell of literals or small decimal ranges."""
    if not text or not ("," in text or _INTERVAL.fullmatch(text)):
        return []
    values = []
    for token in map(str.strip, text.split(",")):
        if m := _INTERVAL.fullmatch(token):
            lo, hi = map(int, m.groups())
            if (
                lo > hi
                or hi - lo > 100
                or any(str(i) != s for i, s in zip((lo, hi), m.groups()))
            ):
                raise ValueError(f"unreviewed code interval: {text!r}")
            values.extend(str(n) for n in range(lo, hi + 1))
        elif _TOKEN.fullmatch(token):
            values.append(token)
        else:
            # This is not a literal set (e.g. illustrative DTAZV codes in prose).
            return []
    return values


def restrictions(row):
    """Return allowed wire spellings and inclusive numeric bounds, if known."""
    fmt = row.get("format")
    text = _PRESENCE.split(row.get("restrictions") or "", maxsplit=1)[0].strip(" ;")
    allowed = _enum(text) if fmt in {"num", "an", "code", "dig"} else []
    if verified := VERIFIED_CODES.get(row["line"]):
        if allowed and not set(verified).issubset(allowed):
            raise ValueError(f"conflicting reviewed code domain at line {row['line']}")
        allowed = verified

    # GV pp. 39, 606: these are limits on the value, not its encoded width.
    if fmt == "num" and (m := _COMPARISON.fullmatch(text)):
        op, n = m[1], int(m[2])
        if op in {">", ">=", "\N{GREATER-THAN OR EQUAL TO}"}:
            return allowed, n + int(op == ">"), None
        return allowed, None, n - int(op == "<")
    return allowed, None, None
