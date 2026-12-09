//! Encodes and decodes TAN consumption reports (PIN/TAN C.4.1 and E.2.4).

use ::serde::{Deserialize, Deserializer, Serialize, Serializer};
use jiff::civil::{Date, Time};
use sec::Secret;

use super::{
    Hitaz1, Hitaz2, Hitazs1, Hitazs2, Hktaz1, Hktaz2,
    account::{Account, Layout},
    check_reference, optional,
};
use crate::{
    security::{SecurityError, groups, number, read_job, shape},
    segments::SegmentPayload,
    serde::value::{Body, Element, Group},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Describes one TAN list and its usage records.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Report {
    /// List status code (`A`, `N`, `S`, or `V`).
    pub status: Option<char>,
    /// List identifier.
    pub list_number: Option<Secret<String>>,
    /// List creation date.
    pub created: Option<Date>,
    /// Number of TANs issued on the list.
    pub issued: Option<u16>,
    /// Number already consumed.
    pub consumed: Option<u16>,
    /// Individual usage records in wire order.
    pub records: Vec<Record>,
}

/// Describes a single TAN usage event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    /// Usage indicator, including institution-specific codes.
    pub reason: u16,
    /// Bank explanation for reason 99.
    pub explanation: Option<Secret<String>>,
    /// Reported TAN value.
    pub tan: Option<Secret<String>>,
    /// Local consumption date.
    pub date: Option<Date>,
    /// Local consumption time, to whole seconds.
    pub time: Option<Time>,
    /// Account charged for the TAN.
    pub fee_account: Option<Secret<Account>>,
    /// Account used in the transaction.
    pub transaction_account: Option<Secret<Account>>,
}

/// Parses a fixed-width local calendar date.
fn date(value: Option<String>) -> Result<Option<Date>, SecurityError> {
    value
        .map(|s| {
            if digits(&s, 8) {
                Date::strptime("%Y%m%d", &s).map_err(|_| SecurityError::Field("date"))
            } else {
                Err(SecurityError::Field("date"))
            }
        })
        .transpose()
}

/// Tests a positional decimal field without dropping leading zeroes.
fn digits(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|c| c.is_ascii_digit())
}

/// Parses a whole-second local time, without normalizing leap seconds.
fn time(value: Option<String>) -> Result<Option<Time>, SecurityError> {
    value
        .map(|s| {
            if digits(&s, 6) && &s[4..] < "60" {
                Time::strptime("%H%M%S", &s).map_err(|_| SecurityError::Field("time"))
            } else {
                Err(SecurityError::Field("time"))
            }
        })
        .transpose()
}

impl Record {
    /// Checks version-specific conditions on one TAN information group.
    fn validate(&self, v: u16) -> Result<(), WriteError> {
        if !matches!(self.reason, 0..=12 | 20..=24 | 50..=99)
            || self.reason != 99 && self.explanation.is_some()
            || self.time.is_some() && self.date.is_none()
            || v == 1
                && (self.fee_account.is_some()
                    || self.transaction_account.is_some()
                    || self.reason == 0 && (self.tan.is_some() || self.date.is_some()))
        {
            return Err(WriteError::InvalidField("TAN information"));
        }
        Ok(())
    }

    /// Decodes the fields in PIN/TAN's versioned TAN information dictionary.
    fn decode(s: &ParsedSegment, g: usize, v: u16) -> Result<Self, SecurityError> {
        shape(s, g, 1, if v == 1 { 5 } else { 17 })?;
        let record = Self {
            reason: number(s, g, 0, 2)? as u16,
            explanation: optional(s, g, 1, 99)?.map(Secret::new),
            tan: optional(s, g, 2, 99)?.map(Secret::new),
            date: date(optional(s, g, 3, 8)?)?,
            time: time(optional(s, g, 4, 6)?)?,
            fee_account: Account::decode(s, g, 5, Layout::Embedded)?.map(Secret::new),
            transaction_account: Account::decode(s, g, 11, Layout::Embedded)?.map(Secret::new),
        };
        record
            .validate(v)
            .map_err(|_| SecurityError::Field("TAN information"))?;
        Ok(record)
    }

