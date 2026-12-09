"""Compile numbered business tables into checked, named Rust records (offline)."""

import csv
import hashlib
import json
import re
import subprocess
from dataclasses import replace
from pathlib import Path

import value_fixed
import value_records
from catalog_overrides import restrictions
from encode import encode_record
from model import Field, Group, Repeat, Scalar, usize
from overrides import GROUP_TARGETS, ROW_PATCHES, repair_definitions
from semantic import CLOSED_CODES, CODE_TYPES, SHARED_GROUPS, SHARED_TYPES

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
INVENTORY = ROOT / "tools/catalog/inventory.json"
RUST = ROOT / "src/schema/layouts.rs"
TYPES = {
    "an": "String",
    "txt": "String",
    "dig": "String",
    "num": "u64",
    "bin": "Vec<u8>",
    "dat": "Date",
    "tim": "Time",
    "jn": "bool",
    "vdat": "VirtualDate",
    "wrt": "Decimal",
    "cur": "CurrencyCode",
    "ctr": "CountryCode",
    "iban": "Iban",
    "bic": "Bic",
}
DERIVED = {
    "dat": "8",
    "tim": "6",
    "ctr": "3",
    "cur": "3",
    "id": "..30",
    "jn": "1",
    "wrt": "..15",
    "vdat": "8",
}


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
            if shared := SHARED_GROUPS.get(d["line"]):
                code, version, name, members = shared
                assert d["code"] == code and d["version"] == version
                assert [f.name for f in fields] == list(members)
                fields = [replace(f, name=members[f.name]) for f in fields]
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
        parser = {"id": "an", "code": "an"}.get(fmt, fmt)
        field = ident(r["name"])
        # GV shared account tables 1493/1548 and dictionary 36771-36797, 39882-39932.
        if fmt == "an" and r["version"] == "1":
            if field in {"iban", "iban_empfaenger", "iban_konto"} and length == "..34":
                parser = "iban"
            elif field in {"bic", "bic_konto"} and length == "..11":
                parser = "bic"
        domain = CLOSED_CODES.get((field, r["version"])) if fmt == "code" else None
        if domain:
            parser, dictionary = domain
            assert set(allowed) <= set(dictionary), (line, allowed, dictionary)
            if not allowed:
                allowed = tuple(dictionary)
        if fmt == "code" and not length and allowed:
            length = ".." + str(max(map(len, allowed)))
        require(
            (parser in TYPES or parser in CODE_TYPES)
            and re.fullmatch(r"(?:\.\.\d*|\d+)", length or ""),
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
            TYPES.get(parser, parser),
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


def record(name, fields, adapters=None):
    """Emit one compact declaration, consumed by a private Rust macro."""
    derive = "#[derive(::serde::Deserialize, ::serde::Serialize)] " if adapters else ""
    lines = [f"{'reader' if name in SHARED_TYPES else 'record'}!({derive}{name},"]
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
            reader = codec.kind
            if reader in CODE_TYPES or reader in {"ctr", "cur", "wrt"}:
                reader = "parsed"
            if reader in {"iban", "bic"}:
                reader = "parsed_an"
            expr = f"|c| scalar::{reader}({arg})"
        attr = adapters.attribute(name, field) if adapters else ""
        lines.append(f"    {attr}{field.name}: {field.ty} = {field.method}({args}, {expr});")
    return [*lines, ");"]


def main():
    """Regenerate concrete codecs, smoke test cases and the chapter C manifest."""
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
    references = {}
    adapters = value_fixed.Adapters()
    layouts, smoke_types, report = (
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
        name = code.title() + ver
        status, detail = "specialized", ""
        if (code, ver) not in specialized:
            try:
                compiler = Compiler(inv)
                require(d["rows"], d["line"], "empty segment table")
                header = "\n".join(source[d["line"] - 1 : d["rows"][0]["line"] - 1])
                (ref,) = re.findall(
                    r"^\s*Bezugssegment\s*:\s*(-|H[A-Z]{4,5})\s*$", header, re.MULTILINE
                )
                required = ref != "-"
                assert references.setdefault(name, required) == required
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
                    fixed = all(not f.repeat for f in fields)
                    layouts.extend(record(name, fields, adapters if fixed else None))
                    if not fixed:
                        layouts.extend(value_records.record(name, fields, segment=True))
                    layouts.extend(encode_record(name, fields, code, ver, required))
                    smoke_types.append(name)
                status = "generated"
            except Unsupported as e:
                status, detail = "unsupported", str(e)
        report.append(f"{code}\t{ver}\t{d['line']}\t{status}\t{detail}")
    prelude = """//! Named versioned layouts generated by `tools/schema/compile.py`.

use super::cursor::Cursor;
use super::{Error, VirtualDate, scalar};
use super::codes::{CustomerDecision, DirectDebitReturnReason, MaturityInstruction, ReceiptStatus, ScheduleUnit, SepaCancellation, StatementFormat, ThirdPartyRole};
use crate::field::{Amount, BankId, Bic, CountryCode, CurrencyCode, Decimal, Iban, NationalAccount, job::SecurityClass};
use crate::segments::SegmentPayload;
use crate::wire::{ParsedSegment, writer::{MessageWriter, SegmentWriter, WriteError}};
use jiff::civil::{Date, Time};

/// Reads a table in its schema context without adding methods to shared types.
trait ReadRecord: Sized {
    fn read(c: &mut Cursor<'_>) -> Result<Self, Error>;
}

/// Encodes flattened fields with their schema-specific widths and constraints.
trait WriteGroup {
    fn write_group(&self, g: &mut super::encode::Group<'_, '_>) -> Result<(), crate::wire::writer::WriteError>;
}

/// Implements the codec and reference rule for one exact segment table.
macro_rules! payload {
    ($name:ident, $code:literal, $ver:literal, $reference:literal, |$this:ident, $s:tt| $body:block) => {
        impl SegmentPayload for $name {
            type DecodeError = Error;
            const TYPE: &'static str = $code;
            const VERSION: u16 = $ver;

            fn accepts_reference(reference: Option<u16>) -> bool {
                reference.is_some() == $reference
            }

            fn write(&$this, out: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                let $s = &mut super::encode::Segment::new(out);
                $body
            }

            fn decode_body(segment: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                if segment.reference().is_some() != $reference {
                    return Err(Error("incorrect segment reference"));
                }
                let mut c = Cursor::new(segment);
                let value = Self::read(&mut c)?;
                c.finish()?;
                Ok(value)
            }
        }
        impl $name {
            /// Validates and appends the segment with the supplied header.
            pub fn encode(&self, out: &mut MessageWriter<'_>, number: u16, reference: Option<u16>) -> Result<(), WriteError> {
                if reference.is_some() != $reference {
                    return Err(WriteError::InvalidHeader);
                }
                out.append_with_reference(Self::TYPE, number, Self::VERSION, reference, |seg| self.write(seg))
            }
        }
    };
}

/// Declares the field types and their wire order together.
macro_rules! record {
    ($(#[$record_attr:meta])* $name:ident, $($(#[$attr:meta])* $field:ident: $ty:ty = $method:ident($($arg:expr),+);)*) => {
        $(#[$record_attr])*
        #[doc = concat!("Decoded `", stringify!($name), "` table.")]
        pub struct $name {
            $(#[doc = concat!("Table field `", stringify!($field), "`.")]
            $(#[$attr])*
            pub $field: $ty,)*
        }
        reader!($name, $($field: $ty = $method($($arg),+);)*);
    };
}

/// Implements the reader for a generated record or a shared field group.
macro_rules! reader {
    ($name:ident, $($field:ident: $ty:ty = $method:ident($($arg:expr),+);)*) => {
        impl ReadRecord for $name {
            fn read(c: &mut Cursor<'_>) -> Result<Self, Error> {
                let _ = &c;
                Ok(Self { $($field: c.$method($($arg),+)?,)* })
            }
        }
    };
}
"""
    output = [prelude, value_records.PRELUDE, value_fixed.PRELUDE, *adapters.declarations]
    for name in sorted(groups):
        output.extend(record(name, groups[name]))
        output.extend(encode_record(name, groups[name]))
        output.extend(value_records.record(name, groups[name], segment=False))
    output.extend(layouts)
    (HERE / "smoke_layouts.rs").write_text(
        "smoke_layouts!(\n" + "".join(f"    {name},\n" for name in smoke_types) + ")\n"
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
