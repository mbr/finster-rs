//! Encodes and decodes TAN-medium registration orders and bank parameters.
//!
//! For `HITAUS` v3 the PIN/TAN C.3.2 header table repeats v2. The
//! segment index F and the referenced parameter group both identify v3.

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
        writer::{MessageWriter, WireText},
    },
};

/// Identifies a registration layout from the PIN/TAN segment index.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Version {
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

/// Holds a registration order or the corresponding bank parameters.
pub enum Payload {
    /// Customer order (`HKTAU`).
    Registration(Version, Box<Registration>),
    /// Bank parameter segment (`HITAUS`).
    Parameters(Version, JobParameters, Requirements),
}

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
fn checked(value: Option<&str>, max: usize) -> Result<(), SecurityError> {
    if let Some(v) = value {
        if v.trim_matches(' ') != v {
            return Err(SecurityError::Field("text"));
        }
        WireText::an_required(v, max, "text")?;
    }
    Ok(())
}

impl Registration {
    /// Checks version and class restrictions independent of negotiated bank parameters.
    fn validate(&self, v: Version) -> Result<(), SecurityError> {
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
            return Err(SecurityError::Field("registration layout"));
        }
        if self.card_type.is_some_and(|n| n > 99)
            || self.iccsn.is_some_and(|n| n >= 10_000_000_000_000_000_000)
            || self.atc.is_some_and(|n| n > 99_999)
            || [self.valid_from, self.valid_until]
                .into_iter()
                .flatten()
                .any(|d| d.year() < 0)
        {
            return Err(SecurityError::Field("registration range"));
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
            a.validate(v.account_layout())
                .map_err(|_| SecurityError::Field("account"))?;
        }
        Ok(())
    }
}

/// Reads a registration with version-dependent tail positions.
fn order(s: &ParsedSegment, v: Version) -> Result<Registration, SecurityError> {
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

/// Decodes the registration payload using its exact segment identifier and version.
pub fn decode(s: &ParsedSegment) -> Result<Payload, SecurityError> {
    let v = match s.version() {
        1 => Version::V1,
        2 => Version::V2,
        3 => Version::V3,
        _ => return Err(SecurityError::Unsupported),
    };
    match s.seg_type() {
        "HKTAU" => {
            super::check_reference(s.seg_type(), s.reference())?;
            Ok(Payload::Registration(v, Box::new(order(s, v)?)))
        }
        "HITAUS" => {
            super::check_reference(s.seg_type(), s.reference())?;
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
            Ok(Payload::Parameters(v, h, r))
        }
        _ => Err(SecurityError::Unsupported),
    }
}

/// Builds a scalar group without copying the TAN.
fn scalar(s: Option<&str>) -> Vec<Cow<'_, str>> {
    s.map(Cow::Borrowed).into_iter().collect()
}

/// Builds a formatted scalar group.
fn formatted<T: ToString>(v: Option<T>) -> Vec<Cow<'static, str>> {
    v.map(|n| Cow::Owned(n.to_string())).into_iter().collect()
}

