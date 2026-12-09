//! Physical FinTS values for layouts that manage their own positional schema.

use std::fmt;

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};

/// Identifies the physical sequence protocol at the body boundary.
pub(super) const BODY: &str = "finster::serde::value::Body";

/// Identifies a physical group within a positional body.
pub(super) const GROUP: &str = "finster::serde::value::Group";

/// Ordered physical groups, including explicitly omitted trailing groups.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename = "finster::serde::value::Body")]
pub struct Body(pub Vec<Group>);

/// Ordered elements. An explicitly empty group decodes as an empty vector.
/// A group containing just one omission has the same wire representation.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename = "finster::serde::value::Group")]
pub struct Group(pub Vec<Element>);

/// A physical element with its original text or binary notation.
#[derive(Clone, Eq, PartialEq)]
pub enum Element {
    /// Nonempty Latin-1 text with escapes resolved and whitespace intact.
    Text(String),
    /// Length-framed bytes, possibly empty.
    Binary(Vec<u8>),
    /// An empty slot in a composite group.
    Omitted,
}

impl fmt::Debug for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text(_) => "Text(..)",
            Self::Binary(_) => "Binary(..)",
            Self::Omitted => "Omitted",
        })
    }
}

impl Serialize for Element {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text(s) => serializer.serialize_str(s),
            Self::Binary(b) => serializer.serialize_bytes(b),
            Self::Omitted => serializer.serialize_unit(),
        }
    }
}

/// Receives the framing-selected primitive from the physical deserializer.
struct ElementVisitor;

impl Visitor<'_> for ElementVisitor {
    type Value = Element;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a physical FinTS element")
    }
    fn visit_str<E>(self, value: &str) -> Result<Element, E> {
        Ok(Element::Text(value.to_owned()))
    }
    fn visit_string<E>(self, value: String) -> Result<Element, E> {
        Ok(Element::Text(value))
    }
    fn visit_bytes<E>(self, value: &[u8]) -> Result<Element, E> {
        Ok(Element::Binary(value.to_vec()))
    }
    fn visit_unit<E>(self) -> Result<Element, E> {
        Ok(Element::Omitted)
    }
}

impl<'de> Deserialize<'de> for Element {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ElementVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::{Body, Element, Group};
    use crate::{
        parse_message,
        serde::{de::from_body, ser::to_body},
    };

    #[test]
    fn preserves_physical_slots_and_framing() {
        let wire = b"HNTEST:1:1++: \xfc?+?:?'?@??\r\n :@0@:@3@+:?::++'";
        let segments = parse_message(wire).expect("parsed fixture");
        let body: Body = from_body(&segments[0]).expect("physical body");
        assert_eq!(
            body,
            Body(vec![
                Group(vec![]),
                Group(vec![
                    Element::Omitted,
                    Element::Text(" \u{fc}+:'@?\r\n ".into()),
                    Element::Binary(vec![]),
                    Element::Binary(b"+:?".to_vec()),
                    Element::Omitted,
                    Element::Omitted
                ]),
                Group(vec![]),
                Group(vec![])
            ])
        );
        assert_eq!(
            to_body(&body).expect("encoded body"),
            &wire[10..wire.len() - 1]
        );
    }

    #[test]
    fn physical_group_commits_its_slots_in_a_fixed_body() {
        type Mixed = (Option<u8>, Group, bool, Group);
        let wire = b"HNTEST:1:1++: padded ::+J+'";
        let segments = parse_message(wire).expect("parsed fixture");
        let body: Mixed = from_body(&segments[0]).expect("mixed body");
        assert_eq!(
            body.1.0,
            [
                Element::Omitted,
                Element::Text(" padded ".into()),
                Element::Omitted,
                Element::Omitted
            ]
        );
        assert_eq!(body.3, Group::default());
        assert_eq!(to_body(&body).expect("mixed encoding"), b"++: padded ::+J+");
        let missing = parse_message(b"HNTEST:1:1++: padded ::+J'").expect("parsed fixture");
        assert!(from_body::<Mixed>(&missing[0]).is_err());
    }

    #[test]
    fn rejects_invalid_text_without_disclosure() {
        let body = Body(vec![Group(vec![
            Element::Text("secret\x01".into()),
            Element::Binary(b"secret".to_vec()),
        ])]);
        let err = to_body(&body).expect_err("control character");
        assert!(!format!("{body:?} {err} {err:?}").contains("secret"));
        let segments = parse_message(b"HNTEST:1:1+secret\xa0'").expect("parsed fixture");
        assert!(from_body::<Body>(&segments[0]).is_err());
        assert!(to_body(&(Body::default(),)).is_err());
    }
}
