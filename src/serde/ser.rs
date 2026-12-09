//! Serializes positional Serde values into FinTS segment bodies.

use ::serde::ser::{
    Impossible, Serialize, SerializeSeq, SerializeStruct, SerializeTuple, SerializeTupleStruct,
    Serializer,
};

use super::Error;
use crate::wire::writer::{WireText, write_binary};

/// Encodes one body, including group separators but no header or terminator.
///
/// Root struct and tuple fields each occupy a group. Within a group, struct
/// and tuple fields occupy individual elements. Use `None` for omissions and
/// `serialize_bytes` for transparent data. Text uses nonempty, space-trimmed
/// FinTS `an`; integers must be unsigned. Variable-length sequences require
/// schema information and are not mapped to repetitions.
pub fn to_body<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, Error> {
    let mut body = Body::default();
    value.serialize(Encoder {
        body: &mut body,
        level: Level::Root,
    })?;
    Ok(body.out)
}

/// Holds separators until a present element requires them.
#[derive(Default)]
struct Body {
    /// Encoded prefix through the last present element.
    out: Vec<u8>,
    /// Group separators preceding the next element.
    groups: usize,
    /// Element separators within the current group.
    elements: usize,
}

impl Body {
    /// Opens a group, dropping any omitted tail of the preceding group.
    fn start_group(&mut self) {
        self.groups += 1;
        self.elements = 0;
    }
}

/// Distinguishes the two positional separators and their scalar leaves.
#[derive(Clone, Copy)]
enum Level {
    /// The entire segment body.
    Root,
    /// A single root field.
    Group,
    /// A single field of a group.
    Element,
}

/// Encodes a value at a known position in the wire grammar.
struct Encoder<'a> {
    /// Output and deferred separators.
    body: &'a mut Body,
    /// Positional context for scalar and compound values.
    level: Level,
}

impl<'a> Encoder<'a> {
    /// Commits separators and yields the output for a present scalar.
    fn element(self) -> &'a mut Vec<u8> {
        if matches!(self.level, Level::Root) {
            self.body.start_group();
        }
        self.body
            .out
            .extend(std::iter::repeat_n(b'+', self.body.groups));
        self.body
            .out
            .extend(std::iter::repeat_n(b':', self.body.elements));
        self.body.groups = 0;
        self.body.elements = 1;
        &mut self.body.out
    }

    /// Encodes the next field at its structural depth.
    fn field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let level = match self.level {
            Level::Root => {
                self.body.start_group();
                Level::Group
            }
            Level::Group => Level::Element,
            Level::Element => return Err(Error::Invalid("unexpected nested aggregate")),
        };
        value.serialize(Encoder {
            body: self.body,
            level,
        })
    }

    /// Accepts compound values only where their width is unambiguous.
    fn compound(self) -> Result<Self, Error> {
        if matches!(self.level, Level::Element) {
            return Err(Error::Invalid("unexpected nested aggregate"));
        }
        Ok(self)
    }
}

/// Writes canonical unsigned decimal numbers without intermediate allocation.
macro_rules! unsigned {
    ($($method:ident: $ty:ty),+) => {$(
        fn $method(self, value: $ty) -> Result<(), Error> {
            self.element().extend_from_slice(itoa::Buffer::new().format(value).as_bytes());
            Ok(())
        }
    )+};
}

/// Rejects Serde shapes without an unambiguous FinTS mapping.
macro_rules! unsupported {
    ($($method:ident($($arg:ty),*) => $result:ty);+ $(;)?) => {$(
        fn $method(self, $(_: $arg),*) -> Result<$result, Error> {
            Err(Error::Invalid("unsupported FinTS value type"))
        }
    )+};
}