impl Payload {
    /// Writes a validated registration with the supplied segment header.
    pub fn write_to(
        &self,
        n: u16,
        reference: Option<u16>,
        msg: &mut MessageWriter<'_>,
    ) -> Result<(), SecurityError> {
        let (kind, v) = match self {
            Self::Registration(v, r) => {
                r.validate(*v)?;
                ("HKTAU", *v)
            }
            Self::Parameters(v, _, r) => {
                if (r.account && *v != Version::V3)
                    || (!r.card_types.is_empty() && *v == Version::V1)
                    || r.card_types.len() > 99
                    || r.card_types.iter().any(|n| *n > 99)
                {
                    return Err(SecurityError::Field("parameter layout"));
                }
                ("HITAUS", *v)
            }
        };
        super::append(msg, kind, n, v as u16, reference, |seg| {
            match self {
                Self::Parameters(_, h, r) => {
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
                }
                Self::Registration(_, r) => {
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
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Medium, Payload, Version, decode};
    use crate::{
        field::{
            CountryCode, Iban,
            job::{JobParameters, SecurityClass},
        },
        parse_message,
        security::SecurityError,
        wire::writer::MessageWriter,
    };

    /// Parses one hand-written wire fixture through the framed lexer.
    fn parse(wire: &[u8]) -> Result<Payload, SecurityError> {
        decode(&parse_message(wire).expect("valid wire syntax")[0])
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
        for (i, wire) in wires.iter().enumerate() {
            let payload = parse(wire).expect("valid registration");
            match (i, &payload) {
                (0, Payload::Registration(Version::V1, r)) => {
                    assert_eq!(r.medium, Medium::List);
                    assert_eq!(r.list.as_deref(), Some("old+list"));
                }
                (1, Payload::Registration(Version::V2, r)) => {
                    assert_eq!(r.atc, Some(99999));
                    assert_eq!(
                        r.account
                            .as_ref()
                            .and_then(|a| a.bank.as_ref())
                            .map(|b| b.country),
                        Some(CountryCode::GERMANY)
                    );
                    assert_eq!(r.valid_from.expect("date").day(), 29);
                }
                (2, Payload::Registration(Version::V3, r)) => {
                    assert_eq!(r.iccsn, Some(9_999_999_999_999_999_999));
                    assert_eq!(
                        r.account
                            .as_ref()
                            .and_then(|a| a.iban.as_ref().map(Iban::as_str)),
                        Some("DE123")
                    );
                }
                (3..=5, Payload::Parameters(v, h, r)) => {
                    assert_eq!(*v as usize, i - 2);
                    assert_eq!(h.max_orders(), 99);
                    assert_eq!(r.atc_tan, i != 4);
                    assert_eq!(r.card_types, if i == 3 { vec![] } else { vec![4, 22] });
                }
                _ => panic!("wrong registration layout"),
            }
            let mut out = Vec::new();
            let reference = matches!(payload, Payload::Parameters(..)).then_some(2);
            payload
                .write_to(8, reference, &mut MessageWriter::new(&mut out))
                .expect("write");
            assert_eq!(&out, wire);
        }
    }

    /// Writes a sparse activation order from independently constructed fields.
    #[test]
    fn writes_sparse_order() {
        let p = Payload::Registration(
            Version::V1,
            Box::new(super::Registration {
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
            }),
        );
        let mut out = Vec::new();
        p.write_to(3, None, &mut MessageWriter::new(&mut out))
            .expect("write order");
        assert_eq!(out, b"HKTAU:3:1+G+K?:1+++0+T?+1'");
    }

    /// Keeps the bank-code slot in a present nested bank identifier.
    #[test]
    fn country_without_bank_code_keeps_its_slot() {
        for wire in [
            b"HKTAU:8:2+G+card+++123::246:'".as_slice(),
            b"HKTAU:8:3+G+card+++::123::246:'",
        ] {
            let payload = parse(wire).expect("valid nested bank identifier");
            let mut out = Vec::new();
            payload
                .write_to(8, None, &mut MessageWriter::new(&mut out))
                .expect("write");
            assert_eq!(out, wire);
        }
        assert!(parse(b"HKTAU:8:2+G+card+++123::246'").is_err());
        assert!(parse(b"HKTAU:8:3+G+card+++::123::246'").is_err());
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
            assert!(parse(wire).is_err(), "rejected fixture: {wire:?}");
        }
    }

    /// Checks header reference emission and atomic failure for public inputs.
    #[test]
    fn writes_parameters_atomically() {
        let mut p = Payload::Parameters(
            Version::V3,
            JobParameters::new(2, 1, SecurityClass::NoService).expect("valid limits"),
            super::Requirements {
                list: false,
                sequence: true,
                atc_tan: false,
                account: true,
                card_types: vec![3, 4],
            },
        );
        let mut out = Vec::new();
        p.write_to(9, Some(2), &mut MessageWriter::new(&mut out))
            .expect("valid header");
        let expected = b"HITAUS:9:3:2+2+1+0+N:J:N:J:J:3:4'";
        assert_eq!(out, expected);
        if let Payload::Parameters(_, _, r) = &mut p {
            r.card_types = vec![0; 100];
        }
        assert!(
            p.write_to(9, Some(2), &mut MessageWriter::new(&mut out))
                .is_err()
        );
        assert_eq!(out, expected);
    }
}
