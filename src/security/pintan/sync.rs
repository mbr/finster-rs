//! ChipTAN generator synchronization orders and bank parameters.

use sec::Secret;

use super::wire_secret;
use crate::{
    security::{ParameterHeader, SecurityError, groups, number, shape, text},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WireText, WriteError},
    },
};

/// Version 1 synchronization segment body (PIN/TAN C.3.3).
#[derive(Clone, Debug)]
pub enum Payload {
    /// Synchronizes the bank's counter with the card's current counter.
    Order {
        /// Application transaction counter displayed by the generator.
        atc: u32,
        /// TAN generated for the synchronization.
        tan: Secret<String>,
        /// Card identifier, present if requested by the bank parameters.
        card_number: Option<Secret<String>>,
        /// Card sequence identifier, independently requested by the bank.
        card_sequence: Option<Secret<String>>,
    },
    /// Specifies the data required by this bank for synchronization.
    Parameters {
        /// Limits and signature requirements for the order.
        header: ParameterHeader,
        /// Whether the order must include a card identifier.
        require_card_number: bool,
        /// Whether the order must include the card sequence identifier.
        require_card_sequence: bool,
    },
}

/// Decodes an optional card identifier without conflating binary and omission.
fn card_id(s: &ParsedSegment, g: usize) -> Result<Option<Secret<String>>, SecurityError> {
    if s.deg(g).is_some() {
        shape(s, g, 0, 1)?;
    }
    Ok(super::optional(s, g, 0, 30)?.map(Secret::new))
}

/// Decodes a mandatory bank parameter of format `jn`.
fn flag(s: &ParsedSegment, d: usize) -> Result<bool, SecurityError> {
    match (s.is_binary(3, d), s.de(3, d)) {
        (false, Some(b"J")) => Ok(true),
        (false, Some(b"N")) => Ok(false),
        _ => Err(SecurityError::Field("synchronization parameter flag")),
    }
}

/// Decodes a synchronization order or its parameters.
pub fn decode(s: &ParsedSegment) -> Result<Payload, SecurityError> {
    match (s.seg_type(), s.version()) {
        ("HKTSY", 1) => {
            super::check_reference(s.seg_type(), s.reference())?;
            groups(s, 2, 4)?;
            shape(s, 0, 1, 1)?;
            shape(s, 1, 1, 1)?;
            Ok(Payload::Order {
                atc: number(s, 0, 0, 5)?,
                tan: Secret::new(text(s, 1, 0, 99)?),
                card_number: card_id(s, 2)?,
                card_sequence: card_id(s, 3)?,
            })
        }
        ("HITSYS", 1) => {
            super::check_reference(s.seg_type(), s.reference())?;
            groups(s, 4, 4)?;
            shape(s, 3, 2, 2)?;
            Ok(Payload::Parameters {
                header: ParameterHeader::decode(s)?,
                require_card_number: flag(s, 0)?,
                require_card_sequence: flag(s, 1)?,
            })
        }
        _ => Err(SecurityError::Unsupported),
    }
}

/// Checks an optional identifier before writing it.
fn wire_id(id: &Option<Secret<String>>) -> Result<Option<WireText<'_>>, WriteError> {
    id.as_ref()
        .map(|s| wire_secret(s, 30, "card identifier"))
        .transpose()
}