impl Serializer for Encoder<'_> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Impossible<(), Error>;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Impossible<(), Error>;
    type SerializeMap = Impossible<(), Error>;
    type SerializeStruct = Self;
    type SerializeStructVariant = Impossible<(), Error>;

    unsigned!(serialize_u8: u8, serialize_u16: u16, serialize_u32: u32, serialize_u64: u64, serialize_u128: u128);
    unsupported! {
        serialize_i8(i8) => (); serialize_i16(i16) => (); serialize_i32(i32) => ();
        serialize_i64(i64) => (); serialize_i128(i128) => ();
        serialize_f32(f32) => (); serialize_f64(f64) => ();
        serialize_seq(Option<usize>) => Self::SerializeSeq;
        serialize_map(Option<usize>) => Self::SerializeMap;
        serialize_unit_variant(&'static str, u32, &'static str) => ();
        serialize_tuple_variant(&'static str, u32, &'static str, usize) => Self::SerializeTupleVariant;
        serialize_struct_variant(&'static str, u32, &'static str, usize) => Self::SerializeStructVariant;
    }

    fn serialize_bool(self, value: bool) -> Result<(), Error> {
        self.element().push(if value { b'J' } else { b'N' });
        Ok(())
    }

    fn serialize_str(self, value: &str) -> Result<(), Error> {
        if value.trim_matches(' ').is_empty() {
            return Err(Error::Invalid("empty FinTS text"));
        }
        WireText::an(value)
            .map_err(|_| Error::Invalid("invalid FinTS text"))?
            .write_escaped(self.element());
        Ok(())
    }

    fn serialize_char(self, value: char) -> Result<(), Error> {
        self.serialize_str(value.encode_utf8(&mut [0; 4]))
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<(), Error> {
        write_binary(value, self.element());
        Ok(())
    }

    fn serialize_none(self) -> Result<(), Error> {
        if matches!(self.level, Level::Element) {
            self.body.elements += 1;
        }
        Ok(())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Error> {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Error> {
        match self.level {
            Level::Root => Ok(()),
            _ => Err(Error::Invalid("expected empty body")),
        }
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        self.serialize_unit()
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        if name == super::value::GROUP {
            if !matches!(self.level, Level::Group) {
                return Err(Error::Invalid("expected physical group position"));
            }
            self.body
                .out
                .extend(std::iter::repeat_n(b'+', self.body.groups));
            self.body.groups = 0;
            return value.serialize(Physical {
                out: &mut self.body.out,
                level: Level::Group,
                first: true,
            });
        }
        if name == super::value::BODY {
            if !matches!(self.level, Level::Root) {
                return Err(Error::Invalid("physical body must be at the root"));
            }
            return value.serialize(Physical {
                out: &mut self.body.out,
                level: Level::Root,
                first: true,
            });
        }
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), Error> {
        Err(Error::Invalid("unsupported FinTS value type"))
    }

    fn serialize_tuple(self, _: usize) -> Result<Self, Error> {
        self.compound()
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        self.compound()
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        self.compound()
    }
}

/// Writes explicit separators only under the physical body marker.
struct Physical<'a> {
    /// Target body buffer.
    out: &'a mut Vec<u8>,
    /// Expected sequence or leaf.
    level: Level,
    /// Whether a group has emitted no elements yet.
    first: bool,
}

impl Physical<'_> {
    /// Requires exactly two sequence boundaries before a scalar.
    fn leaf(&self) -> Result<(), Error> {
        if matches!(self.level, Level::Element) {
            Ok(())
        } else {
            Err(Error::Invalid("expected physical sequence"))
        }
    }
}

