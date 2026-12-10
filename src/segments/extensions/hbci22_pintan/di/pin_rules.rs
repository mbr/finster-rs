//! Job-specific TAN requirements (HBCI 2.2 PIN/TAN extension, page 66).

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use crate::{
    field::security::pins::OrderRule,
    serde::value::{Element, Group},
    wire::writer::{WireText, WriteError},
};

/// Checks an embedded segment identifier without requiring a known job.
fn identifier(id: &str) -> Result<(), WriteError> {
    if !id.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
        || id.ends_with(' ')
        || id.chars().any(char::is_lowercase)
    {
        return Err(WriteError::InvalidField("order identifier"));
    }
    WireText::an_required(id, 6, "order identifier").map(|_| ())
}

/// Writes all rules as alternating elements of one mandatory group.
pub(super) fn serialize<S: Serializer>(
    orders: &[OrderRule],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if orders.len() > 999 {
        return Err(ser::Error::custom("too many order rules"));
    }
    let mut fields = Vec::with_capacity(2 * orders.len());
    for order in orders {
        identifier(&order.segment).map_err(ser::Error::custom)?;
        fields.push(Element::Text(order.segment.clone()));
        fields.push(Element::Text(
            if order.tan_required { "J" } else { "N" }.into(),
        ));
    }
    Group(fields).serialize(serializer)
}

/// Reads complete identifier/flag pairs, preserving order and duplicates.
pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<OrderRule>, D::Error> {
    let Group(fields) = Group::deserialize(deserializer)?;
    if fields.len() > 2 * 999 {
        return Err(de::Error::custom("too many order rules"));
    }
    fields
        .chunks(2)
        .map(|pair| {
            let [Element::Text(segment), Element::Text(flag)] = pair else {
                return Err(de::Error::custom("incomplete order rule"));
            };
            identifier(segment).map_err(de::Error::custom)?;
            Ok(OrderRule {
                segment: segment.clone(),
                tan_required: match flag.as_str() {
                    "J" => true,
                    "N" => false,
                    _ => return Err(de::Error::custom("invalid TAN requirement")),
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::Dipins1;
    use crate::{parse_message, wire::writer::MessageWriter};

    /// Checks the published example and the mandatory group without any rules.
    #[test]
    fn round_trips_rule_group() {
        for (wire, count) in [
            (
                b"DIPINS:4:1:5+1+1+HKUEB:J:HKKAN:N:HKSUB:J:DKPAE:J:DKTLF:J'".as_slice(),
                5,
            ),
            (b"DIPINS:4:1:5+1+1+'", 0),
        ] {
            let segment = parse_message(wire).expect("segment")[0]
                .decode_as::<Dipins1>()
                .expect("rules");
            assert_eq!(segment.orders.len(), count);
            let mut encoded = Vec::new();
            MessageWriter::new(&mut encoded)
                .write_payload(4, Some(5), &segment)
                .expect("valid rules");
            assert_eq!(encoded, wire);
        }
    }

    /// Checks that incomplete declarations cannot silently change TAN policy.
    #[test]
    fn rejects_invalid_rules() {
        for wire in [
            b"DIPINS:4:1:5+1+1+HKUEB'".as_slice(),
            b"DIPINS:4:1:5+1+1+HKUEB:X'",
            b"DIPINS:4:1:5+1+1'",
            b"DIPINS:4:1+1+1+HKUEB:J'",
        ] {
            assert!(
                parse_message(wire).expect("framed segment")[0]
                    .decode_as::<Dipins1>()
                    .is_err()
            );
        }
    }
}
