//! Encodes and decodes TAN-medium registration orders and bank parameters.
//!
//! For `HITAUS` v3 the PIN/TAN C.3.2 header table repeats v2. The
//! segment index F and the referenced parameter group both identify v3.

mod order;
pub(super) mod parameters;

use jiff::civil::Date;
use sec::Secret;

use super::account::{Account, Layout};
use crate::wire::writer::{WireText, WriteError};

/// Identifies a registration layout from the PIN/TAN segment index.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Version {
    /// Original generator/list layout.
    V1 = 1,
    /// Adds domestic account and card details.
    V2,
    /// Supports international accounts, ICCSN and additional media.
    V3,
}

/// Identifies a TAN medium for activation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Medium {
    /// Any medium.
    All,
    /// Printed TAN list.
    List,
    /// Card-based generator.
    Generator,
    /// Mobile TAN.
    Mobile,
    /// Secoder reader.
    Secoder,
    /// Bilateral medium.
    Bilateral,
}

impl Medium {
    /// Returns the FinTS class code.
    fn code(self) -> &'static str {
        match self {
            Self::All => "A",
            Self::List => "L",
            Self::Generator => "G",
            Self::Mobile => "M",
            Self::Secoder => "S",
            Self::Bilateral => "B",
        }
    }
}

impl Version {
    /// Selects the account layout when the version carries account details.
    fn account_layout(self) -> Layout {
        if self == Self::V3 {
            Layout::International
        } else {
            Layout::Domestic
        }
    }
}

/// Selects and optionally authenticates the medium to activate.
pub struct Registration {
    /// Requested class of medium.
    pub medium: Medium,
    /// Number printed on the generator card.
    pub card: Option<String>,
    /// Card sequence identifier.
    pub sequence: Option<String>,
    /// Bank-specific card type.
    pub card_type: Option<u8>,
    /// Account associated with the medium.
    pub account: Option<Account>,
    /// First day of validity.
    pub valid_from: Option<Date>,
    /// Last day of validity.
    pub valid_until: Option<Date>,
    /// Chip serial number.
    pub iccsn: Option<u64>,
    /// TAN list identifier.
    pub list: Option<String>,
    /// Transaction counter authenticated by the TAN.
    pub atc: Option<u32>,
    /// TAN confirming the counter.
    pub tan: Option<Secret<String>>,
}

/// Describes the bank's registration requirements.
pub struct Requirements {
    /// Requires the list number for a list registration.
    pub list: bool,
    /// Requires a card sequence identifier.
    pub sequence: bool,
    /// Requires an ATC and TAN pair.
    pub atc_tan: bool,
    /// Requires the account for a generator registration (version 3).
    pub account: bool,
    /// Permitted card types; an empty list disables card type input.
    pub card_types: Vec<u8>,
}

/// Defines versioned registration payloads in the PIN/TAN module.
macro_rules! payloads {
    ($order:ident, $params:ident, $v:ident) => {
        /// Selects and authenticates a TAN medium for activation.
        pub struct $order {
            /// Medium selection and authentication data.
            pub registration: generator::Registration,
        }

        impl ::serde::Serialize for $order {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.registration
                    .to_body(generator::Version::$v)
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $order {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let body = $crate::serde::value::Body::deserialize(deserializer)?;
                Ok(Self {
                    registration: generator::Registration::from_body(body, generator::Version::$v)
                        .map_err(::serde::de::Error::custom)?,
                })
            }
        }

        impl $crate::segments::SegmentPayload for $order {
            const TYPE: &'static str = "HKTAU";
            const VERSION: u16 = generator::Version::$v as u16;
        }

        /// Describes the bank's TAN registration limits and requirements.
        pub struct $params {
            /// Common job parameters.
            pub job: $crate::field::job::JobParameters,
            /// Registration-specific settings.
            pub requirements: generator::Requirements,
        }

        impl ::serde::Serialize for $params {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                generator::parameters::serialize(
                    &self.job,
                    &self.requirements,
                    generator::Version::$v,
                    serializer,
                )
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $params {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let (job, requirements) =
                    generator::parameters::deserialize(generator::Version::$v, deserializer)?;
                Ok(Self { job, requirements })
            }
        }

        impl $crate::segments::SegmentPayload for $params {
            const TYPE: &'static str = "HITAUS";
            const VERSION: u16 = generator::Version::$v as u16;
        }
    };
}

