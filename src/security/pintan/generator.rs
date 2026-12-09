//! Encodes and decodes TAN-medium registration orders and bank parameters.
//!
//! For `HITAUS` v3 the PIN/TAN C.3.2 header table repeats v2. The
//! segment index F and the referenced parameter group both identify v3.

mod order;
pub(super) mod parameters;

use std::borrow::Cow;

use jiff::civil::Date;
use sec::Secret;

use super::{
    account::{Account, Layout},
    optional,
};
use crate::{
    field::job::JobParameters,
    security::{SecurityError, groups, number, read_job, shape, text},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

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
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HKTAU";
            const VERSION: u16 = generator::Version::$v as u16;

            fn decode_body(s: &$crate::wire::ParsedSegment) -> Result<Self, Self::DecodeError> {
                check_reference::<Self>(s)?;
                Ok(Self {
                    registration: generator::order(s, generator::Version::$v)?,
                })
            }

            fn write(
                &self,
                seg: &mut $crate::wire::writer::SegmentWriter<'_>,
            ) -> Result<(), $crate::wire::writer::WriteError> {
                generator::write_order(&self.registration, generator::Version::$v, seg)
            }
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
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HITAUS";
            const VERSION: u16 = generator::Version::$v as u16;

            fn decode_body(s: &$crate::wire::ParsedSegment) -> Result<Self, Self::DecodeError> {
                check_reference::<Self>(s)?;
                let (job, requirements) = generator::parameters(s, generator::Version::$v)?;
                Ok(Self { job, requirements })
            }

            fn write(
                &self,
                seg: &mut $crate::wire::writer::SegmentWriter<'_>,
            ) -> Result<(), $crate::wire::writer::WriteError> {
                generator::write_parameters(
                    &self.job,
                    &self.requirements,
                    generator::Version::$v,
                    seg,
                )
            }
        }
    };
}

pub(super) use payloads;

/// Reads an optional unsigned decimal, including serials larger than 32 bits.
fn decimal(s: &ParsedSegment, g: usize, max: usize) -> Result<Option<u64>, SecurityError> {
    optional(s, g, 0, max)?
        .map(|v| {
            if !v.bytes().all(|b| b.is_ascii_digit()) || (v.len() > 1 && v.starts_with('0')) {
                return Err(SecurityError::Field("decimal"));
            }
            v.parse().map_err(|_| SecurityError::Field("decimal"))
        })
        .transpose()
}

/// Reads a calendar-valid FinTS date.
fn date(s: &ParsedSegment, g: usize) -> Result<Option<Date>, SecurityError> {
    optional(s, g, 0, 8)?
        .map(|v| {
            if v.len() != 8 || !v.bytes().all(|b| b.is_ascii_digit()) {
                return Err(SecurityError::Field("date"));
            }
            Date::strptime("%Y%m%d", v).map_err(|_| SecurityError::Field("date"))
        })
        .transpose()
}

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

/// Reads a registration with version-dependent tail positions.
pub(super) fn order(s: &ParsedSegment, v: Version) -> Result<Registration, SecurityError> {
    let list = match v {
        Version::V1 => 3,
        Version::V2 => 7,
        Version::V3 => 8,
    };
    groups(s, 1, list + 3)?;
    for g in 0..list + 3 {
        if s.deg(g).is_some() {
            shape(
                s,
                g,
                0,
                if g == 4 && v != Version::V1 {
                    if v == Version::V3 { 6 } else { 4 }
                } else {
                    1
                },
            )?;
        }
    }
    let medium = match text(s, 0, 0, 1)?.as_str() {
        "G" => Medium::Generator,
        "L" => Medium::List,
        "A" => Medium::All,
        "M" => Medium::Mobile,
        "S" => Medium::Secoder,
        "B" => Medium::Bilateral,
        _ => return Err(SecurityError::Field("medium")),
    };
    let mut r = Registration {
        medium,
        card: optional(s, 1, 0, 30)?,
        sequence: optional(s, 2, 0, 30)?,
        card_type: None,
        account: None,
        valid_from: None,
        valid_until: None,
        iccsn: None,
        list: optional(s, list, 0, 20)?,
        atc: decimal(s, list + 1, 5)?.map(|n| n as u32),
        tan: optional(s, list + 2, 0, 99)?.map(Secret::new),
    };
    if v != Version::V1 {
        r.card_type = decimal(s, 3, 2)?.map(|n| n as u8);
        r.account = Account::decode(s, 4, 0, v.account_layout())?;
        r.valid_from = date(s, 5)?;
        r.valid_until = date(s, 6)?;
    }
    if v == Version::V3 {
        r.iccsn = decimal(s, 7, 19)?;
    }
    r.validate(v)?;
    Ok(r)
}