impl Payload {
    /// Writes the segment, including the supplied header numbering.
    pub fn write_to(
        &self,
        n: u16,
        reference: Option<u16>,
        msg: &mut MessageWriter<'_>,
    ) -> Result<(), SecurityError> {
        let kind = match self {
            Self::Order { .. } => "HKTSY",
            Self::Parameters { .. } => "HITSYS",
        };
        super::append(msg, kind, n, 1, reference, |seg| {
            match self {
                Self::Order {
                    atc,
                    tan,
                    card_number,
                    card_sequence,
                } => {
                    if *atc > 99_999 {
                        return Err(WriteError::InvalidField("ATC"));
                    }
                    let tan = wire_secret(tan, 99, "TAN")?;
                    let card = wire_id(card_number)?;
                    let sequence = wire_id(card_sequence)?;
                    seg.deg().de(*atc);
                    seg.deg().de(tan);
                    if let Some(card) = card {
                        seg.deg().de(card);
                    } else if sequence.is_some() {
                        seg.deg();
                    }
                    if let Some(sequence) = sequence {
                        seg.deg().de(sequence);
                    }
                }
                Self::Parameters {
                    header,
                    require_card_number,
                    require_card_sequence,
                } => {
                    header.write(seg)?;
                    let yn = |flag| {
                        if flag {
                            b"J".as_slice()
                        } else {
                            b"N".as_slice()
                        }
                    };
                    seg.deg()
                        .de(yn(*require_card_number))
                        .de(yn(*require_card_sequence));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use sec::Secret;

    use super::{Payload, decode};
    use crate::{
        parse_message,
        security::{ParameterHeader, SecurityError},
        wire::writer::MessageWriter,
    };

    /// Decodes a single literal wire fixture.
    fn parse(bytes: &[u8]) -> Result<Payload, SecurityError> {
        decode(&parse_message(bytes).expect("valid wire framing")[0])
    }

    #[test]
    fn decodes_sync_fields_and_redacts_identifiers() {
        let order = parse(b"HKTSY:5:1+99999+a?+b+private+02'").expect("order");
        let debug = format!("{order:?}");
        assert!(!debug.contains("a+b") && !debug.contains("private"));
        let Payload::Order {
            atc,
            tan,
            card_number,
            card_sequence,
        } = order
        else {
            panic!("expected order")
        };
        assert_eq!(atc, 99_999);
        assert_eq!(tan.reveal(), "a+b");
        assert_eq!(card_number.expect("card").reveal(), "private");
        assert_eq!(card_sequence.expect("sequence").reveal(), "02");
        assert!(matches!(
            parse(b"HKTSY:1:1+0+a++02'"),
            Ok(Payload::Order {
                card_number: None,
                card_sequence: Some(_),
                ..
            })
        ));
        assert!(matches!(
            parse(b"HITSYS:7:1:2+5+1+2+N:J'"),
            Ok(Payload::Parameters {
                header: ParameterHeader {
                    max_orders: 5,
                    min_signatures: 1,
                    security_class: 2
                },
                require_card_number: false,
                require_card_sequence: true
            })
        ));
    }

    #[test]
    fn encodes_sparse_order_and_parameter_group() {
        let mut buf = Vec::new();
        let mut msg = MessageWriter::new(&mut buf);
        Payload::Order {
            atc: 7,
            tan: Secret::new("x:y".into()),
            card_number: None,
            card_sequence: Some(Secret::new("01".into())),
        }
        .write_to(3, None, &mut msg)
        .expect("order");
        Payload::Parameters {
            header: ParameterHeader {
                max_orders: 3,
                min_signatures: 1,
                security_class: 2,
            },
            require_card_number: true,
            require_card_sequence: false,
        }
        .write_to(4, Some(2), &mut msg)
        .expect("parameters");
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
            let order = Payload::Order {
                atc,
                tan: Secret::new(tan),
                card_number: card,
                card_sequence: None,
            };
            assert!(
                order
                    .write_to(1, None, &mut MessageWriter::new(&mut out))
                    .is_err()
            );
            assert_eq!(out, b"prefix");
        }
    }

    #[test]
    fn rejects_wrong_versions_shapes_types_and_limits() {
        for wire in [
            b"HKTSY:1:2+0+a'".as_slice(),
            b"HITSYS:1:2:2+1+1+1+J:N'",
            b"HKTSY:1:1+100000+a'",
            b"HKTSY:1:1+1+@1@1'",
            b"HKTSY:1:1+1+x+@0@'",
            b"HKTSY:1:1+1+x+card:seq'",
            b"HITSYS:1:1:2+1+1+1+J'",
            b"HITSYS:1:1:2+1+1+1+J:X'",
            b"HITSYS:1:1:2+1+1+1+@1@J:N'",
        ] {
            assert!(parse(wire).is_err());
        }
    }
}