pub(super) use payloads;

/// Checks that encoding preserves the exact value and fits the field.
fn checked(value: Option<&str>, max: usize) -> Result<(), WriteError> {
    if let Some(v) = value {
        if v.trim_matches(' ') != v {
            return Err(WriteError::InvalidField("text"));
        }
        WireText::an_required(v, max, "text")?;
    }
    Ok(())
}

impl Registration {
    /// Checks version and class restrictions independent of negotiated bank parameters.
    fn validate(&self, v: Version) -> Result<(), WriteError> {
        let generator = self.medium == Medium::Generator;
        let enhanced = self.card_type.is_some()
            || self.account.is_some()
            || self.valid_from.is_some()
            || self.valid_until.is_some();
        if (v != Version::V3 && !matches!(self.medium, Medium::Generator | Medium::List))
            || self.card.is_some() != generator
            || (!generator
                && (self.sequence.is_some()
                    || self.card_type.is_some()
                    || self.valid_from.is_some()
                    || self.valid_until.is_some()
                    || self.iccsn.is_some()
                    || self.atc.is_some()
                    || (self.account.is_some() && v != Version::V3)))
            || (self.medium != Medium::List && self.list.is_some())
            || self.atc.is_some() != self.tan.is_some()
            || (v == Version::V1 && enhanced)
            || (v != Version::V3 && self.iccsn.is_some())
        {
            return Err(WriteError::InvalidField("registration layout"));
        }
        if self.card_type.is_some_and(|n| n > 99)
            || self.iccsn.is_some_and(|n| n >= 10_000_000_000_000_000_000)
            || self.atc.is_some_and(|n| n > 99_999)
            || [self.valid_from, self.valid_until]
                .into_iter()
                .flatten()
                .any(|d| d.year() < 0)
        {
            return Err(WriteError::InvalidField("registration range"));
        }
        for (value, max) in [
            (self.card.as_deref(), 30),
            (self.sequence.as_deref(), 30),
            (self.list.as_deref(), 20),
            (self.tan.as_ref().map(|t| t.reveal().as_str()), 99),
        ] {
            checked(value, max)?;
        }
        if let Some(a) = &self.account {
            a.validate(v.account_layout())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Medium;
    use crate::{
        parse_message,
        security::pintan::{Hitaus1, Hitaus2, Hitaus3, Hktau1, Hktau2, Hktau3},
        segments::{DecodeError, SegmentPayload},
        wire::writer::MessageWriter,
    };

    /// Decodes a framed registration fixture.
    fn parse<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError> {
        parse_message(wire).expect("valid lexical fixture")[0].decode_as()
    }

    /// Requires rejection by the payload codec rather than the header parser.
    fn rejects<T: SegmentPayload>(wire: &[u8]) {
        assert!(
            matches!(parse::<T>(wire), Err(DecodeError::Payload(_))),
            "{wire:?}"
        );
    }

    /// Checks medium selection, card ownership and paired authentication fields.
    #[test]
    fn medium_constrains_registration_fields() {
        let list = parse::<Hktau1>(b"HKTAU:1:1+L+++old?+list'").expect("list");
        assert_eq!(list.registration.list.as_deref(), Some("old+list"));
        let mobile = parse::<Hktau3>(b"HKTAU:1:3+M'").expect("mobile");
        assert_eq!(mobile.registration.medium, Medium::Mobile);
        rejects::<Hktau1>(b"HKTAU:1:1+M'");
        rejects::<Hktau1>(b"HKTAU:1:1+G'");
        rejects::<Hktau1>(b"HKTAU:1:1+L+card'");
        rejects::<Hktau1>(b"HKTAU:1:1+G+card+++2'");
        rejects::<Hktau1>(b"HKTAU:1:1+G+card++++tan'");
        rejects::<Hktau1>(b"HKTAU:1:1+L+@0@'");
    }

    /// Keeps the nested bank-code slot when a domestic account moves in v3.
    #[test]
    fn domestic_account_requires_an_explicit_bank_code_slot() {
        let domestic = parse::<Hktau2>(b"HKTAU:1:2+G+card+++123::246:'").expect("domestic account");
        let mut out = Vec::new();
        MessageWriter::new(&mut out)
            .write_payload(
                1,
                None,
                &Hktau3 {
                    registration: domestic.registration,
                },
            )
            .expect("domestic account in international layout");
        assert_eq!(out, b"HKTAU:1:3+G+card+++::123::246:'");
        assert!(parse::<Hktau3>(b"HKTAU:1:3+G+card+++::123::246:'").is_ok());
        rejects::<Hktau2>(b"HKTAU:1:2+G+card+++123::246'");
        rejects::<Hktau3>(b"HKTAU:1:3+G+card+++::123::246'");
        rejects::<Hktau2>(b"HKTAU:1:2+G+card+++123::280:'");
        rejects::<Hktau3>(b"HKTAU:1:3+G+card+++DE123'");
    }

    /// Checks the ICCSN insertion before the optional list and ATC/TAN pair.
    #[test]
    fn registration_tail_preserves_numeric_limits_and_positions() {
        let order = parse::<Hktau3>(
            b"HKTAU:1:3+G+card+++DE123:EXAMPLE1+20240229++9999999999999999999++99999+0?+2'",
        )
        .expect("full registration");
        let r = order.registration;
        assert_eq!(r.iccsn, Some(9_999_999_999_999_999_999));
        assert_eq!(r.atc, Some(99_999));
        assert_eq!(r.tan.expect("paired TAN").reveal(), "0+2");
        assert_eq!(r.valid_from.expect("leap day").day(), 29);
        assert_eq!(
            r.account.expect("account").iban.expect("IBAN").as_str(),
            "DE123"
        );
        rejects::<Hktau3>(b"HKTAU:1:3+G+card++++20230229'");
        rejects::<Hktau3>(b"HKTAU:1:3+G+card++++++01'");
        rejects::<Hktau3>(b"HKTAU:1:3+G+card++++++10000000000000000000'");
    }

    /// Rejects a newer card field instead of writing it into a v1 hole.
    #[test]
    fn sparse_order_rejects_card_type_in_v1() {
        let order = parse::<Hktau2>(b"HKTAU:1:2+G+K?:1++2+++++0+T?+1'").expect("v2 card");
        let mut old = Hktau1 {
            registration: order.registration,
        };
        let mut out = Vec::new();
        let mut writer = MessageWriter::new(&mut out);
        assert!(writer.write_payload(1, None, &old).is_err());
        old.registration.card_type = None;
        writer.write_payload(1, None, &old).expect("v1 order");
        assert_eq!(out, b"HKTAU:1:1+G+K?:1+++0+T?+1'");
    }

    /// Distinguishes the card-list presence flag from the inserted account flag.
    #[test]
    fn card_codes_follow_the_version_specific_flags() {
        let v2 = parse::<Hitaus2>(b"HITAUS:1:2:2+1+1+4+N:J:N:J:4:22'").expect("card codes");
        assert_eq!(v2.requirements.card_types, [4, 22]);
        rejects::<Hitaus1>(b"HITAUS:1:1:2+1+1+4+J:N:J:J'");
        rejects::<Hitaus2>(b"HITAUS:1:2:2+1+1+4+J:N:J:J'");
        rejects::<Hitaus2>(b"HITAUS:1:2:2+1+1+4+J:N:J:J:01'");
        rejects::<Hitaus3>(b"HITAUS:1:3:2+1+1+4+J:N:J:N:J:11'");
        rejects::<Hitaus3>(b"HITAUS:1:3:2+1+1+4+J:N:J:J:X:11'");
        let mut v3 = parse::<Hitaus3>(b"HITAUS:1:3:2+1+1+4+N:J:N:N:J'").expect("account only");
        assert!(v3.requirements.account);
        assert!(v3.requirements.card_types.is_empty());
        v3.requirements.card_types = vec![3, 4];
        let mut out = Vec::new();
        MessageWriter::new(&mut out)
            .write_payload(1, Some(2), &v3)
            .expect("card codes");
        assert_eq!(out, b"HITAUS:1:3:2+1+1+4+N:J:N:J:J:3:4'");
        v3.requirements.card_types.resize(99, 1);
        let mut writer = MessageWriter::new(&mut out);
        writer
            .write_payload(2, Some(2), &v3)
            .expect("99 card codes");
        v3.requirements.card_types.push(1);
        assert!(writer.write_payload(3, Some(2), &v3).is_err());
    }
}
