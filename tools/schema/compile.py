"""Compile numbered business tables into checked, named Rust records (offline)."""

import csv
import hashlib
import json
import re
import subprocess
from pathlib import Path

from catalog_overrides import restrictions
from encode import encode_record
from model import Field, Group, Repeat, Scalar, usize
from overrides import GROUP_TARGETS, ROW_PATCHES, repair_definitions

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
INVENTORY = ROOT / "tools/catalog/inventory.json"
RUST = ROOT / "src/schema/layouts.rs"
TYPES = dict(
    an="String",
    txt="String",
    dig="String",
    num="u64",
    bin="Vec<u8>",
    dat="Date",
    tim="Time",
    jn="bool",
    vdat="VirtualDate",
    wrt="String",
    cur="String",
)
DERIVED = dict(
    dat="8", tim="6", ctr="3", cur="3", id="..30", jn="1", wrt="..15", vdat="8"
)


def ident(label):
    """Normalize printed hyphenation and transliterate for Rust identifiers."""
    label = label.lower().translate(
        str.maketrans({"ä": "ae", "ö": "oe", "ü": "ue", "ß": "ss"})
    )
    label = re.sub("[^a-z0-9]+", "_", label.replace("-", "")).strip("_")
    return (
        "feld_" + label
        if not label
        or label[0].isdigit()
        or label in {"type", "in", "as", "ref", "self", "mod"}
        else label
    )


class Unsupported(ValueError):
    """A source row cannot be interpreted without an additional verified rule."""


def require(condition, line, reason):
    """Fail closed and retain the failing row's source location."""
    if not condition:
        raise Unsupported(f"{line}: {reason}")


class Compiler:
    """Collect only group records reachable from a successfully compiled segment."""

    def __init__(self, inv):
        self.defs = {d["line"]: d for d in inv["definitions"]}
        self.shared = {
            d["code"]: d
            for d in self.defs.values()
            if d["kind"] == "Mehrfach verwendetes Element"
        }
        self.groups = {}
        self.cache = {}

    def group(self, r):
        """Resolve an exact-version named definition or an explicit shared format."""
        line, fmt = r["line"], r.get("format")
        if line in GROUP_TARGETS:
            d = self.defs[GROUP_TARGETS[line]]
        else:
            candidates = r.get("dictionary_candidates", [])
            d = self.defs[candidates[0]] if len(candidates) == 1 else None
            if not d or not d["rows"]:
                alias = d and d.get("format")
                code = fmt or alias
                require(
                    not alias or alias == code,
                    line,
                    "dictionary format contradicts row",
                )
                d = self.shared.get(code)
                require(
                    d and (alias == code or d["version"] == r["version"]),
                    line,
                    f"unresolved {r['name']} v{r['version']} ({code})",
                )
        if not d["rows"] and d.get("format") in self.shared:
            d = self.shared[d["format"]]
        require(d["rows"], line, "group without member table")
        if line in {23800, 23982}:
            # Both transaction tables require a strictly positive btg.
            assert d["line"] == 1401 and r["restrictions"].startswith(">0")
            value, currency = d["rows"]
            d = dict(
                d,
                line="positive-btg",
                name="Positiver Betrag",
                rows=[dict(value, positive=True), currency],
            )
        name = (
            "".join(w.capitalize() for w in ident(d["name"]).split("_"))
            + "V"
            + str(d["version"])
        )
        if d["line"] not in self.cache:
            fields, width = self.fields(d["rows"], segment=False)
            if name in self.groups and self.groups[name] != fields:
                name += "L" + str(d["line"])
            self.groups[name] = fields
            self.cache[d["line"]] = name, width
        name, width = self.cache[d["line"]]
        return name, Group(name), width

    def scalar(self, r):
        """Select a shared parser with byte length and unambiguous inline code set."""
        fmt, length, line = r.get("format"), r.get("length"), r["line"]
        if length == "#":
            length = DERIVED.get(fmt)
        allowed, minimum, maximum = restrictions(r)
        if fmt == "code" and not length and allowed:
            length = ".." + str(max(map(len, allowed)))
        parser = {"id": "an", "code": "an", "ctr": "dig"}.get(fmt, fmt)
        require(
            parser in TYPES and re.fullmatch(r"(?:\.\.\d*|\d+)", length or ""),
            line,
            f"unknown scalar {fmt} {length}",
        )
        lo = ("0" if fmt == "bin" else "1") if length.startswith("..") else length
        hi = length.removeprefix("..")
        reader = "positive" if r.get("positive") else parser
        if minimum is not None or maximum is not None:
            assert parser == "num"
            reader = "bounded"
        return (
            TYPES[parser],
            Scalar(
                reader,
                int(lo),
                int(hi) if hi else None,
                tuple(allowed),
                minimum,
                maximum,
            ),
            1,
        )

    def fields(self, rows, segment):
        """Check numbering, cardinalities and static nested-group boundaries."""
        out, width, used = [], 0, set()
        for i, original in enumerate(rows):
            r = original | ROW_PATCHES.get(original["line"], {})
            line, card, status = r["line"], r.get("cardinality"), r.get("status")
            require(
                r["number"] == rows[0]["number"] + i,
                line,
                "nonconsecutive field numbers",
            )
            if segment and i == 0:
                require(
                    ident(r["name"]) == "segmentkopf"
                    and r["kind"] == "DEG"
                    and status == "M"
                    and card == "1",
                    line,
                    "unknown header",
                )
                continue
            require(status in {"M", "O", "C"}, line, f"unknown status {status}")
            group = (
                r["kind"] == "DEG"
                or r.get("format") in self.shared
                and line in GROUP_TARGETS
            )
            ty, codec, span = self.group(r) if group else self.scalar(r)
            optional = status != "M"
            field_width = 1 if segment else span
            repeat = None
            if card == "1":
                method = "optional" if optional else "required"
                if optional:
                    ty = f"Option<{ty}>"
            else:
                match = re.fullmatch(r"(?:(?:0|1)?(?:\.\.|-))?(\d+|n)", card or "")
                require(match, line, f"unrecognized cardinality {card}")
                interior = i != len(rows) - 1
                require(
                    not interior or (optional and match[1] != "n"),
                    line,
                    "nonterminal repeat without optional fixed capacity",
                )
                require(span or segment, line, "variable-width nested repetition")
                ty, method = f"Vec<{ty}>", "slots" if interior else "list"
                repeat = Repeat(
                    0 if optional else 1, None if match[1] == "n" else int(match[1])
                )
                span = (span or 1) * int(match[1]) if interior else None
            require(
                span or segment or i == len(rows) - 1,
                line,
                "nonterminal variable-width group",
            )
            width = width + span if span and width is not None else None
            field = ident(r["name"])
            require(field not in used, line, "duplicate field name")
            used.add(field)
            out.append(Field(field, ty, method, field_width, repeat, codec))
        return out, width


