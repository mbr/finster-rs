//! Encodes and decodes TAN consumption reports (PIN/TAN C.4.1 and E.2.4).

use jiff::civil::{Date, Time};
use sec::Secret;

use super::{
    account::{Account, Layout},
    append, optional,
};
use crate::{
    field::job::JobParameters,
    security::{SecurityError, groups, number, read_job, shape},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WireText, WriteError},
    },
};

/// Describes a TAN usage request, bank report, or parameter segment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Payload {
    /// Requests all usage information with the original header-only order.
    RequestV1,
    /// Requests usage information within optional date bounds.
    RequestV2 {
        /// First date to report.
        from: Option<Date>,
        /// Last date to report.
        until: Option<Date>,
    },
    /// Reports consumption for one list.
    Report {
        /// Segment and TAN information element version.
        version: u16,
        /// List metadata and individual TANs.
        report: Report,
    },
    /// Advertises order limits for a particular segment version.
    Parameters {
        /// Supported order version.
        version: u16,
        /// Common parameter fields.
        header: JobParameters,
    },
}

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
    fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        let v = s.version();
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
        let time = self
            .time
            .map(|t| {
                if t.subsec_nanosecond() != 0 {
                    Err(WriteError::InvalidField("time"))
                } else {
                    Ok(t.strftime("%H%M%S").to_string())
                }
            })
            .transpose()?;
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

/// Decodes a request, report, or parameter segment without dialog state.
pub fn decode(s: &ParsedSegment) -> Result<Payload, SecurityError> {
    let v = s.version();
    if !matches!(v, 1 | 2) {
        return Err(SecurityError::Unsupported);
    }
    match s.seg_type() {
        "HKTAZ" if v == 1 => {
            super::check_reference(s.seg_type(), s.reference())?;
            groups(s, 0, 0)?;
            Ok(Payload::RequestV1)
        }
        "HKTAZ" => {
            super::check_reference(s.seg_type(), s.reference())?;
            groups(s, 0, 2)?;
            for g in 0..2 {
                if s.deg(g).is_some() {
                    shape(s, g, 0, 1)?;
                }
            }
            Ok(Payload::RequestV2 {
                from: date(optional(s, 0, 0, 8)?)?,
                until: date(optional(s, 1, 0, 8)?)?,
            })
        }
        "HITAZS" => {
            super::check_reference(s.seg_type(), s.reference())?;
            groups(s, 3, 3)?;
            Ok(Payload::Parameters {
                version: v,
                header: read_job(s)?,
            })
        }
        "HITAZ" => {
            super::check_reference(s.seg_type(), s.reference())?;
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
                    .map(|g| Record::decode(s, g))
                    .collect::<Result<_, _>>()?,
            };
            report
                .validate(v)
                .map_err(|_| SecurityError::Field("list metadata"))?;
            Ok(Payload::Report { version: v, report })
        }
        _ => Err(SecurityError::Unsupported),
    }
}