    /// Writes a TAN information group, padding both nested account positions.
    fn write(&self, v: u16, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.validate(v)?;
        let reason = self.reason.to_string();
        let date = format_date(self.date)?;
        let time = format_time(self.time)?;
        let mut fields = vec![
            (Some(reason.as_str()), 2),
            (secret(&self.explanation), 99),
            (secret(&self.tan), 99),
            (date.as_deref(), 8),
            (time.as_deref(), 6),
        ];
        let empty = Account::default();
        let accounts = [&self.fee_account, &self.transaction_account];
        let count = accounts
            .iter()
            .rposition(|a| a.is_some())
            .map_or(0, |i| i + 1);
        for a in &accounts[..count] {
            let a = match a {
                Some(a) => {
                    a.reveal().validate(Layout::Embedded)?;
                    a.reveal()
                }
                None => &empty,
            };
            fields.extend(a.fields(Layout::Embedded));
        }
        if count == 0 {
            fields.truncate(used(&fields));
        }
        let mut group = seg.deg();
        for (s, max) in fields {
            group.de(wire(s, max)?);
        }
        Ok(())
    }
}

/// Borrows a sensitive alphanumeric field only while writing.
fn secret(s: &Option<Secret<String>>) -> Option<&str> {
    s.as_ref().map(|s| s.reveal().as_str())
}

/// Returns the prefix ending at the last populated position.
fn used(fields: &[(Option<&str>, usize)]) -> usize {
    fields
        .iter()
        .rposition(|(s, _)| s.is_some())
        .map_or(0, |i| i + 1)
}

/// Encodes an optional text slot without silently normalizing invalid content.
fn wire(s: Option<&str>, max: usize) -> Result<WireText<'_>, WriteError> {
    match s {
        Some(v) if v.trim_matches(' ') == v => WireText::an_required(v, max, "usage field"),
        Some(_) => Err(WriteError::InvalidField("usage field")),
        None => WireText::an(""),
    }
}

/// Formats a time without discarding fractional seconds.
fn format_time(t: Option<Time>) -> Result<Option<String>, WriteError> {
    t.map(|t| {
        if t.subsec_nanosecond() != 0 {
            Err(WriteError::InvalidField("time"))
        } else {
            Ok(t.strftime("%H%M%S").to_string())
        }
    })
    .transpose()
}

/// Formats only dates representable by the unsigned four-digit year.
fn format_date(d: Option<Date>) -> Result<Option<String>, WriteError> {
    d.map(|d| {
        if d.year() < 0 {
            Err(WriteError::InvalidField("date"))
        } else {
            Ok(format!("{:04}{:02}{:02}", d.year(), d.month(), d.day()))
        }
    })
    .transpose()
}

/// Emits optional scalar groups with positional holes before later data.
fn scalars(
    seg: &mut SegmentWriter,
    fields: &[(Option<&str>, usize)],
    pad: bool,
) -> Result<(), WriteError> {
    for &(s, max) in &fields[..if pad { fields.len() } else { used(fields) }] {
        seg.deg().de(wire(s, max)?);
    }
    Ok(())
}

impl Report {
    /// Checks metadata presence, status codes, and report limits.
    fn validate(&self, v: u16) -> Result<(), WriteError> {
        if v == 1 && (self.status.is_none() || self.list_number.is_none())
            || self
                .status
                .is_some_and(|c| !matches!(c, 'A' | 'N' | 'S' | 'V'))
            || self.records.len() > 999
            || [self.issued, self.consumed]
                .into_iter()
                .flatten()
                .any(|n| n > 9999)
        {
            return Err(WriteError::InvalidField("list metadata"));
        }
        Ok(())
    }

    /// Emits metadata before the repeating information groups.
    fn write(&self, v: u16, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.validate(v)?;
        let status = self.status.map(|c| c.to_string());
        let created = format_date(self.created)?;
        let issued = self.issued.map(|i| i.to_string());
        let consumed = self.consumed.map(|i| i.to_string());
        scalars(
            seg,
            &[
                (status.as_deref(), 1),
                (secret(&self.list_number), 20),
                (created.as_deref(), 8),
                (issued.as_deref(), 4),
                (consumed.as_deref(), 4),
            ],
            !self.records.is_empty(),
        )?;
        for r in &self.records {
            r.write(v, seg)?;
        }
        Ok(())
    }
}

