//! Positional deserialization of an already parsed FinTS segment body.

use ::serde::{
    Deserializer,
    de::{DeserializeOwned, DeserializeSeed, SeqAccess, Visitor},
};

use super::Error;
use crate::wire::{ParsedSegment, writer::WireText};

mod header;

/// Opts into the parsed segment's numbering when deserializing a body at the root.
pub struct WithHeader<T> {
    /// Number of this segment in its message.
    pub number: u16,
    /// Referenced segment number, when supplied by the sender.
    pub reference: Option<u16>,
    /// Body decoded with the ordinary FinTS deserializer.
    pub body: T,
}

/// Deserializes body groups in wire order, optionally with [`WithHeader`].
///
/// Binary fields require framing retained by [`crate::parse_message`].
/// Segments constructed with [`ParsedSegment::from_raw`] lack this metadata.
pub fn from_body<T: DeserializeOwned>(segment: &ParsedSegment) -> Result<T, Error> {
    T::deserialize(Node::Body(segment))
}

/// A position in the parsed body, including a possibly omitted trailing slot.
#[derive(Clone, Copy)]
enum Node<'a> {
    /// All body groups following the header.
    Body(&'a ParsedSegment),
    /// A single positional group.
    Group(&'a ParsedSegment, usize),
    /// A single element of a group.
    Element(&'a ParsedSegment, usize, usize),
}

impl<'a> Node<'a> {
    /// Addresses a child without assuming the slot exists on the wire.
    fn child(self, index: usize) -> Result<Self, Error> {
        match self {
            Self::Body(s) => Ok(Self::Group(s, index)),
            Self::Group(s, g) => Ok(Self::Element(s, g, index)),
            Self::Element(..) => Err(Error::Invalid("unexpected nested aggregate")),
        }
    }

    /// Checks arity before exposing the first slot as a scalar.
    fn scalar(self, binary: bool) -> Result<&'a [u8], Error> {
        match self {
            Self::Body(s) if s.deg(1).is_none() => Self::Group(s, 0).scalar(binary),
            Self::Group(s, g) if s.deg(g).is_some_and(|group| group.0.len() == 1) => {
                Self::Element(s, g, 0).scalar(binary)
            }
            Self::Element(s, g, e) if s.is_binary(g, e) == binary => s
                .de(g, e)
                .filter(|bytes| binary || !bytes.is_empty())
                .ok_or(Error::Invalid("missing required element")),
            _ => Err(Error::Invalid("invalid scalar shape or framing")),
        }
    }

    /// Recognizes omission without confusing empty binary data with absence.
    fn absent(self) -> bool {
        match self {
            Self::Body(s) => s.deg(1).is_none() && Self::Group(s, 0).absent(),
            Self::Group(s, g) => s.deg(g).is_none_or(|d| {
                d.0.is_empty() || (d.0.len() == 1 && Self::Element(s, g, 0).absent())
            }),
            Self::Element(s, g, e) => s
                .de(g, e)
                .is_none_or(|v| v.is_empty() && !s.is_binary(g, e)),
        }
    }

    /// Decodes canonical unpadded Latin-1 `an` text.
    fn text(self) -> Result<String, Error> {
        let text: String = self
            .scalar(false)?
            .iter()
            .copied()
            .map(char::from)
            .collect();
        if text.trim_matches(' ') != text || WireText::an(&text).is_err() {
            return Err(Error::Invalid("invalid alphanumeric text"));
        }
        Ok(text)
    }

    /// Supplies declared positions, including omitted trailing optional slots.
    fn aggregate<V: Visitor<'a>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        match self {
            Self::Body(s) if s.deg(len).is_none() => (),
            Self::Group(s, g) if s.de(g, len).is_none() => (),
            _ => return Err(Error::Invalid("invalid aggregate shape or arity")),
        }
        let mut slots = Slots {
            parent: self,
            indices: 0..len,
        };
        let value = visitor.visit_seq(&mut slots)?;
        if !slots.indices.is_empty() {
            return Err(Error::Invalid("unconsumed positional fields"));
        }
        Ok(value)
    }
}

