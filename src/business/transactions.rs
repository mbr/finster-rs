//! Version-specific business orders and replies from the multibank message spec.

use jiff::civil::Date;

use crate::{
    business::{Error, check_header, reject_binary, sal::Account},
    wire::{ParsedSegment, RawDe, RawDeg, RawSegment, writer::WireText},
};

/// The bank's acknowledgement of an order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderReceipt {
    /// Bank-assigned identifier, if returned.
    pub order_id: Option<String>,
}

/// Order identifiers after a change to an existing order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangedOrder {
    /// Identifier valid after the change.
    pub order_id: String,
    /// Prior identifier, when reported by the bank.
    pub previous_order_id: Option<String>,
}

/// Reads an optional scalar, accepting explicit empty positions.
fn scalar(seg: &ParsedSegment, index: usize) -> Result<Option<&[u8]>, Error> {
    match seg.deg(index).map(|g| g.0.as_slice()) {
        None | Some([]) => Ok(None),
        Some([RawDe(bytes)]) => Ok((!bytes.is_empty()).then_some(bytes.as_slice())),
        _ => Err(Error::Invalid("expected a scalar")),
    }
}

/// Validates the canonical FinTS `an` repertoire and unescaped length.
fn check_text(text: &str, max: usize) -> Result<(), Error> {
    if !(1..=max).contains(&text.chars().count()) || text.trim_matches(' ') != text {
        return Err(Error::Invalid("invalid text length or padding"));
    }
    WireText::an(text)
        .map(|_| ())
        .map_err(|_| Error::Invalid("invalid text repertoire"))
}

/// Decodes a Latin-1 scalar without interpreting its contents as UTF-8.
fn text(seg: &ParsedSegment, index: usize, max: usize) -> Result<Option<String>, Error> {
    scalar(seg, index)?
        .map(|bytes| {
            if bytes.len() > max {
                return Err(Error::Invalid("text exceeds field width"));
            }
            let value: String = bytes.iter().copied().map(char::from).collect();
            check_text(&value, max)?;
            Ok(value)
        })
        .transpose()
}

/// Wraps an unescaped scalar in its own group.
fn group(bytes: Vec<u8>) -> RawDeg {
    RawDeg(vec![RawDe(bytes)])
}

/// Encodes an optional text scalar including an omission placeholder.
fn text_group(value: Option<&str>, max: usize) -> Result<RawDeg, Error> {
    let Some(value) = value else {
        return Ok(group(Vec::new()));
    };
    check_text(value, max)?;
    Ok(group(value.chars().map(|c| c as u8).collect()))
}

/// Rejects additional groups, including unmodeled optional positions.
fn end(seg: &ParsedSegment, width: usize) -> Result<(), Error> {
    if seg.deg(width).is_some() {
        return Err(Error::Invalid("unexpected trailing transaction field"));
    }
    Ok(())
}

impl OrderReceipt {
    /// Reads the single optional order identification.
    fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        end(seg, 1)?;
        Ok(Self {
            order_id: text(seg, 0, 99)?,
        })
    }

    /// Writes the order identification.
    fn groups(&self) -> Result<Vec<RawDeg>, Error> {
        Ok(vec![text_group(self.order_id.as_deref(), 99)?])
    }
}

impl ChangedOrder {
    /// Reads the current and optional previous identifications.
    fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        end(seg, 2)?;
        Ok(Self {
            order_id: text(seg, 0, 99)?.ok_or(Error::Invalid("missing current order ID"))?,
            previous_order_id: text(seg, 1, 99)?,
        })
    }

    /// Writes the current ID before the previous ID.
    fn groups(&self) -> Result<Vec<RawDeg>, Error> {
        Ok(vec![
            text_group(Some(&self.order_id), 99)?,
            text_group(self.previous_order_id.as_deref(), 99)?,
        ])
    }
}