/// Reads a required J/N flag.
fn flag(s: &ParsedSegment, d: usize) -> Result<bool, SecurityError> {
    match text(s, 3, d, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("flag")),
    }
}

/// Decodes the registration requirements and common job parameters.
pub(super) fn parameters(
    s: &ParsedSegment,
    v: Version,
) -> Result<(JobParameters, Requirements), SecurityError> {
    groups(s, 4, 4)?;
    let h = read_job(s)?;
    let flags = 2 + v as usize;
    shape(s, 3, flags, flags + if v == Version::V1 { 0 } else { 99 })?;
    let mut r = Requirements {
        list: flag(s, 0)?,
        sequence: flag(s, 1)?,
        atc_tan: flag(s, 2)?,
        account: v == Version::V3 && flag(s, 4)?,
        card_types: Vec::new(),
    };
    if v != Version::V1 {
        let enabled = flag(s, 3)?;
        for d in flags..flags + 99 {
            if s.de(3, d).is_none() {
                break;
            }
            r.card_types.push(number(s, 3, d, 2)? as u8);
        }
        if enabled == r.card_types.is_empty() {
            return Err(SecurityError::Field("card types"));
        }
    }
    Ok((h, r))
}

/// Builds a scalar group without copying the TAN.
fn scalar(s: Option<&str>) -> Vec<Cow<'_, str>> {
    s.map(Cow::Borrowed).into_iter().collect()
}

/// Builds a formatted scalar group.
fn formatted<T: ToString>(v: Option<T>) -> Vec<Cow<'static, str>> {
    v.map(|n| Cow::Owned(n.to_string())).into_iter().collect()
}

/// Writes common and generator-specific bank parameters.
pub(super) fn write_parameters(
    h: &JobParameters,
    r: &Requirements,
    v: Version,
    seg: &mut SegmentWriter<'_>,
) -> Result<(), WriteError> {
    if (r.account && v != Version::V3)
        || (!r.card_types.is_empty() && v == Version::V1)
        || r.card_types.len() > 99
        || r.card_types.iter().any(|n| *n > 99)
    {
        return Err(WriteError::InvalidField("parameter layout"));
    }
    h.write(seg);
    let mut deg = seg.deg();
    let flags = [
        r.list,
        r.sequence,
        r.atc_tan,
        !r.card_types.is_empty(),
        r.account,
    ];
    for &flag in &flags[..2 + v as usize] {
        deg.de(if flag { b"J".as_slice() } else { b"N" });
    }
    for t in &r.card_types {
        deg.de(u16::from(*t));
    }
    Ok(())
}

