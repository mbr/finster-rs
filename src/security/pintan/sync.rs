//! ChipTAN generator synchronization orders and bank parameters.

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use super::{Hitsys1, Hktsy1, check_reference, optional, wire_secret};
use crate::{
    field::job::{JobParameters, SecurityClass},
    security::{SecurityError, groups, number, read_job, shape, text},
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Decodes an optional card identifier without conflating binary and omission.
fn card_id(s: &ParsedSegment, g: usize) -> Result<Option<Secret<String>>, SecurityError> {
    if s.deg(g).is_some() {
        shape(s, g, 0, 1)?;
    }
    Ok(optional(s, g, 0, 30)?.map(Secret::new))
}

/// Decodes a mandatory bank parameter of format `jn`.
fn flag(s: &ParsedSegment, d: usize) -> Result<bool, SecurityError> {
    match (s.is_binary(3, d), s.de(3, d)) {
        (false, Some(b"J")) => Ok(true),
        (false, Some(b"N")) => Ok(false),
        _ => Err(SecurityError::Field("synchronization parameter flag")),
    }
}

/// Checks an optional identifier before writing it.
fn wire_id(id: &Option<Secret<String>>) -> Result<Option<WireText<'_>>, WriteError> {
    id.as_ref()
        .map(|s| wire_secret(s, 30, "card identifier"))
        .transpose()
}

impl Hktsy1 {
    /// Checks synchronization field limits before exposing or accepting values.
    fn validate_fields(&self) -> Result<(), WriteError> {
        if self.atc > 99_999 {
            return Err(WriteError::InvalidField("ATC"));
        }
        wire_secret(&self.tan, 99, "TAN")?;
        wire_id(&self.card_number)?;
        wire_id(&self.card_sequence)?;
        Ok(())
    }
}

impl Serialize for Hktsy1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate_fields().map_err(S::Error::custom)?;
        (
            self.atc,
            self.tan.reveal(),
            self.card_number.as_ref().map(Secret::reveal),
            self.card_sequence.as_ref().map(Secret::reveal),
        )
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hktsy1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (atc, tan, card, sequence) =
            <(u32, String, Option<String>, Option<String>)>::deserialize(deserializer)?;
        let order = Self {
            atc,
            tan: Secret::new(tan),
            card_number: card.map(Secret::new),
            card_sequence: sequence.map(Secret::new),
        };
        order.validate_fields().map_err(D::Error::custom)?;
        Ok(order)
    }
}

impl Serialize for Hitsys1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (
            self.header.max_orders(),
            self.header.min_signatures(),
            self.header.security_class,
            (self.require_card_number, self.require_card_sequence),
        )
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hitsys1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (orders, signatures, class, (require_card_number, require_card_sequence)) =
            <(u16, u8, SecurityClass, (bool, bool))>::deserialize(deserializer)?;
        Ok(Self {
            header: JobParameters::new(orders, signatures, class).map_err(D::Error::custom)?,
            require_card_number,
            require_card_sequence,
        })
    }
}

impl SegmentPayload for Hktsy1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HKTSY";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference::<Self>(s)?;
        groups(s, 2, 4)?;
        shape(s, 0, 1, 1)?;
        shape(s, 1, 1, 1)?;
        Ok(Self {
            atc: number(s, 0, 0, 5)?,
            tan: Secret::new(text(s, 1, 0, 99)?),
            card_number: card_id(s, 2)?,
            card_sequence: card_id(s, 3)?,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if self.atc > 99_999 {
            return Err(WriteError::InvalidField("ATC"));
        }
        let tan = wire_secret(&self.tan, 99, "TAN")?;
        let card = wire_id(&self.card_number)?;
        let sequence = wire_id(&self.card_sequence)?;
        seg.deg().de(self.atc);
        seg.deg().de(tan);
        if let Some(card) = card {
            seg.deg().de(card);
        } else if sequence.is_some() {
            seg.deg();
        }
        if let Some(sequence) = sequence {
            seg.deg().de(sequence);
        }
        Ok(())
    }
}