/// Iterates fixed schema positions rather than guessing types from wire data.
struct Slots<'a> {
    /// Container owning the slots.
    parent: Node<'a>,
    /// Remaining declared positions.
    indices: std::ops::Range<usize>,
}

impl<'de> SeqAccess<'de> for Slots<'de> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        self.indices
            .next()
            .map(|i| seed.deserialize(self.parent.child(i)?))
            .transpose()
    }
}

/// Exposes only positions physically present under the body marker.
struct Physical<'a>(Node<'a>);

/// Traverses the parsed positions without synthesizing absent fields.
struct PhysicalSlots<'a> {
    /// Sequence being visited.
    parent: Node<'a>,
    /// Next physical index.
    index: usize,
}

impl PhysicalSlots<'_> {
    /// Tests for another real group or element.
    fn remaining(&self) -> bool {
        match self.parent {
            Node::Body(s) => s.deg(self.index).is_some(),
            Node::Group(s, g) => s.de(g, self.index).is_some(),
            Node::Element(..) => false,
        }
    }
}

impl<'de> SeqAccess<'de> for PhysicalSlots<'de> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        if !self.remaining() {
            return Ok(None);
        }
        let child = self.parent.child(self.index)?;
        self.index += 1;
        seed.deserialize(Physical(child)).map(Some)
    }
}

impl<'de> Deserializer<'de> for Physical<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let Node::Element(s, g, e) = self.0 else {
            return Err(Error::Invalid("expected physical sequence"));
        };
        let bytes = s
            .de(g, e)
            .ok_or(Error::Invalid("missing physical element"))?;
        if s.is_binary(g, e) {
            return visitor.visit_borrowed_bytes(bytes);
        }
        if bytes.is_empty() {
            return visitor.visit_unit();
        }
        let text: String = bytes.iter().copied().map(char::from).collect();
        WireText::txt_untrimmed(&text).map_err(|_| Error::Invalid("invalid FinTS text"))?;
        visitor.visit_string(text)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if matches!(self.0, Node::Element(..)) {
            return Err(Error::Invalid("expected physical element"));
        }
        let mut slots = PhysicalSlots {
            parent: self.0,
            index: 0,
        };
        let result = visitor.visit_seq(&mut slots)?;
        if slots.remaining() {
            return Err(Error::Invalid("unconsumed physical slots"));
        }
        Ok(result)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        if name == super::value::GROUP && matches!(self.0, Node::Group(..)) {
            visitor.visit_newtype_struct(self)
        } else {
            Err(Error::Invalid("unexpected physical newtype"))
        }
    }

    ::serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct tuple tuple_struct map struct enum identifier ignored_any }
}

/// Parses unsigned decimal scalars directly into the requested width.
macro_rules! unsigned {
    ($method:ident, $visit:ident) => {
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            let digits = self.scalar(false)?;
            if !digits.iter().all(u8::is_ascii_digit) || (digits.len() > 1 && digits[0] == b'0') {
                return Err(Error::Invalid("invalid unsigned decimal"));
            }
            let value = std::str::from_utf8(digits)
                .ok()
                .and_then(|s| s.parse().ok())
                .ok_or(Error::Invalid("unsigned decimal overflow"))?;
            visitor.$visit(value)
        }
    };
}

