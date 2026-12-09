"""Generate physical Serde record mappings from checked schema fields."""

from model import Group, usize
from semantic import CODE_TYPES, SHARED_TYPES


PRELUDE = r"""
use crate::serde::value;
use super::{value_cursor, value_scalar};

/// Maps a checked table to its physical positions without handling a header.
trait ValueRecord: Sized {
    /// Collects either body groups or flattened components.
    type Writer: Default;
    /// Reads fields at the current position in declaration order.
    fn read_value(c: &mut value_cursor::Cursor<'_>) -> Result<Self, Error>;
    /// Writes fields in declaration order, deferring optional gaps.
    fn write_value(&self, out: &mut Self::Writer) -> Result<(), Error>;
}

/// Selects the contextual reader for a single occurrence.
macro_rules! value_reader {
    (group($ty:ident)) => { <$ty as ValueRecord>::read_value };
    (scalar($read:ident, $write:ident $(.$access:ident)?, $($arg:expr),+)) => {
        |c| value_scalar::decode::$read(c.element()?, $($arg),+)
    };
}

/// Appends a single occurrence at the appropriate separator depth.
macro_rules! value_put {
    ($out:ident, $put:ident, $v:expr, group($ty:ident)) => {
        $out.$put(|g| <$ty as ValueRecord>::write_value($v, g))
    };
    ($out:ident, $put:ident, $v:expr, scalar($read:ident, $write:ident $(.$access:ident)?, $($arg:expr),+)) => {
        $out.$put(|g| g.push(value_scalar::encode::$write(($v)$(.$access())?, $($arg),+)?))
    };
}

/// Retains unused fixed-capacity positions only before another field.
macro_rules! value_pad {
    (slots, $out:ident, $unused:expr, $width:expr) => { $out.skip(($unused) * $width) };
    (list, $out:ident, $unused:expr, $width:expr) => {};
}

/// Applies the field's cardinality and width before writing its occurrences.
macro_rules! value_field {
    ($out:ident, $field:expr, required($width:expr) $put:ident $($codec:tt)+) => {
        value_put!($out, $put, &$field, $($codec)+)?;
    };
    ($out:ident, $field:expr, optional($width:expr) $put:ident $($codec:tt)+) => {
        if let Some(v) = &$field {
            value_put!($out, $put, v, $($codec)+)?;
        } else {
            $out.skip($width);
        }
    };
    ($out:ident, $field:expr, $method:ident($width:expr, $lo:expr, $hi:expr) $put:ident $($codec:tt)+) => {
        value_cursor::count($field.len(), $lo, $hi)?;
        for v in &$field {
            value_put!($out, $put, v, $($codec)+)?;
        }
        value_pad!($method, $out, $hi - $field.len(), $width);
    };
}

/// Implements both directions from one description of field order and constraints.
macro_rules! value_record {
    ($name:ident, $writer:ident, $(
        $field:ident: $method:ident($($pos:expr),+) $put:ident $kind:ident($($arg:tt)*);
    )*) => {
        impl ValueRecord for $name {
            type Writer = value_cursor::$writer;
            fn read_value(c: &mut value_cursor::Cursor<'_>) -> Result<Self, Error> {
                let _ = &c;
                Ok(Self { $($field: c.$method($($pos),+, value_reader!($kind($($arg)*)))?,)* })
            }
            fn write_value(&self, out: &mut Self::Writer) -> Result<(), Error> {
                let _ = &out;
                $(value_field!(out, self.$field, $method($($pos),+) $put $kind($($arg)*));)*
                Ok(())
            }
        }
    };
}

/// Delegates the Serde boundary to a physical container of the appropriate depth.
macro_rules! value_serde {
    ($name:ident, $physical:ident, $cursor:ident) => {
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let mut out = <Self as ValueRecord>::Writer::default();
                self.write_value(&mut out).map_err(::serde::ser::Error::custom)?;
                ::serde::Serialize::serialize(&out.finish(), serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let physical = <value::$physical as ::serde::Deserialize>::deserialize(deserializer)?;
                let mut c = value_cursor::Cursor::$cursor(&physical);
                let value = Self::read_value(&mut c).map_err(::serde::de::Error::custom)?;
                c.finish().map_err(::serde::de::Error::custom)?;
                Ok(value)
            }
        }
    };
}
"""


def mapping(codec, segment):
    """Select physical insertion depth and the two contextual codec operations."""
    if isinstance(codec, Group):
        put = "put" if segment else "nested"
        return f"{put} group({codec.name})"
    read = write = codec.kind
    constraints = codec.rust_constraints
    if read in CODE_TYPES or read in {"cur", "ctr"}:
        read, write = "parsed", "an.as_str"
    elif read in {"iban", "bic"}:
        read, write = "parsed_an", "an.as_str"
    elif read == "wrt":
        read = "parsed"
    elif read == "bounded":
        lo, hi = codec.rust_bounds
        constraints += f", {lo}..={hi}"
    return f"put scalar({read}, {write}, {constraints})"


def descriptor(field, segment):
    """Describe one field's physical span, cardinality and scalar or group codec."""
    positions = [usize(field.width)]
    if repeat := field.repeat:
        positions.extend([str(repeat.lo), usize(repeat.hi)])
    codec = mapping(field.codec, segment)
    return f"    {field.name}: {field.method}({', '.join(positions)}) {codec};"


def record(name, fields, segment):
    """Emit record conversions, retaining existing Serde mappings on shared types."""
    writer = "Segment" if segment else "Group"
    lines = [f"value_record!({name}, {writer},"]
    lines.extend(descriptor(field, segment) for field in fields)
    lines.append(");")
    if name not in SHARED_TYPES:
        args = "Body, new" if segment else "Group, group"
        lines.append(f"value_serde!({name}, {args});")
    return lines