impl SegmentPayload for Hitsys1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HITSYS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference::<Self>(s)?;
        groups(s, 4, 4)?;
        shape(s, 3, 2, 2)?;
        Ok(Self {
            header: read_job(s)?,
            require_card_number: flag(s, 0)?,
            require_card_sequence: flag(s, 1)?,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.header.write(seg);
        let yn = |flag| {
            if flag {
                b"J".as_slice()
            } else {
                b"N".as_slice()
            }
        };
        seg.deg()
            .de(yn(self.require_card_number))
            .de(yn(self.require_card_sequence));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use sec::Secret;

    use crate::{
        field::job::{JobParameters, SecurityClass},
        parse_message,
        security::pintan::{Hitsys1, Hktsy1},
        segments::{Segment, SegmentPayload},
        wire::writer::MessageWriter,
    };

    #[test]
    fn decodes_sync_fields_and_redacts_identifiers() {
        let parsed = parse_message(
            b"HKTSY:5:1+99999+a?+b+private+02'HKTSY:1:1+0+a++02'HITSYS:7:1:2+5+1+2+N:J'",
        )
        .expect("valid framing");
        let order = parsed[0].decode_as::<Hktsy1>().expect("order");
        let debug = format!("{order:?}");
        assert!(!debug.contains("a+b") && !debug.contains("private"));
        assert_eq!(order.atc, 99_999);
        assert_eq!(order.tan.reveal(), "a+b");
        assert_eq!(order.card_number.expect("card").reveal(), "private");
        assert_eq!(order.card_sequence.expect("sequence").reveal(), "02");
        let sparse = parsed[1].decode_as::<Hktsy1>().expect("sparse order");
        assert!(sparse.card_number.is_none());
        assert_eq!(sparse.card_sequence.expect("sequence").reveal(), "02");
        let params = parsed[2].decode_as::<Hitsys1>().expect("parameters");
        assert!(!params.require_card_number && params.require_card_sequence);
        assert_eq!(
            params.header,
            JobParameters::new(5, 1, SecurityClass::AdvancedSignature).expect("valid limits")
        );
    }

    #[test]
    fn encodes_sparse_order_and_parameter_group() {
        let mut buf = Vec::new();
        let mut msg = MessageWriter::new(&mut buf);
        let order = Hktsy1 {
            atc: 7,
            tan: Secret::new("x:y".into()),
            card_number: None,
            card_sequence: Some(Secret::new("01".into())),
        };
        Segment::new(3, order).write_to(&mut msg).expect("order");
        let params = Hitsys1 {
            header: JobParameters::new(3, 1, SecurityClass::AdvancedSignature)
                .expect("valid limits"),
            require_card_number: true,
            require_card_sequence: false,
        };
        {
            let mut seg = msg
                .segment_with_reference(Hitsys1::TYPE, 4, Hitsys1::VERSION, 2)
                .expect("header");
            params.write(&mut seg).expect("parameters");
        }
        assert_eq!(buf, b"HKTSY:3:1+7+x?:y++01'HITSYS:4:1:2+3+1+2+J:N'");
    }

    #[test]
    fn invalid_order_leaves_message_unchanged() {
        for (atc, tan, card) in [
            (100_000, "1".into(), None),
            (1, "1".repeat(100), None),
            (1, " a".into(), None),
            (2, "123".into(), Some(Secret::new("x".repeat(31)))),
        ] {
            let mut out = b"prefix".to_vec();
            let order = Hktsy1 {
                atc,
                tan: Secret::new(tan),
                card_number: card,
                card_sequence: None,
            };
            assert!(
                Segment::new(1, order)
                    .write_to(&mut MessageWriter::new(&mut out))
                    .is_err()
            );
            assert_eq!(out, b"prefix");
        }
    }

    #[test]
    fn rejects_wrong_headers_shapes_types_and_limits() {
        for wire in [
            b"HKTAU:1:1+0+a'".as_slice(),
            b"HKTSY:1:2+0+a'",
            b"HKTSY:1:1+100000+a'",
            b"HKTSY:1:1+1+@1@1'",
            b"HKTSY:1:1+1+x+@0@'",
            b"HKTSY:1:1+1+x+card:seq'",
        ] {
            assert!(
                parse_message(wire).expect("valid framing")[0]
                    .decode_as::<Hktsy1>()
                    .is_err()
            );
        }
        for wire in [
            b"HITAUS:1:1:2+1+1+1+J:N'".as_slice(),
            b"HITSYS:1:2:2+1+1+1+J:N'",
            b"HITSYS:1:1:2+1+1+1+J'",
            b"HITSYS:1:1:2+1+1+1+J:X'",
            b"HITSYS:1:1:2+1+1+1+@1@J:N'",
        ] {
            assert!(
                parse_message(wire).expect("valid framing")[0]
                    .decode_as::<Hitsys1>()
                    .is_err()
            );
        }
    }
}