def record(name, fields):
    """Emit one compact declaration, consumed by a private Rust macro."""
    lines = [f"record!({name},"]
    for field in fields:
        args = usize(field.width)
        if repeat := field.repeat:
            args += f", {repeat.lo}, {usize(repeat.hi)}"
        codec = field.codec
        if isinstance(codec, Group):
            expr = f"{codec.name}::read"
        else:
            binary = str(codec.kind == "bin").lower()
            arg = f"scalar::field(c, {binary}, {codec.rust_constraints})?"
            if codec.kind == "bounded":
                lo, hi = codec.rust_bounds
                arg += f", {lo}, {hi}"
            expr = f"|c| scalar::{codec.kind}({arg})"
        lines.append(f"    {field.name}: {field.ty} = {field.method}({args}, {expr});")
    return [*lines, ");"]


def main():
    """Regenerate registrations and a complete chapter C disposition manifest."""
    inv = json.loads(INVENTORY.read_text())
    assert (
        hashlib.sha256((ROOT / inv["source"]).read_bytes()).hexdigest() == inv["sha256"]
    )
    specialized = {
        (r["segment_id"], r["version"])
        for r in csv.DictReader((HERE / "specialized.tsv").open(), delimiter="\t")
    }
    repair_definitions(inv["definitions"])
    seen = {}
    source = (ROOT / inv["source"]).read_text().splitlines()
    no_reference = set()
    layouts, registrations, report = (
        [],
        [],
        ["segment_id\tversion\tline\tstatus\tdetail"],
    )
    groups = {}
    for d in sorted(
        (d for d in inv["definitions"] if d["kind"] == "Segment"),
        key=lambda d: (d["code"], int(d["version"])),
    ):
        code, ver = d["code"], d["version"]
        name = code.title() + "V" + ver
        status, detail = "specialized", ""
        if (code, ver) not in specialized:
            try:
                compiler = Compiler(inv)
                require(d["rows"], d["line"], "empty segment table")
                header = "\n".join(source[d["line"] - 1 : d["rows"][0]["line"] - 1])
                (ref,) = re.findall(
                    r"^\s*Bezugssegment\s*:\s*(-|H[A-Z]{4,5})\s*$", header, re.M
                )
                if ref == "-" and code.startswith("HI"):
                    no_reference.add((code, ver))
                assert ref == "-" or code.startswith("HI")
                fields, _ = compiler.fields(d["rows"], segment=True)
                for g, items in compiler.groups.items():
                    require(
                        g not in groups or groups[g] == items,
                        d["line"],
                        f"conflicting group name {g}",
                    )
                groups.update(compiler.groups)
                if name in seen:
                    assert fields == seen[name], f"conflicting declarations of {name}"
                else:
                    seen[name] = fields
                    layouts.extend(record(name, fields))
                    layouts.extend(encode_record(name, fields, code, ver))
                    registrations.append((code, ver, name))
                status = "generated"
            except Unsupported as e:
                status, detail = "unsupported", str(e)
        report.append(f"{code}\t{ver}\t{d['line']}\t{status}\t{detail}")
    prelude = """//! Named versioned layouts generated by `tools/schema/compile.py`.

use super::cursor::Cursor;
use super::{Body, Error, VirtualDate, scalar};
use crate::wire::ParsedSegment;
use jiff::civil::{Date, Time};

/// Declares the field types and their wire order together.
macro_rules! record {
    ($name:ident, $($field:ident: $ty:ty = $method:ident($($arg:expr),+);)*) => {
        #[doc = concat!("Decoded `", stringify!($name), "` table.")]
        pub struct $name {
            $(#[doc = concat!("Table field `", stringify!($field), "`.")]
            pub $field: $ty,)*
        }
        impl $name {
            fn read(c: &mut Cursor<'_>) -> Result<Self, Error> {
                let _ = &c;
                Ok(Self { $($field: c.$method($($arg),+)?,)* })
            }
        }
    };
}
"""
    output = [prelude]
    for name in sorted(groups):
        output.extend(record(name, groups[name]))
        output.extend(encode_record(name, groups[name]))
    output.extend(layouts)
    output.extend(
        [
            "",
            "/// Exact business pairs implemented by the generated fallback.",
            "pub const LAYOUTS: &[(&str, u16)] = &[",
        ]
    )
    output.extend(f'    ("{code}", {ver}),' for code, ver, _ in registrations)
    exceptions = " | ".join(f'("{code}", {ver})' for code, ver in sorted(no_reference))
    output.extend(
        [
            "];",
            "",
            "/// Applies the printed reference requirement for a registered layout.",
            "pub(super) fn requires_reference(code: &str, version: u16) -> bool {",
            f'    code.starts_with("HI") && !matches!((code, version), {exceptions})',
        ]
    )
    output.extend(
        [
            "}",
            "",
            "/// Selects a single table before reading any fields.",
            "pub(super) fn decode(s: &ParsedSegment) -> Result<Option<Body>, Error> {",
            "    let mut c = Cursor::new(s);",
            "    let value = match (s.seg_type(), s.version()) {",
        ]
    )
    output.extend(
        f'        ("{code}", {ver}) => Body(Box::new({name}::read(&mut c)?)),'
        for code, ver, name in registrations
    )
    output.extend(
        [
            "        _ => return Ok(None),",
            "    };",
            "    if requires_reference(s.seg_type(), s.version()) != s.reference().is_some() {",
            '        return Err(Error("incorrect segment reference"));',
            "    }",
            "    c.finish()?;",
            "    Ok(Some(value))",
            "}",
            "",
        ]
    )
    RUST.write_text("\n".join(output))
    subprocess.run(
        [
            "rustfmt",
            "--edition=2024",
            "--config",
            "group_imports=StdExternalCrate",
            "--config",
            "imports_granularity=Crate",
            str(RUST),
        ],
        check=True,
    )
    (HERE / "coverage.tsv").write_text("\n".join(report) + "\n")


if __name__ == "__main__":
    main()