impl SegmentPayload for Hktaz1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HKTAZ";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference::<Self>(s)?;
        groups(s, 0, 0)?;
        Ok(Self)
    }

    fn write(&self, _: &mut SegmentWriter) -> Result<(), WriteError> {
        Ok(())
    }
}

impl SegmentPayload for Hktaz2 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HKTAZ";
    const VERSION: u16 = 2;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference::<Self>(s)?;
        groups(s, 0, 2)?;
        for g in 0..2 {
            if s.deg(g).is_some() {
                shape(s, g, 0, 1)?;
            }
        }
        Ok(Self {
            from: date(optional(s, 0, 0, 8)?)?,
            until: date(optional(s, 1, 0, 8)?)?,
        })
    }

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        let from = format_date(self.from)?;
        let until = format_date(self.until)?;
        scalars(seg, &[(from.as_deref(), 8), (until.as_deref(), 8)], false)
    }
}

impl Report {
    /// Decodes metadata and repeating usage information from a checked header.
    fn decode(s: &ParsedSegment, v: u16) -> Result<Self, SecurityError> {
        groups(s, if v == 1 { 2 } else { 0 }, 1004)?;
        for g in 0..5 {
            if s.deg(g).is_some() {
                shape(s, g, 0, 1)?;
            }
        }
        let count = |g| {
            if !s.is_binary(g, 0) && s.de(g, 0).is_none_or(<[u8]>::is_empty) {
                Ok(None)
            } else {
                number(s, g, 0, 4).map(|n| Some(n as u16))
            }
        };
        let report = Report {
            status: optional(s, 0, 0, 1)?.and_then(|s| s.chars().next()),
            list_number: optional(s, 1, 0, 20)?.map(Secret::new),
            created: date(optional(s, 2, 0, 8)?)?,
            issued: count(3)?,
            consumed: count(4)?,
            records: (5..1004)
                .take_while(|&g| s.deg(g).is_some())
                .map(|g| Record::decode(s, g, v))
                .collect::<Result<_, _>>()?,
        };
        report
            .validate(v)
            .map_err(|_| SecurityError::Field("list metadata"))?;
        Ok(report)
    }
}

/// Reads a bounded optional text position without conflating binary and text.
fn slot(group: &[Element], index: usize, max: usize) -> Result<Option<&str>, WriteError> {
    match group.get(index) {
        None | Some(Element::Omitted) => Ok(None),
        Some(Element::Text(s)) => {
            wire(Some(s), max)?;
            Ok(Some(s))
        }
        Some(Element::Binary(_)) => Err(WriteError::InvalidField("usage field")),
    }
}

/// Parses a bounded canonical decimal position.
fn decimal(s: Option<&str>) -> Result<Option<u16>, WriteError> {
    s.map(|s| {
        if !s.bytes().all(|c| c.is_ascii_digit()) || s.len() > 1 && s.starts_with('0') {
            return Err(WriteError::InvalidField("number"));
        }
        s.parse().map_err(|_| WriteError::InvalidField("number"))
    })
    .transpose()
}

/// Reads a nested account at its fixed physical offset.
fn account_at(fields: &[Element], start: usize) -> Result<Option<Secret<Account>>, WriteError> {
    let suffix = fields.get(start..).unwrap_or_default();
    Account::from_elements(&suffix[..suffix.len().min(6)], Layout::Embedded)
        .map(|account| account.map(Secret::new))
        .map_err(|_| WriteError::InvalidField("embedded account"))
}

/// Builds a validated physical text slot.
fn element(value: Option<&str>, max: usize) -> Result<Element, WriteError> {
    wire(value, max)?;
    Ok(value.map_or(Element::Omitted, |s| Element::Text(s.to_owned())))
}

