"""Derive fixed-position segment records with shared contextual field adapters."""

from model import Scalar
from value_records import mapping


PRELUDE = r"""
/// Maps one group-valued field of a fixed-arity segment at the Serde boundary.
trait FixedField {
    /// Typed value of a present occurrence.
    type Item;
    /// A scalar for simple rows, a physical group for composite fields.
    type Wire: ::serde::Serialize + ::serde::de::DeserializeOwned;
    /// Checks the field's domain and local constraints.
    fn read(wire: Self::Wire) -> Result<Self::Item, Error>;
    /// Applies canonical formatting and checks the same local constraints.
    fn write(v: &Self::Item) -> Result<Self::Wire, Error>;

    /// Reads a mandatory position.
    fn required<'de, D: ::serde::Deserializer<'de>>(d: D) -> Result<Self::Item, D::Error> {
        let g = ::serde::Deserialize::deserialize(d)?;
        Self::read(g).map_err(::serde::de::Error::custom)
    }
    /// Reads an optional position without treating an empty frame as absent.
    fn optional<'de, D: ::serde::Deserializer<'de>>(d: D) -> Result<Option<Self::Item>, D::Error> {
        let g = <Option<Self::Wire> as ::serde::Deserialize>::deserialize(d)?;
        g.map(Self::read).transpose().map_err(::serde::de::Error::custom)
    }
    /// Emits a mandatory position.
    fn put<S: ::serde::Serializer>(v: &Self::Item, s: S) -> Result<S::Ok, S::Error> {
        let g = Self::write(v).map_err(::serde::ser::Error::custom)?;
        ::serde::Serialize::serialize(&g, s)
    }
    /// Emits an optional position, leaving omission handling to the serializer.
    fn maybe<S: ::serde::Serializer>(v: &Option<Self::Item>, s: S) -> Result<S::Ok, S::Error> {
        match v { Some(v) => Self::put(v, s), None => s.serialize_none() }
    }
}

/// Defines one occurrence codec, shared across matching field descriptions.
macro_rules! fixed_field {
    ($name:ident, $ty:ty, text scalar($read:ident, $write:ident $(.$access:ident)?, $($arg:expr),+)) => {
        struct $name;
        impl FixedField for $name {
            type Item = $ty;
            type Wire = String;
            fn read(s: String) -> Result<Self::Item, Error> {
                value_scalar::decode::$read(&value::Element::Text(s), $($arg),+)
            }
            fn write(v: &Self::Item) -> Result<String, Error> {
                match value_scalar::encode::$write(v$(.$access())?, $($arg),+)? {
                    value::Element::Text(s) => Ok(s),
                    _ => Err(Error("expected text")),
                }
            }
        }
    };
    ($name:ident, $ty:ty, $put:ident $kind:ident($($arg:tt)*)) => {
        struct $name;
        impl FixedField for $name {
            type Item = $ty;
            type Wire = value::Group;
            fn read(group: value::Group) -> Result<Self::Item, Error> {
                if group.0.iter().all(|v| matches!(v, value::Element::Omitted)) {
                    return Err(Error("empty group"));
                }
                let mut c = value_cursor::Cursor::group(&group);
                let read: fn(&mut value_cursor::Cursor<'_>) -> Result<Self::Item, Error> = value_reader!($kind($($arg)*));
                let v = read(&mut c)?;
                c.finish()?;
                Ok(v)
            }
            fn write(v: &Self::Item) -> Result<value::Group, Error> {
                let mut out = value_cursor::Group::default();
                value_put!(out, $put, v, $kind($($arg)*))?;
                Ok(out.finish())
            }
        }
    };
}
"""


class Adapters:
    """Intern contextual adapters across versions and segment families."""

    def __init__(self):
        self.names = {}
        self.declarations = []

    def attribute(self, segment, field):
        """Select the field's codec and its required or optional entry points."""
        ty = field.ty[7:-1] if field.method == "optional" else field.ty
        row = field.codec
        if isinstance(row, Scalar) and row.kind == "jn" and not row.allowed:
            assert row.lo == row.hi == 1
            return ""
        key = (ty, row)
        if key not in self.names:
            name = "Row" + segment + "".join(w.capitalize() for w in field.name.split("_"))
            self.names[key] = name
            codec = mapping(field.codec, True)
            if isinstance(field.codec, Scalar) and field.codec.kind not in {"bin", "txt"}:
                codec = "text " + codec.removeprefix("put ")
            self.declarations.append(f"fixed_field!({name}, {ty}, {codec});")
        name = self.names[key]
        writer = "put" if field.method == "required" else "maybe"
        return f'#[serde(serialize_with = "{name}::{writer}", deserialize_with = "{name}::{field.method}")] '