/// Validates and writes a generator registration order.
pub(super) fn write_order(
    r: &Registration,
    v: Version,
    seg: &mut SegmentWriter<'_>,
) -> Result<(), WriteError> {
    r.validate(v)?;
    let mut fields = vec![
        scalar(Some(r.medium.code())),
        scalar(r.card.as_deref()),
        scalar(r.sequence.as_deref()),
    ];
    if v != Version::V1 {
        fields.push(formatted(r.card_type));
        let a: Vec<_> = r
            .account
            .iter()
            .flat_map(|a| a.fields(v.account_layout()))
            .map(|(f, _)| Cow::Borrowed(f.unwrap_or("")))
            .collect();
        fields.push(a);
        for d in [r.valid_from, r.valid_until] {
            fields.push(formatted(d.map(|d| d.strftime("%Y%m%d").to_string())));
        }
    }
    if v == Version::V3 {
        fields.push(formatted(r.iccsn));
    }
    fields.extend([
        scalar(r.list.as_deref()),
        formatted(r.atc),
        scalar(r.tan.as_ref().map(|t| t.reveal().as_str())),
    ]);
    while fields.last().is_some_and(Vec::is_empty) {
        fields.pop();
    }
    for group in fields {
        let mut deg = seg.deg();
        for value in group {
            deg.de(WireText::an(&value)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Medium, Registration, Requirements};
    use crate::{
        field::{
            CountryCode, Iban,
            job::{JobParameters, SecurityClass},
        },
        parse_message,
        security::{
            SecurityError,
            pintan::{Hitaus1, Hitaus2, Hitaus3, Hktau1, Hktau2, Hktau3},
        },
        segments::SegmentPayload,
        wire::{
            ParsedSegment,
            writer::{MessageWriter, WriteError},
        },
    };

    /// Parses one hand-written wire fixture through the framed lexer.
    fn parse(wire: &[u8]) -> ParsedSegment {
        parse_message(wire).expect("valid wire syntax").remove(0)
    }

    /// Writes a typed body with the supplied header.
    fn write<T: SegmentPayload>(
        body: &T,
        n: u16,
        reference: Option<u16>,
        out: &mut Vec<u8>,
    ) -> Result<(), WriteError> {
        let mut msg = MessageWriter::new(out);
        let mut seg = match reference {
            Some(r) => msg.segment_with_reference(T::TYPE, n, T::VERSION, r)?,
            None => msg.segment(T::TYPE, n, T::VERSION)?,
        };
        body.write(&mut seg)
    }

    /// Checks canonical encoding and returns the decoded fields for inspection.
    fn round_trip<T: SegmentPayload<DecodeError = SecurityError>>(wire: &[u8]) -> T {
        let s = parse(wire);
        let body = s.decode_as::<T>().expect("valid fixture");
        let mut out = Vec::new();
        write(&body, s.seg_num(), s.reference(), &mut out).expect("valid encoding");
        assert_eq!(out, wire);
        body
    }

    /// Checks field values and canonical encodings across the version boundaries.
    #[test]
    fn registration_layouts() {
        let wires: &[&[u8]] = &[
            b"HKTAU:8:1+L+++old?+list'",
            b"HKTAU:8:2+G+card+1+12+123::280:10020030+20240229+20251231++99999+0?+2'",
            b"HKTAU:8:3+G+card+++DE123:EXAMPLE1+20240229++9999999999999999999++0+xyz'",
            b"HITAUS:8:1:2+99+1+2+J:N:J'",
            b"HITAUS:8:2:2+99+1+2+N:J:N:J:4:22'",
            b"HITAUS:8:3:2+99+1+2+N:J:J:J:N:4:22'",
        ];
        let r = round_trip::<Hktau1>(wires[0]).registration;
        assert_eq!(r.medium, Medium::List);
        assert_eq!(r.list.as_deref(), Some("old+list"));
        let r = round_trip::<Hktau2>(wires[1]).registration;
        assert_eq!(r.atc, Some(99999));
        assert_eq!(
            r.account
                .as_ref()
                .and_then(|a| a.bank.as_ref())
                .map(|b| b.country),
            Some(CountryCode::GERMANY)
        );
        assert_eq!(r.valid_from.expect("date").day(), 29);
        let r = round_trip::<Hktau3>(wires[2]).registration;
        assert_eq!(r.iccsn, Some(9_999_999_999_999_999_999));
        assert_eq!(
            r.account
                .as_ref()
                .and_then(|a| a.iban.as_ref().map(Iban::as_str)),
            Some("DE123")
        );
        let p1 = round_trip::<Hitaus1>(wires[3]);
        let p2 = round_trip::<Hitaus2>(wires[4]);
        let p3 = round_trip::<Hitaus3>(wires[5]);
        assert_eq!(p1.job.max_orders(), 99);
        assert!(p1.requirements.atc_tan);
        assert!(p1.requirements.card_types.is_empty());
        assert!(!p2.requirements.atc_tan);
        assert_eq!(p2.requirements.card_types, [4, 22]);
        assert!(p3.requirements.atc_tan);
        assert_eq!(p3.requirements.card_types, [4, 22]);
    }

    /// Writes a sparse activation order from independently constructed fields.
    #[test]
    fn writes_sparse_order() {
        let p = Hktau1 {
            registration: Registration {
                medium: Medium::Generator,
                card: Some("K:1".into()),
                sequence: None,
                card_type: None,
                account: None,
                valid_from: None,
                valid_until: None,
                iccsn: None,
                list: None,
                atc: Some(0),
                tan: Some(sec::Secret::new("T+1".into())),
            },
        };
        let mut out = Vec::new();
        write(&p, 3, None, &mut out).expect("write order");
        assert_eq!(out, b"HKTAU:3:1+G+K?:1+++0+T?+1'");
    }

    /// Keeps the bank-code slot in a present nested bank identifier.
    #[test]
    fn country_without_bank_code_keeps_its_slot() {
        round_trip::<Hktau2>(b"HKTAU:8:2+G+card+++123::246:'");
        round_trip::<Hktau3>(b"HKTAU:8:3+G+card+++::123::246:'");
        assert!(
            parse(b"HKTAU:8:2+G+card+++123::246'")
                .decode_as::<Hktau2>()
                .is_err()
        );
        assert!(
            parse(b"HKTAU:8:3+G+card+++::123::246'")
                .decode_as::<Hktau3>()
                .is_err()
        );
    }

    /// Rejects misplaced values, malformed accounts, dates and card-type lists.
    #[test]
    fn rejects_invalid_layouts() {
        let fixtures: &[&[u8]] = &[
            b"HKTAU:1:4+G'",
            b"HKTAU:1:1+G'",
            b"HKTAU:1:1+M'",
            b"HKTAU:1:1+L+card'",
            b"HKTAU:1:1+G+card+++2'",
            b"HKTAU:1:1+L+@0@'",
            b"HKTAU:1:2+G+card+++abc::280'",
            b"HKTAU:1:3+G+card+++IBAN'",
            b"HKTAU:1:3+G+card++++20230229'",
            b"HITAUS:1:1:2+1+1+4+J:N:J:J'",
            b"HITAUS:1:2:2+1+1+4+J:N:J:J'",
            b"HITAUS:1:3:2+1+1+4+J:N:J:N:J:11'",
            b"HITAUS:1:3:2+1+1+4+J:N:J:J:X:11'",
            b"HITAUS:1:2:2+1+1+4+J:N:J:J:01'",
        ];
        for wire in fixtures {
            let s = parse(wire);
            assert!(
                s.decode_as::<Hktau1>().is_err()
                    && s.decode_as::<Hktau2>().is_err()
                    && s.decode_as::<Hktau3>().is_err()
                    && s.decode_as::<Hitaus1>().is_err()
                    && s.decode_as::<Hitaus2>().is_err()
                    && s.decode_as::<Hitaus3>().is_err(),
                "accepted fixture: {wire:?}"
            );
        }
    }

    /// Checks header reference emission and atomic failure for public inputs.
    #[test]
    fn writes_parameters_atomically() {
        let mut p = Hitaus3 {
            job: JobParameters::new(2, 1, SecurityClass::NoService).expect("valid limits"),
            requirements: Requirements {
                list: false,
                sequence: true,
                atc_tan: false,
                account: true,
                card_types: vec![3, 4],
            },
        };
        let mut out = Vec::new();
        write(&p, 9, Some(2), &mut out).expect("valid header");
        let expected = b"HITAUS:9:3:2+2+1+0+N:J:N:J:J:3:4'";
        assert_eq!(out, expected);
        p.requirements.card_types = vec![0; 100];
        assert!(
            MessageWriter::new(&mut out)
                .append_with_reference(Hitaus3::TYPE, 9, Hitaus3::VERSION, Some(2), |s| p.write(s))
                .is_err()
        );
        assert_eq!(out, expected);
    }
}
