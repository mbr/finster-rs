"""Emit encode methods from the same checked field descriptions used to decode."""

from model import Group, usize
from semantic import CODE_TYPES


def emit_value(codec, value):
    """Select a shared scalar writer or descend into a flattened group."""
    if isinstance(codec, Group):
        return f"{value}.write_group(g)"
    arg = f"&{value}" if value.startswith("self.") else value
    if codec.kind in {"iban", "bic", "cur", "ctr"} or codec.kind in CODE_TYPES:
        return f"g.an({value}.as_str(), {codec.rust_constraints})"
    span = ""
    if codec.kind == "bounded":
        minimum, maximum = codec.rust_bounds
        span = f", {minimum}..={maximum}"
    return f"g.{codec.kind}({arg}, {codec.rust_constraints}{span})"


def emit_fields(fields, nested):
    """Write present positions immediately, deferring holes until the next value."""
    for field in fields:
        codec, method = field.codec, field.method
        value = f"self.{field.name}"
        put = "nested" if nested and isinstance(codec, Group) else "put"
        if method == "required":
            yield f"s.{put}(|g| {emit_value(codec, value)})?;"
        elif method == "optional":
            yield f"if let Some(v) = &{value} {{ s.{put}(|g| {emit_value(codec, 'v')})?; }} else {{ s.skip({usize(field.width)}); }}"
        elif method in {"list", "slots"}:
            assert field.repeat is not None
            hi, width = field.repeat.hi, field.width
            yield f"super::encode::count({value}.len(), {field.repeat.lo}, {usize(hi)})?;"
            yield f"for v in &{value} {{ s.{put}(|g| {emit_value(codec, 'v')})?; }}"
            if method == "slots":
                assert width is not None and hi is not None
                span = (
                    f"({hi} - {value}.len()) * {width}"
                    if width != 1
                    else f"{hi} - {value}.len()"
                )
                yield f"s.skip({span});"
        else:
            raise ValueError(f"unknown cardinality: {method}")


def encode_record(name, fields, code=None, ver=None):
    """Emit a private DEG serializer or a complete registered segment serializer."""
    body = list(emit_fields(fields, nested=code is None))
    if code is None:
        return [
            f"impl WriteGroup for {name} {{",
            "    fn write_group(&self, s: &mut super::encode::Group<'_, '_>) -> Result<(), crate::wire::writer::WriteError> {",
            *("        " + line for line in body),
            "        Ok(())",
            "    }",
            "}",
        ]
    return [
        f"impl super::Layout for {name} {{",
        "    fn encode(&self, out: &mut crate::wire::writer::MessageWriter<'_>, number: u16, reference: Option<u16>) -> Result<(), crate::wire::writer::WriteError> {",
        f'        super::encode::segment(out, "{code}", {ver}, number, reference, |{"s" if body else "_"}| {{',
        *("            " + line for line in body),
        "            Ok(())",
        "        })",
        "    }",
        "}",
    ]
