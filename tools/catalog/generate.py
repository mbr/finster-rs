"""Compile complete BPD tables with a verified common prefix and simple parameter groups."""

import argparse
import hashlib
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "spec/FinTS_3.0_Messages_Geschaeftsvorfaelle.md"
OUTPUT = ROOT / "src/catalog/parameters.rs"
# The PDF fixture audit applies to this revision. A new source needs review.
REVIEWED = "c81e296b6e08224139e121f84d95e04a43de39b8d0038af462141f2396a8e22a"
EXCLUDED = {"HISALS", "HIKAZS", "HIKANS", "HICAZS", "HICANS"}


def compact(name):
    """Normalize layout hyphenation for dictionary lookup, not for wire data."""
    return re.sub(r"[\s-]", "", name).lower()


def identifier(name):
    """Transliterate a German dictionary label into a Rust identifier."""
    for char, replacement in zip("äöüßÄÖÜ", ["ae", "oe", "ue", "ss", "Ae", "Oe", "Ue"]):
        name = name.replace(char, replacement)
    return re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")


def tables(text):
    """Yield sections, joining code fences split by PDF pagination."""
    # Remove only the running page header, never scan past a closing fence.
    text = re.sub(
        r"^## \[Seite [^\n]+\n\n```text\n(?:(?!```)[^\n]+\n){0,4}[^\n]*Abschnitt:[^\n]*\n(?:anfordern\n)?",
        "\n```text\n",
        text,
        flags=re.MULTILINE,
    )
    for section in re.split(r"^### ", text, flags=re.MULTILINE):
        yield (
            section.partition("\n")[0],
            "\n".join(
                re.findall(r"```text\n(.*?)^```", section, re.DOTALL | re.MULTILINE)
            ),
        )


def rows(body):
    """Parse complete numbered rows and wrapped labels; reject unfamiliar columns."""
    result = []
    started = False
    for line in body.splitlines():
        if line.strip().startswith("Typ:") and started:
            break
        m = re.fullmatch(r"\s*(\d+)\s+(.+?)\s{2,}(?:(\d+)\s+)?(DEG?)\s+(.+?)\s*", line)
        if m:
            nr, label, version, kind, tail = m.groups()
            if int(nr) != len(result) + 1:
                return []
            result.append([label, version, kind, " ".join(tail.split())])
            started = True
        elif line.strip() and started:
            if not re.fullmatch(r"[\w äöüÄÖÜß/()-]+", line.strip()) or re.search(
                r"\s{2,}", line.strip()
            ):
                return []
            label = result[-1][0]
            result[-1][0] = (
                label.rstrip("-") + ("" if label.endswith("-") else " ") + line.strip()
            )
    return result


def schemas(text):
    """Match segment tables to versioned dictionary tables using both name and shape."""
    dictionary = {}
    segments = []
    for title, body in tables(text):
        v = re.search(r"^\s*Version:\s*(\d+)\s*$", body, re.MULTILINE)
        if not v:
            continue
        ver = int(v[1])
        key = re.search(r"^\s*Kennung:\s*(HI[A-Z]{3}S)\s*$", body, re.MULTILINE)
        if (
            key
            and key[1] not in EXCLUDED
            and re.search(r"Bezugssegment:\s+HKVVB\b", body)
        ):
            segments.append((key[1], ver, rows(body)))
        elif title.startswith("Parameter ") and re.search(r"Typ:\s*DEG\b", body):
            fields = rows(body)
            k = compact(title), ver
            dictionary[k] = fields if k not in dictionary else []
    for key, ver, fields in sorted(segments):
        prefix = [
            ("segmentkopf", "DEG", "M 1"),
            ("maximaleanzahlaufträge", "DE", "num ..3 M 1"),
            ("anzahlsignaturenmindestens", "DE", "num 1 M 1 0, 1, 2, 3"),
            ("sicherheitsklasse", "DE", "code 1 M 1 0, 1, 2, 3, 4"),
        ]
        if [(compact(n), t, s) for n, _, t, s in fields[:4]] != prefix:
            continue
        if len(fields) == 4:
            yield key, ver, []
        elif len(fields) == 5:
            name, version, kind, tail = fields[-1]
            group = dictionary.get((compact(name), int(version or 0)))
            if (
                kind == "DEG"
                and tail == "M 1"
                and group
                and all(
                    kind == "DE" and tail == "jn # M 1" for _, _, kind, tail in group
                )
            ):
                yield key, ver, [identifier(n) for n, *_ in group]


def generate(check):
    """Emit macro invocations carrying the version-specific types and field order."""
    out = [
        "//! Generated bank parameter bodies. Regenerate with `tools/catalog/generate.py`.",
        "use super::bpd::parameter_types;",
        "use crate::field::job::JobParameters;",
        "parameter_types! {",
    ]
    seen = set()
    source = SOURCE.read_bytes()
    if hashlib.sha256(source).hexdigest() != REVIEWED:
        raise ValueError("unreviewed business specification revision")
    for key, version, fields in schemas(source.decode("utf-8")):
        assert (key, version) not in seen
        seen.add((key, version))
        out.append(
            f'    {key.title()}{version}, "{key}", {version}, {{'
            + ", ".join(fields)
            + "};"
        )
    rust = subprocess.run(
        ["rustfmt", "--edition=2024", "--emit=stdout"],
        check=True,
        input="\n".join(out + ["}", ""]),
        text=True,
        capture_output=True,
    ).stdout
    if check:
        if OUTPUT.read_text() != rust:
            raise ValueError(f"generated file differs: {OUTPUT}")
    else:
        OUTPUT.parent.mkdir(parents=True, exist_ok=True)
        OUTPUT.write_text(rust)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="verify generated Rust without writing"
    )
    generate(parser.parse_args().check)