impl Record {
    /// Interprets a versioned TAN information group.
    fn from_group(group: &Group, v: u16) -> Result<Self, WriteError> {
        let fields = &group.0;
        if fields.len() > if v == 1 { 5 } else { 17 } {
            return Err(WriteError::InvalidField("TAN information"));
        }
        let at = |i, max| slot(fields, i, max);
        let record = Self {
            reason: decimal(at(0, 2)?)?.ok_or(WriteError::InvalidField("reason"))?,
            explanation: at(1, 99)?.map(|s| Secret::new(s.to_owned())),
            tan: at(2, 99)?.map(|s| Secret::new(s.to_owned())),
            date: date(at(3, 8)?.map(str::to_owned))
                .map_err(|_| WriteError::InvalidField("date"))?,
            time: time(at(4, 6)?.map(str::to_owned))
                .map_err(|_| WriteError::InvalidField("time"))?,
            fee_account: account_at(fields, 5)?,
            transaction_account: account_at(fields, 11)?,
        };
        record.validate(v)?;
        Ok(record)
    }

    /// Constructs one group, preserving the full width of present accounts.
    fn to_group(&self, v: u16) -> Result<Group, WriteError> {
        self.validate(v)?;
        let time = format_time(self.time)?;
        let mut fields = vec![
            Element::Text(self.reason.to_string()),
            element(secret(&self.explanation), 99)?,
            element(secret(&self.tan), 99)?,
            element(format_date(self.date)?.as_deref(), 8)?,
            element(time.as_deref(), 6)?,
        ];
        if self.fee_account.is_none() && self.transaction_account.is_none() {
            while fields.last() == Some(&Element::Omitted) {
                fields.pop();
            }
        }
        for (start, account) in [(5, &self.fee_account), (11, &self.transaction_account)] {
            if let Some(account) = account {
                account.reveal().validate(Layout::Embedded)?;
                fields.resize(start, Element::Omitted);
                for (s, max) in account.reveal().fields(Layout::Embedded) {
                    fields.push(element(s, max)?);
                }
            }
        }
        Ok(Group(fields))
    }
}

impl Report {
    /// Interprets scalar metadata followed by repeating record groups.
    fn from_body(body: Body, v: u16) -> Result<Self, WriteError> {
        if body.0.len() > 1004 {
            return Err(WriteError::InvalidField("group count"));
        }
        let at = |i: usize, max| match body.0.get(i) {
            Some(g) if g.0.len() > 1 => Err(WriteError::InvalidField("list metadata")),
            Some(g) => slot(&g.0, 0, max),
            None => Ok(None),
        };
        let report = Self {
            status: at(0, 1)?.and_then(|s| s.chars().next()),
            list_number: at(1, 20)?.map(|s| Secret::new(s.to_owned())),
            created: date(at(2, 8)?.map(str::to_owned))
                .map_err(|_| WriteError::InvalidField("date"))?,
            issued: decimal(at(3, 4)?)?,
            consumed: decimal(at(4, 4)?)?,
            records: body
                .0
                .iter()
                .skip(5)
                .map(|g| Record::from_group(g, v))
                .collect::<Result<_, _>>()?,
        };
        report.validate(v)?;
        Ok(report)
    }

    /// Constructs a physical body without the unused trailing metadata slots.
    fn to_body(&self, v: u16) -> Result<Body, WriteError> {
        self.validate(v)?;
        let mut groups = Vec::new();
        for (value, max) in [
            (self.status.map(|c| c.to_string()).as_deref(), 1),
            (secret(&self.list_number), 20),
            (format_date(self.created)?.as_deref(), 8),
            (self.issued.map(|n| n.to_string()).as_deref(), 4),
            (self.consumed.map(|n| n.to_string()).as_deref(), 4),
        ] {
            let group = match value {
                Some(s) => Group(vec![element(Some(s), max)?]),
                None => Group::default(),
            };
            groups.push(group);
        }
        if self.records.is_empty() {
            while groups.last().is_some_and(|g| g.0.is_empty()) {
                groups.pop();
            }
        }
        for record in &self.records {
            groups.push(record.to_group(v)?);
        }
        Ok(Body(groups))
    }
}

/// Implements the report codecs with version-specific field validation.
macro_rules! report_codec {
    ($name:ident, $v:literal) => {
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.report
                    .to_body($v)
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Ok(Self {
                    report: Report::from_body(Body::deserialize(deserializer)?, $v)
                        .map_err(::serde::de::Error::custom)?,
                })
            }
        }

        impl SegmentPayload for $name {
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HITAZ";
            const VERSION: u16 = $v;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                check_reference::<Self>(s)?;
                Ok(Self {
                    report: Report::decode(s, Self::VERSION)?,
                })
            }

            fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
                self.report.write(Self::VERSION, seg)
            }
        }
    };
}