impl Serializer for Physical<'_> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Self;
    type SerializeTuple = Impossible<(), Error>;
    type SerializeTupleStruct = Impossible<(), Error>;
    type SerializeTupleVariant = Impossible<(), Error>;
    type SerializeMap = Impossible<(), Error>;
    type SerializeStruct = Impossible<(), Error>;
    type SerializeStructVariant = Impossible<(), Error>;

    unsupported! {
        serialize_i8(i8) => (); serialize_i16(i16) => (); serialize_i32(i32) => ();
        serialize_i64(i64) => (); serialize_i128(i128) => ();
        serialize_u8(u8) => (); serialize_u16(u16) => (); serialize_u32(u32) => ();
        serialize_u64(u64) => (); serialize_u128(u128) => ();
        serialize_f32(f32) => (); serialize_f64(f64) => (); serialize_char(char) => ();
        serialize_bool(bool) => (); serialize_none() => (); serialize_unit_struct(&'static str) => ();
        serialize_map(Option<usize>) => Self::SerializeMap;
        serialize_tuple(usize) => Self::SerializeTuple;
        serialize_struct(&'static str, usize) => Self::SerializeStruct;
        serialize_tuple_struct(&'static str, usize) => Self::SerializeTupleStruct;
        serialize_unit_variant(&'static str, u32, &'static str) => ();
        serialize_tuple_variant(&'static str, u32, &'static str, usize) => Self::SerializeTupleVariant;
        serialize_struct_variant(&'static str, u32, &'static str, usize) => Self::SerializeStructVariant;
    }
    fn serialize_some<T: Serialize + ?Sized>(self, _: &T) -> Result<(), Error> {
        Err(Error::Invalid("unexpected physical option"))
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        if name == super::value::GROUP && matches!(self.level, Level::Group) {
            value.serialize(self)
        } else {
            Err(Error::Invalid("unexpected physical newtype"))
        }
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), Error> {
        Err(Error::Invalid("unexpected physical variant"))
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, Error> {
        if matches!(self.level, Level::Element) {
            Err(Error::Invalid("expected physical element"))
        } else {
            Ok(self)
        }
    }
    fn serialize_str(self, s: &str) -> Result<(), Error> {
        self.leaf()?;
        if s.is_empty() {
            return Err(Error::Invalid("empty FinTS text"));
        }
        WireText::txt_untrimmed(s)
            .map_err(|_| Error::Invalid("invalid FinTS text"))?
            .write_escaped(self.out);
        Ok(())
    }
    fn serialize_unit(self) -> Result<(), Error> {
        self.leaf()
    }
    fn serialize_bytes(self, bytes: &[u8]) -> Result<(), Error> {
        self.leaf()?;
        write_binary(bytes, self.out);
        Ok(())
    }
}

impl SerializeSeq for Physical<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let level = match self.level {
            Level::Root => {
                self.out.push(b'+');
                Level::Group
            }
            Level::Group => {
                if !self.first {
                    self.out.push(b':');
                }
                Level::Element
            }
            Level::Element => return Err(Error::Invalid("unexpected nested sequence")),
        };
        self.first = false;
        value.serialize(Physical {
            out: self.out,
            level,
            first: true,
        })
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeTuple for Encoder<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.field(value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeTupleStruct for Encoder<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.field(value)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeStruct for Encoder<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.field(value)
    }
    fn skip_field(&mut self, _: &'static str) -> Result<(), Error> {
        self.field(&None::<()>)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use ::serde::{Serialize, Serializer};

    use super::to_body;

    /// Models a transparent data element rather than a sequence of numbers.
    struct Binary<'a>(&'a [u8]);

    impl Serialize for Binary<'_> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.serialize_bytes(self.0)
        }
    }

    /// Checks omission runs within groups and across group boundaries.
    #[test]
    fn emits_only_separators_required_by_later_values() {
        let missing = None::<u8>;
        let body = (
            missing,
            (true, missing, "  \u{e4}+'@:?? ", missing),
            missing,
            (missing, 0u32, false, missing),
            missing,
        );
        assert_eq!(
            to_body(&body).expect("body"),
            b"++J::\xe4?+?'?@?:????++:0:N"
        );
        assert!(
            to_body(&(missing, (missing, missing)))
                .expect("empty body")
                .is_empty()
        );
    }

    /// Checks omission callbacks issued by a derived struct serializer.
    #[test]
    fn preserves_skipped_struct_fields() {
        /// Two fields sharing the same positional context.
        #[derive(Serialize)]
        struct Fields {
            /// A skipped interior position.
            #[serde(skip_serializing_if = "Option::is_none")]
            absent: Option<u16>,
            /// A populated position following an omission.
            value: u16,
        }
        let fields = Fields {
            absent: None,
            value: 42,
        };
        assert_eq!(to_body(&fields).expect("body fields"), b"++42");
        assert_eq!(to_body(&(fields,)).expect("group fields"), b"+:42");
    }

    /// Checks that transparent data commits its position even when empty.
    #[test]
    fn distinguishes_empty_binary_and_omissions() {
        let body = (Binary(b"\xff+'"), None::<u8>, Binary(b""));
        assert_eq!(to_body(&body).expect("binary body"), b"+@3@\xff+'++@0@");
    }

    /// Checks errors do not silently coerce or reveal payloads.
    #[test]
    fn rejects_invalid_text_and_ambiguous_shapes() {
        let err = to_body(&"sensitive\u{100}").expect_err("outside Latin-1");
        assert!(!err.to_string().contains("sensitive"));
        assert!(to_body(&"invalid\x01").is_err());
        assert!(to_body(&"  ").is_err());
        assert!(to_body(&vec![1u8]).is_err());
        assert!(to_body(&(((1u8, 2u8),),)).is_err());
    }
}