impl Payload {
    /// Appends the segment with the supplied numbering and optional reference.
    pub fn write_to(
        &self,
        n: u16,
        reference: Option<u16>,
        msg: &mut MessageWriter,
    ) -> Result<(), SecurityError> {
        match self {
            Self::RequestV1 => append(msg, "HKTAZ", n, 1, reference, |_| Ok(())),
            Self::RequestV2 { from, until } => append(msg, "HKTAZ", n, 2, reference, |seg| {
                let a = format_date(*from)?;
                let b = format_date(*until)?;
                scalars(seg, &[(a.as_deref(), 8), (b.as_deref(), 8)], false)
            }),
            Self::Report {
                version: v @ (1 | 2),
                report,
            } => append(msg, "HITAZ", n, *v, reference, |seg| report.write(*v, seg)),
            Self::Parameters {
                version: v @ (1 | 2),
                header,
            } => append(msg, "HITAZS", n, *v, reference, |seg| {
                header.write(seg);
                Ok(())
            }),
            _ => Err(SecurityError::Unsupported),
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::{date, time};
    use sec::Secret;

    use super::{Account, Payload, Record, Report, decode};
    use crate::{
        field::{
            BankId,
            job::{JobParameters, SecurityClass},
        },
        parse_message,
        security::SecurityError,
        wire::writer::MessageWriter,
    };

    /// Decodes an independently supplied wire segment, retaining its framing.
    fn parse(wire: &[u8]) -> Result<Payload, SecurityError> {
        decode(&parse_message(wire).expect("valid lexical fixture")[0])
    }

    /// Checks encoding and decoding against independent expectations.
    fn fixture(value: Payload, wire: &[u8], reference: Option<u16>) {
        let mut out = Vec::new();
        value
            .write_to(7, reference, &mut MessageWriter::new(&mut out))
            .expect("encode fixture");
        assert_eq!(out, wire);
        assert_eq!(parse(wire).expect("decode fixture"), value);
    }

    /// Checks independent request and parameter fixtures for both versions.
    #[test]
    fn requests_and_parameters_match_the_version_tables() {
        fixture(Payload::RequestV1, b"HKTAZ:7:1'", None);
        fixture(
            Payload::RequestV2 {
                from: None,
                until: Some(date(2024, 2, 29)),
            },
            b"HKTAZ:7:2++20240229'",
            None,
        );
        for v in [1, 2] {
            fixture(
                Payload::Parameters {
                    version: v,
                    header: JobParameters::new(17, 1, SecurityClass::NoService)
                        .expect("valid limits"),
                },
                format!("HITAZS:7:{v}:3+17+1+0'").as_bytes(),
                Some(3),
            );
        }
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
            Payload::Report {
                version: 1,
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
        fixture(Payload::Report{version:2,report},b"HITAZ:7:2:3++++++99:fee?:refund:test?+tan:20240229:090807:GB123:BANKGB22:::::::123:01:280:10000000+0'",Some(3));
    }

    /// Keeps both the absent fee account and the final nested bank-code slot.
    #[test]
    fn transaction_account_without_a_fee_account() {
        let wire = b"HITAZ:7:2:3++++++7:::::::::::::123::246:'";
        let payload = parse(wire).expect("fixed-width account");
        let Payload::Report { report, .. } = &payload else {
            panic!("expected usage report")
        };
        let record = &report.records[0];
        assert!(record.fee_account.is_none());
        let account = record
            .transaction_account
            .as_ref()
            .expect("transaction account")
            .reveal();
        assert_eq!(account.number.as_deref(), Some("123"));
        assert_eq!(account.bank.as_ref().expect("bank").country.as_str(), "246");
        let mut out = Vec::new();
        payload
            .write_to(7, Some(3), &mut MessageWriter::new(&mut out))
            .expect("write");
        assert_eq!(out, wire);
        assert!(parse(b"HITAZ:7:2:3++++++7:::::::::::::123::246'").is_err());
        assert!(parse(b"HITAZ:7:2:3++++++7:::::::::::::123::280:'").is_err());
    }

    /// Exercises malformed fields, misplaced data and repetition boundaries.
    #[test]
    fn rejects_version_mismatches_malformed_fields_and_extra_repetitions() {
        for wire in [
            "HKTAZ:1:1+20240101'",
            "HKTAZ:1:2+20230229'",
            "HKTAZ:1:2+@0@'",
            "HITAZ:7:1:3'",
            "HITAZ:7:2:3+X'",
            "HITAZ:7:2:3++++0001'",
            "HITAZ:7:1:3+A+list++++0::123'",
            "HITAZ:7:1:3+A+list++++7:::::x'",
            "HITAZ:7:2:3++++++13'",
            "HITAZ:7:2:3++++++7:unexpected'",
            "HITAZ:7:2:3++++++7::@0@'",
            "HITAZ:7:2:3++++++7::::090000'",
            "HITAZ:7:2:3++++++7:::20240101:090060'",
            "HITAZ:7:2:3++++++7:::::IBAN'",
            "HITAZS:7:1:3+1+4+0'",
            "HITAZS:7:2:3+1+0+0+1'",
            "HITAZS:7:3:3+1+0+0'",
        ] {
            assert!(parse(wire.as_bytes()).is_err(), "{wire}");
        }
        let prefix = "HITAZ:7:2:3+++++";
        assert!(parse(format!("{prefix}{}'", "+0".repeat(999)).as_bytes()).is_ok());
        assert!(parse(format!("{prefix}{}'", "+0".repeat(1000)).as_bytes()).is_err());
    }

    /// Checks redaction and atomic failure after writing the list metadata.
    #[test]
    fn invalid_outgoing_record_rolls_back_the_whole_segment() {
        let Payload::Report {
            version,
            mut report,
        } = parse(b"HITAZ:7:2:3++++++99::private'").expect("valid report")
        else {
            panic!("expected report")
        };
        assert!(!format!("{report:?}").contains("private"));
        report.records[0].reason = 13;
        let mut out = b"prefix".to_vec();
        assert!(
            Payload::Report { version, report }
                .write_to(7, Some(3), &mut MessageWriter::new(&mut out))
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }
}