report_codec!(Hitaz1, 1);
report_codec!(Hitaz2, 2);

/// Implements the parameter codec for each supported TAN usage order.
macro_rules! parameter_codec {
    ($name:ident, $v:literal) => {
        impl SegmentPayload for $name {
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HITAZS";
            const VERSION: u16 = $v;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                check_reference::<Self>(s)?;
                groups(s, 3, 3)?;
                Ok(Self {
                    header: read_job(s)?,
                })
            }

            fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
                self.header.write(seg);
                Ok(())
            }
        }
    };
}

parameter_codec!(Hitazs1, 1);
parameter_codec!(Hitazs2, 2);

mod order;

#[cfg(test)]
mod tests {
    use jiff::civil::{date, time};
    use sec::Secret;

    use super::{Account, Hitaz1, Hitaz2, Hitazs1, Hitazs2, Hktaz1, Hktaz2, Record, Report};
    use crate::{
        field::{
            BankId,
            job::{JobParameters, SecurityClass},
        },
        parse_message,
        security::SecurityError,
        segments::{DecodeError, Segment, SegmentPayload},
        wire::writer::MessageWriter,
    };

    /// Decodes an independently supplied wire segment, retaining its framing.
    fn parse<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError<T::DecodeError>> {
        parse_message(wire).expect("valid lexical fixture")[0].decode_as::<T>()
    }

    /// Checks encoding and decoding against independent expectations.
    fn fixture<T: SegmentPayload<DecodeError = SecurityError> + std::fmt::Debug + PartialEq>(
        value: T,
        wire: &[u8],
        reference: Option<u16>,
    ) {
        let mut out = Vec::new();
        assert_eq!(parse::<T>(wire).expect("decode fixture"), value);
        let mut msg = MessageWriter::new(&mut out);
        if let Some(reference) = reference {
            let mut seg = msg
                .segment_with_reference(T::TYPE, 7, T::VERSION, reference)
                .expect("valid header");
            value.write(&mut seg).expect("encode fixture");
        } else {
            Segment::new(7, value)
                .write_to(&mut msg)
                .expect("encode fixture");
        }
        assert_eq!(out, wire);
    }

    /// Checks independent request and parameter fixtures for both versions.
    #[test]
    fn requests_and_parameters_match_the_version_tables() {
        fixture(Hktaz1, b"HKTAZ:7:1'", None);
        fixture(
            Hktaz2 {
                from: None,
                until: Some(date(2024, 2, 29)),
            },
            b"HKTAZ:7:2++20240229'",
            None,
        );
        let header = JobParameters::new(17, 1, SecurityClass::NoService).expect("valid limits");
        fixture(Hitazs1 { header }, b"HITAZS:7:1:3+17+1+0'", Some(3));
        fixture(Hitazs2 { header }, b"HITAZS:7:2:3+17+1+0'", Some(3));
    }

    /// Checks version-specific list headers, escaped TANs and account offsets.
    #[test]
    fn reports_match_versioned_records_and_nested_account_offsets() {
        let mut r = Record {
            reason: 99,
            explanation: Some(Secret::new("fee:refund".into())),
            tan: Some(Secret::new("test+tan".into())),
            date: Some(date(2024, 2, 29)),
            time: Some(time(9, 8, 7, 0)),
            fee_account: None,
            transaction_account: None,
        };
        let mut report = Report {
            status: Some('A'),
            list_number: Some(Secret::new("list".into())),
            created: None,
            issued: Some(100),
            consumed: Some(2),
            records: vec![r.clone()],
        };
        fixture(
            Hitaz1 {
                report: report.clone(),
            },
            b"HITAZ:7:1:3+A+list++100+2+99:fee?:refund:test?+tan:20240229:090807'",
            Some(3),
        );
        r.fee_account = Some(Secret::new(Account {
            iban: Some("GB123".parse().expect("IBAN")),
            bic: Some("BANKGB22".parse().expect("BIC")),
            ..Account::default()
        }));
        r.transaction_account = Some(Secret::new(Account {
            number: Some("123".into()),
            subaccount: Some("01".into()),
            bank: Some(BankId {
                country: "280".parse().expect("country"),
                code: Some("10000000".into()),
            }),
            ..Account::default()
        }));
        report = Report {
            records: vec![
                r,
                Record {
                    reason: 0,
                    explanation: None,
                    tan: None,
                    date: None,
                    time: None,
                    fee_account: None,
                    transaction_account: None,
                },
            ],
            ..Report::default()
        };
        fixture(Hitaz2 { report },b"HITAZ:7:2:3++++++99:fee?:refund:test?+tan:20240229:090807:GB123:BANKGB22:::::::123:01:280:10000000+0'",Some(3));
    }