/// Selection and continuation fields of a paged account inquiry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inquiry {
    /// A customer's account, even for an all-accounts inquiry.
    pub account: Account,
    /// Whether to include other accounts in the result.
    pub all_accounts: bool,
    /// Positive maximum result count, subject to bank parameters.
    pub max_entries: Option<u16>,
    /// Continuation value supplied by the bank.
    pub continuation: Option<String>,
}

/// Account inquiry with optional start and end dates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PeriodInquiry {
    /// Account selection and paging controls.
    pub inquiry: Inquiry,
    /// First date of the requested period.
    pub start: Option<Date>,
    /// Last date of the requested period.
    pub end: Option<Date>,
}

/// Reads an optional date, checking the calendar as well as the field width.
fn read_date(seg: &ParsedSegment, index: usize) -> Result<Option<Date>, Error> {
    scalar(seg, index)?
        .map(|bytes| {
            if bytes.len() != 8 || !bytes.iter().all(u8::is_ascii_digit) {
                return Err(Error::Invalid("expected YYYYMMDD"));
            }
            Date::strptime("%Y%m%d", bytes).map_err(|_| Error::Invalid("invalid inquiry date"))
        })
        .transpose()
}

/// Writes a calendar date with a four-digit year.
fn date_group(date: Option<Date>) -> Result<RawDeg, Error> {
    if date.is_some_and(|d| d.year() < 0) {
        return Err(Error::Invalid("negative inquiry year"));
    }
    Ok(group(
        date.map(|d| d.strftime("%Y%m%d").to_string().into_bytes())
            .unwrap_or_default(),
    ))
}

impl Inquiry {
    /// Reads the fields shared by dated and undated inquiries.
    fn read_at(seg: &ParsedSegment, paging: usize) -> Result<Self, Error> {
        end(seg, paging + 2)?;
        let max_entries = scalar(seg, paging)?
            .map(|b| {
                if b.len() > 4 || b[0] == b'0' || !b.iter().all(u8::is_ascii_digit) {
                    return Err(Error::Invalid("invalid maximum entry count"));
                }
                Ok(b.iter().fold(0u16, |n, &c| n * 10 + u16::from(c - b'0')))
            })
            .transpose()?;
        Ok(Self {
            account: Account::decode_kti(seg, 0)?,
            all_accounts: match scalar(seg, 1)? {
                Some(b"J") => true,
                Some(b"N") => false,
                _ => return Err(Error::Invalid("invalid all-accounts flag")),
            },
            max_entries,
            continuation: text(seg, paging + 1, 35)?,
        })
    }

    /// Writes account selection, any date slots, then the paging fields.
    fn with_dates(&self, dates: impl IntoIterator<Item = RawDeg>) -> Result<Vec<RawDeg>, Error> {
        if self.max_entries.is_some_and(|n| !(1..=9999).contains(&n)) {
            return Err(Error::Invalid("invalid maximum entry count"));
        }
        let mut groups = vec![
            self.account.encode_kti()?,
            group(vec![if self.all_accounts { b'J' } else { b'N' }]),
        ];
        groups.extend(dates);
        groups.push(group(
            self.max_entries
                .map(|n| n.to_string().into_bytes())
                .unwrap_or_default(),
        ));
        groups.push(text_group(self.continuation.as_deref(), 35)?);
        Ok(groups)
    }

    /// Reads an undated inquiry.
    fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        Self::read_at(seg, 2)
    }

    /// Writes an undated inquiry.
    fn groups(&self) -> Result<Vec<RawDeg>, Error> {
        self.with_dates([])
    }
}

impl PeriodInquiry {
    /// Reads the date slots between account selection and pagination.
    fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        Ok(Self {
            inquiry: Inquiry::read_at(seg, 4)?,
            start: read_date(seg, 2)?,
            end: read_date(seg, 3)?,
        })
    }

    /// Writes the date slots, preserving gaps before later fields.
    fn groups(&self) -> Result<Vec<RawDeg>, Error> {
        self.inquiry
            .with_dates([date_group(self.start)?, date_group(self.end)?])
    }
}

