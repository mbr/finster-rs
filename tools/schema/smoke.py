"""Generate synthetic structural examples, not independent specification evidence."""

import csv
import json

from compile import HERE, INVENTORY, Compiler, repair_definitions
from model import Group


def scalar(codec, seed, sparse):
    """Construct an ASCII wire token with the requested scalar shape."""
    kind, lo = codec.kind, codec.lo
    hi = codec.hi if codec.hi is not None else 2**31
    choices = codec.allowed
    digit = str(1 + seed % 9)
    if kind == "bounded":
        low = max(codec.minimum or 0, 10 ** (lo - 1) if lo > 1 else 0)
        high = min(
            codec.maximum if codec.maximum is not None else 2**64 - 1,
            10 ** min(hi, 20) - 1,
        )
        if low > high:
            raise ValueError(f"no representable number: {codec}")
        if not choices:
            return str(low + seed % (high - low + 1))
        choices = [c for c in choices if low <= int(c) <= high]
        if not choices:
            raise ValueError(f"no allowed number: {codec}")
    if choices:
        return choices[seed % len(choices)]
    if kind == "bin":
        n = max(lo, min(hi, 0 if sparse else 5))
        return f"@{n}@" + ("+:'?@" * ((n + 4) // 5))[:n]
    if kind in {"an", "txt", "iban", "bic"}:
        return chr(ord("A") + seed % 26) * max(lo, 1)
    if kind in {"dig", "num", "ctr"}:
        return digit * max(lo, 1)
    return {
        "dat": "20000229",
        "tim": "235959",
        "vdat": "20000231",
        "jn": "JN"[seed % 2],
        "cur": "XXX",
        "wrt": digit + ",1",
        "positive": digit + ",1",
    }[kind]


def positions(fields, groups, seed, sparse, segment=False):
    """Construct flattened positions; nested DEGs retain their final padding."""
    result = []
    for i, field in enumerate(fields):
        method, repeat, codec = field.method, field.repeat, field.codec
        width = field.width or 0
        count = 1
        if repeat:
            count = max(repeat.lo, min(2, repeat.hi) if repeat.hi is not None else 2)
        if sparse and (
            (method == "optional" and i % 2 == 1)
            or (repeat and repeat.lo == 0 and i % 2 == 1)
        ):
            count = 0
        for j in range(count):
            k = seed + i + j + 1
            if isinstance(codec, Group):
                group = groups[codec.name]
                parts = positions(group, groups, k, sparse)
                if not any(parts):
                    parts = positions(group, groups, k, False)
                if segment:
                    result.append(":".join(trim(parts)))
                else:
                    result.extend(p or "" for p in parts)
            else:
                result.append(scalar(codec, k, sparse))
        if method == "slots":
            assert repeat is not None and repeat.hi is not None
            result.extend([None] * ((repeat.hi - count) * width))
        elif not count and method == "optional":
            result.extend([None] * width)
    return result


def trim(parts):
    """Drop only trailing outer omissions, never explicit nested padding."""
    while parts and parts[-1] is None:
        parts.pop()
    return [p or "" for p in parts]


def main():
    """Write canonical messages for each distinct generated registration."""
    inv = json.loads(INVENTORY.read_text())
    repair_definitions(inv["definitions"])
    definitions = {d["line"]: d for d in inv["definitions"]}
    fixtures = ["# Synthetic schema smoke messages; not normative examples."]
    seen = set()
    with (HERE / "coverage.tsv").open() as manifest:
        for row in csv.DictReader(manifest, delimiter="\t"):
            code, ver = key = row["segment_id"], row["version"]
            if row["status"] != "generated" or key in seen:
                continue
            seen.add(key)
            compiler = Compiler(inv)
            rows = definitions[int(row["line"])]["rows"]
            fields, _ = compiler.fields(rows, segment=True)
            header = f"{code}:3:{ver}"
            if code.startswith("HI") and code != "HISZT":
                header += ":1"
            variants = []
            for sparse in (False, True):
                body = trim(positions(fields, compiler.groups, 0, sparse, segment=True))
                variants.append("+".join([header, *body]) + "'")
            fixtures.extend(dict.fromkeys(variants))
    (HERE / "smoke.txt").write_text("\n".join(fixtures) + "\n", encoding="ascii")


if __name__ == "__main__":
    main()