    /// Keeps both the absent fee account and the final nested bank-code slot.
    #[test]
    fn transaction_account_without_a_fee_account() {
        let wire = b"HITAZ:7:2:3++++++7:::::::::::::123::246:'";
        let payload = parse::<Hitaz2>(wire).expect("fixed-width account");
        let record = &payload.report.records[0];
        assert!(record.fee_account.is_none());
        let account = record
            .transaction_account
            .as_ref()
            .expect("transaction account")
            .reveal();
        assert_eq!(account.number.as_deref(), Some("123"));
        assert_eq!(account.bank.as_ref().expect("bank").country.as_str(), "246");
        fixture(payload, wire, Some(3));
        assert!(parse::<Hitaz2>(b"HITAZ:7:2:3++++++7:::::::::::::123::246'").is_err());
        assert!(parse::<Hitaz2>(b"HITAZ:7:2:3++++++7:::::::::::::123::280:'").is_err());
    }

    /// Exercises malformed fields, misplaced data and repetition boundaries.
    #[test]
    fn rejects_version_mismatches_malformed_fields_and_extra_repetitions() {
        /// Requires the matching layout to reject a malformed body.
        fn rejects<T: SegmentPayload>(wire: &[u8]) {
            assert!(matches!(parse::<T>(wire), Err(DecodeError::Payload(_))));
        }
        rejects::<Hktaz1>(b"HKTAZ:1:1+20240101'");
        rejects::<Hktaz2>(b"HKTAZ:1:2+20230229'");
        rejects::<Hktaz2>(b"HKTAZ:1:2+@0@'");
        rejects::<Hitaz1>(b"HITAZ:7:1:3'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3+X'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++0001'");
        rejects::<Hitaz1>(b"HITAZ:7:1:3+A+list++++0::123'");
        rejects::<Hitaz1>(b"HITAZ:7:1:3+A+list++++7:::::x'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++++13'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++++7:unexpected'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++++7::@0@'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++++7::::090000'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++++7:::20240101:090060'");
        rejects::<Hitaz2>(b"HITAZ:7:2:3++++++7:::::IBAN'");
        rejects::<Hitazs1>(b"HITAZS:7:1:3+1+4+0'");
        rejects::<Hitazs2>(b"HITAZS:7:2:3+1+0+0+1'");
        assert!(matches!(
            parse::<Hitazs2>(b"HITAZS:7:3:3+1+0+0'"),
            Err(DecodeError::WrongLayout { .. })
        ));
        let prefix = "HITAZ:7:2:3+++++";
        assert!(parse::<Hitaz2>(format!("{prefix}{}'", "+0".repeat(999)).as_bytes()).is_ok());
        assert!(parse::<Hitaz2>(format!("{prefix}{}'", "+0".repeat(1000)).as_bytes()).is_err());
    }

    /// Checks redaction and atomic failure after writing the list metadata.
    #[test]
    fn invalid_outgoing_record_rolls_back_the_whole_segment() {
        let Hitaz2 { mut report } =
            parse::<Hitaz2>(b"HITAZ:7:2:3++++++99::private'").expect("valid report");
        assert!(!format!("{report:?}").contains("private"));
        report.records[0].reason = 13;
        let mut out = b"prefix".to_vec();
        assert!(
            MessageWriter::new(&mut out)
                .append_with_reference(Hitaz2::TYPE, 7, Hitaz2::VERSION, Some(3), |s| Hitaz2 {
                    report
                }
                .write(s))
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }
}