/// Binds each verified identifier/version pair to exactly one body type.
macro_rules! layouts {
    ($($variant:ident($body:ident) = ($code:literal, $version:literal);)+) => {
        /// Complete transaction layouts accepted by this module.
        pub const LAYOUTS: &[(&str, u16)] = &[$(($code, $version)),+];

        /// Transaction bodies distinguished by segment identifier and version.
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub enum Transactions {
            $(#[doc = concat!("`", $code, "` segment, version ", $version, ".")]
            $variant($body)),+
        }

        impl Transactions {
            /// Reads a transaction under its exact versioned schema.
            pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
                match (seg.seg_type(), seg.version()) {
                    $(($code, $version) => {
                        check_header($code, seg.seg_num(), seg.reference())?;
                        reject_binary(seg)?;
                        Ok(Self::$variant($body::decode(seg)?))
                    },)+
                    _ => Err(Error::Unsupported),
                }
            }

            /// Encodes the body with the supplied segment number and reference.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<RawSegment, Error> {
                let (code, version, mut groups) = match self {
                    $(Self::$variant(body) => {
                        check_header($code, number, reference)?;
                        ($code, $version, body.groups()?)
                    },)+
                };
                while groups.last().is_some_and(|g| matches!(g.0.as_slice(), [RawDe(b)] if b.is_empty())) {
                    groups.pop();
                }
                let mut header = vec![RawDe(code.as_bytes().to_vec()), RawDe(number.to_string().into_bytes()), RawDe(version.to_string().into_bytes())];
                if let Some(r) = reference { header.push(RawDe(r.to_string().into_bytes())); }
                groups.insert(0, RawDeg(header));
                Ok(RawSegment(groups))
            }
        }
    };
}

layouts! {
    Hkkaz7(PeriodInquiry) = ("HKKAZ", 7);
    Hkuta1(PeriodInquiry) = ("HKUTA", 1);
    Hkuta2(PeriodInquiry) = ("HKUTA", 2);
    Hkkan7(Inquiry) = ("HKKAN", 7);
    Hkkif3(Inquiry) = ("HKKIF", 3);
    Hkkif4(Inquiry) = ("HKKIF", 4);
    Hkkif5(Inquiry) = ("HKKIF", 5);
    Hkkif6(Inquiry) = ("HKKIF", 6);
    Hkkif7(Inquiry) = ("HKKIF", 7);
    Hippe1(OrderReceipt) = ("HIPPE", 1);
    Hicse1(OrderReceipt) = ("HICSE", 1);
    Hicve1(OrderReceipt) = ("HICVE", 1);
    Hidse1(OrderReceipt) = ("HIDSE", 1);
    Hidse2(OrderReceipt) = ("HIDSE", 2);
    Hidsc1(OrderReceipt) = ("HIDSC", 1);
    Hibse1(OrderReceipt) = ("HIBSE", 1);
    Hibse2(OrderReceipt) = ("HIBSE", 2);
    Hidde1(OrderReceipt) = ("HIDDE", 1);
    Hicme1(OrderReceipt) = ("HICME", 1);
    Hidme1(OrderReceipt) = ("HIDME", 1);
    Hidme2(OrderReceipt) = ("HIDME", 2);
    Hidmc1(OrderReceipt) = ("HIDMC", 1);
    Hibme1(OrderReceipt) = ("HIBME", 1);
    Hibme2(OrderReceipt) = ("HIBME", 2);
    Hicsa1(ChangedOrder) = ("HICSA", 1);
    Hicdn1(ChangedOrder) = ("HICDN", 1);
    Hicdu1(ChangedOrder) = ("HICDU", 1);
    Hidsa1(ChangedOrder) = ("HIDSA", 1);
    Hibsa1(ChangedOrder) = ("HIBSA", 1);
    Hiddn1(ChangedOrder) = ("HIDDN", 1);
    Hiddu1(ChangedOrder) = ("HIDDU", 1);
}
