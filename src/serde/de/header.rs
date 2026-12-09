//! Supplies parsed header numbers alongside the original body deserializer.

use std::{fmt, marker::PhantomData};

use ::serde::{
    Deserialize, Deserializer,
    de::{DeserializeSeed, IntoDeserializer, SeqAccess, Visitor, value::SeqAccessDeserializer},
};

use super::{Error, Node, ParsedSegment, WithHeader};

/// Opts into context not carried by the body groups themselves.
pub(super) const MARKER: &str = "finster::serde::de::WithHeader";

/// Receives the reserved newtype's three positional fields.
struct HeaderVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for HeaderVisitor<T> {
    type Value = WithHeader<T>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a segment number, optional reference, and body")
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(self, de: D) -> Result<Self::Value, D::Error> {
        let (number, reference, body) = Deserialize::deserialize(de)?;
        Ok(WithHeader {
            number,
            reference,
            body,
        })
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for WithHeader<T> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_newtype_struct(MARKER, HeaderVisitor(PhantomData))
    }
}

/// Presents the three fields in order without consuming or copying body slots.
pub(super) fn visit<'de, V: Visitor<'de>>(
    segment: &'de ParsedSegment,
    visitor: V,
) -> Result<V::Value, Error> {
    let mut fields = Fields {
        segment,
        positions: 0..3,
    };
    let value = visitor.visit_newtype_struct(SeqAccessDeserializer::new(&mut fields))?;
    if !fields.positions.is_empty() {
        return Err(Error::Invalid("unconsumed header context"));
    }
    Ok(value)
}

/// Enumerates context fields separately from the positional body grammar.
struct Fields<'a> {
    /// Original parsed segment retaining binary notation.
    segment: &'a ParsedSegment,
    /// Remaining context fields.
    positions: std::ops::Range<u8>,
}

impl<'de> SeqAccess<'de> for Fields<'de> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        match self.positions.next() {
            Some(0) => seed.deserialize(self.segment.seg_num().into_deserializer()),
            Some(1) => seed.deserialize(Reference(self.segment.reference())),
            Some(2) => seed.deserialize(Node::Body(self.segment)),
            _ => return Ok(None),
        }
        .map(Some)
    }
}

/// Presents a parsed optional number without manufacturing a wire element.
struct Reference(Option<u16>);

impl<'de> Deserializer<'de> for Reference {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.0 {
            Some(number) => visitor.visit_some(number.into_deserializer()),
            None => visitor.visit_none(),
        }
    }

    ::serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any }
}

#[cfg(test)]
mod tests {
    use super::WithHeader;
    use crate::{
        parse_message,
        serde::{
            de::from_body,
            value::{Body, Element, Group},
        },
    };

    /// Checks real header values without losing physical body slots or binary tags.
    #[test]
    fn decodes_header_and_original_body() {
        let parsed = parse_message(b"HNTEST:23:1:4+@0@+'HNTEST:9:1+3'").expect("valid segments");
        let first = from_body::<WithHeader<Body>>(&parsed[0]).expect("referenced segment");
        assert_eq!((first.number, first.reference), (23, Some(4)));
        assert_eq!(
            first.body,
            Body(vec![Group(vec![Element::Binary(vec![])]), Group(vec![])])
        );
        let second = from_body::<WithHeader<(u16,)>>(&parsed[1]).expect("unreferenced segment");
        assert_eq!(
            (second.number, second.reference, second.body),
            (9, None, (3,))
        );
        assert!(from_body::<(WithHeader<u16>,)>(&parsed[1]).is_err());
    }
}