impl<'de> Deserializer<'de> for Node<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Invalid("unsupported FinTS payload type"))
    }

    ::serde::forward_to_deserialize_any! { i8 i16 i32 i64 i128 f32 f64 seq map enum identifier ignored_any }

    unsigned!(deserialize_u8, visit_u8);
    unsigned!(deserialize_u16, visit_u16);
    unsigned!(deserialize_u32, visit_u32);
    unsigned!(deserialize_u64, visit_u64);
    unsigned!(deserialize_u128, visit_u128);

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_bool(match self.scalar(false)? {
            b"J" => true,
            b"N" => false,
            _ => return Err(Error::Invalid("invalid boolean")),
        })
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_string(self.text()?)
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_string(visitor)
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let text = self.text()?;
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => visitor.visit_char(c),
            _ => Err(Error::Invalid("expected single character")),
        }
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_borrowed_bytes(self.scalar(true)?)
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if self.absent() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        if name == header::MARKER {
            let Self::Body(segment) = self else {
                return Err(Error::Invalid("header context requires a segment body"));
            };
            return header::visit(segment, visitor);
        }
        if name == super::value::GROUP {
            if !matches!(self, Node::Group(s,g) if s.deg(g).is_some()) {
                return Err(Error::Invalid("expected physical group"));
            }
            return visitor.visit_newtype_struct(Physical(self));
        }
        if name == super::value::BODY {
            if !matches!(self, Node::Body(_)) {
                return Err(Error::Invalid("physical body must be at the root"));
            }
            return visitor.visit_newtype_struct(Physical(self));
        }
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Self::Body(s) if s.deg(0).is_none() => visitor.visit_unit(),
            _ => Err(Error::Invalid("expected empty body")),
        }
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_tuple<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        self.aggregate(len, visitor)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.aggregate(len, visitor)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.aggregate(fields.len(), visitor)
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use ::serde::{Deserialize, de::DeserializeOwned};

    use super::{Error, from_body};
    use crate::parse_message;

    /// Decodes a single test segment, failing the test on invalid wire syntax.
    fn decode<T: DeserializeOwned>(wire: &[u8]) -> Result<T, Error> {
        let parsed = parse_message(wire).expect("valid FinTS fixture");
        from_body(&parsed[0])
    }

    /// Positional body containing both a composite and scalar groups.
    #[derive(Debug, Deserialize, PartialEq)]
    struct Body {
        /// Group with an interior and a trailing omitted component.
        fields: (String, Option<u8>, bool, Option<String>),
        /// Interior omitted group.
        missing: Option<u16>,
        /// Framed scalar. `CString` requests bytes via Serde.
        data: Option<CString>,
        /// Canonical unsigned integer.
        number: u16,
        /// Trailing omitted group.
        tail: Option<String>,
    }

    #[test]
    fn decodes_positions_latin1_and_empty_binary() {
        let body: Body = decode(b"HNTEST:1:1+Gr\xfc?+e::N++@0@+256'").expect("valid body");
        assert_eq!(
            body,
            Body {
                fields: ("Gr\u{fc}+e".into(), None, false, None),
                missing: None,
                data: Some(CString::default()),
                number: 256,
                tail: None,
            }
        );
    }

    #[test]
    fn rejects_surplus_at_each_level_and_missing_required_fields() {
        type Pair = ((u8, Option<bool>), String);
        for wire in [
            &b"HNTEST:1:1+0:J:+s'"[..],
            b"HNTEST:1:1+0:J+s+'",
            b"HNTEST:1:1+0:J+s:'",
            b"HNTEST:1:1+0:J'",
            b"HNTEST:1:1+:J+s'",
        ] {
            assert!(decode::<Pair>(wire).is_err());
        }
        assert!(decode::<(String,)>(b"HNTEST:1:1+@9@sensitive'").is_err());
        assert_eq!(
            decode::<((Option<u8>, Option<bool>),)>(b"HNTEST:1:1'").expect("omitted group"),
            ((None, None),)
        );
    }

    #[test]
    fn checks_types_without_disclosing_data() {
        for digits in ["+01", "+256", "+-1", "+?+1", "+@1@1", "+secret"] {
            let wire = format!("HNTEST:1:1{digits}'");
            let error = decode::<(u8,)>(wire.as_bytes()).expect_err("invalid u8");
            assert!(!format!("{error:?} {error}").contains("secret"));
        }
        assert!(decode::<(bool,)>(b"HNTEST:1:1+j'").is_err());
        assert!(decode::<(CString,)>(b"HNTEST:1:1+plain'").is_err());
        assert!(decode::<(String,)>(b"HNTEST:1:1+\x00'").is_err());
    }
}
