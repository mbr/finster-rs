//! Payment files awaiting authorization (Messages C, pp. 570-571).
//!
//! The signature and file layouts come from Messages D, pp. 662-663 and
//! 710-711. Nested `btg`, `kik`, `kti` and `tsp` use Messages B and the
//! Formals field formats. File content and the referenced order are external
//! to this segment; the account cannot be matched to the debtor here.
//!
//! The file-information table lists format 0, but neither the format dictionary
//! nor the account allocation rules define it. Only formats 1 and 2 are usable.
//! Formals H.1.2 fixes signature positions; a shorter missing-signature group
//! must never be recognized by shape in a present-signature slot.

mod payload;

use ::serde::Deserialize;
use jiff::civil::{Date, Time};

use crate::{
    business::{
        Error,
        sal::{Account, Timestamp},
    },
    field::{Amount, BankId},
    segments::SegmentPayload,
    serde::value::Body,
    wire::{
        ParsedSegment, RawDe,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Defines the closed wire vocabulary of a file or signature attribute.
macro_rules! codes {
    ($(#[$meta:meta])* $name:ident { $($(#[$attr:meta])* $variant:ident = $code:literal),+ }) => {
        $(#[$meta])* #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name { $($(#[$attr])* $variant),+ }
        impl $name {
            /// Selects the documented code.
            fn parse(s: &str) -> Result<Self, Error> {
                match s { $($code => Ok(Self::$variant),)+ _ => Err(Error::Invalid(stringify!($name))) }
            }
            /// Returns the wire representation.
            fn code(self) -> &'static str { match self { $(Self::$variant => $code),+ } }
        }
    };
}
codes! {
    /// Payment file format.
    Format {
        /// Foreign payment file.
        Dtazv = "1",
        /// SEPA payment file.
        Sepa = "2"
    }
}
impl Format {
    /// Checks that the account supplies the identifiers used by this format.
    fn accepts(self, account: &Account) -> bool {
        match self {
            Self::Dtazv => account.national().is_some(),
            Self::Sepa => account.international().is_some(),
        }
    }
}

codes! {
    /// Payment direction.
    Direction {
        /// Credit transfer.
        Credit = "G",
        /// Direct debit.
        Debit = "L"
    }
}
codes! {
    /// Instruction already signed.
    Signed {
        /// Release the file.
        Release = "1",
        /// Delete the file.
        Delete = "2"
    }
}
codes! {
    /// Outstanding signature authority.
    Outstanding {
        /// Delete the file.
        Delete = "2",
        /// Release or delete the file.
        Either = "3"
    }
}

/// File information, dictionary version 3.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileInfo {
    /// Source file format.
    pub format: Format,
    /// Control sum over the file.
    pub total: Amount,
    /// Direction of the payments.
    pub direction: Direction,
    /// Number of payment records.
    pub payment_count: Option<u32>,
    /// Original execution date.
    pub execution: Option<Date>,
    /// Submitting party.
    pub submitter: Option<String>,
    /// File creation timestamp.
    pub created: Option<Timestamp>,
    /// Physical file identifier (`txt`).
    pub file_id: Option<String>,
    /// Bank-supplied hash display bytes (not a decoded digest).
    pub hash: Option<Vec<u8>>,
    /// Changed execution date.
    pub new_execution: Option<Date>,
    /// Supplementary information (`an` in this layout).
    pub additional: Option<String>,
}

/// Signing party at a particular institution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Signer {
    /// Institution at which the party signs.
    pub bank: BankId,
    /// Bank-assigned user identifier.
    pub user: Option<String>,
    /// Signer's name.
    pub name: Option<String>,
}

/// Signature already attached to the file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Present {
    /// Signing party.
    pub signer: Signer,
    /// Signed instruction.
    pub action: Signed,
    /// Time of signature.
    pub signed_at: Timestamp,
}

/// Signature still needed for the file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Missing {
    /// Party authorized to sign.
    pub signer: Signer,
    /// Permitted instruction, if specified.
    pub action: Option<Outstanding>,
}

/// One file reported in response to an `HKBAZ` request.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hibaz1 {
    /// Account containing the file.
    pub account: Account,
    /// Bank-assigned order identification.
    pub order_id: String,
    /// Payment file details.
    pub file: FileInfo,
    /// Existing signatures in wire order.
    pub present: [Option<Present>; 2],
    /// Outstanding signatures in wire order.
    pub missing: [Option<Missing>; 3],
}

/// Validates a required or empty Latin-1 text slot.
fn text(s: &str, max: usize, multiline: bool) -> Result<WireText<'_>, Error> {
    if s.trim_matches(' ') != s || s.chars().count() > max {
        return Err(Error::Invalid("HIBAZ text bounds"));
    }
    (if multiline {
        WireText::txt(s)
    } else {
        WireText::an(s)
    })
    .map_err(|_| Error::Invalid("HIBAZ text repertoire"))
}

/// Validates a string of exactly n decimal digits.
fn digits(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

/// Decodes a calendar date, rejecting invalid leap days.
fn date(s: &str) -> Result<Date, Error> {
    if !digits(s, 8) {
        return Err(Error::Invalid("HIBAZ date width"));
    }
    Date::strptime("%Y%m%d", s).map_err(|_| Error::Invalid("HIBAZ date"))
}

/// Reads the local date and optional time of a nested timestamp.
fn stamp(day: Option<String>, time: Option<String>) -> Result<Option<Timestamp>, Error> {
    let Some(day) = day else {
        return if time.is_none() {
            Ok(None)
        } else {
            Err(Error::Invalid("time without date"))
        };
    };
    let time = time
        .map(|s| {
            if !digits(&s, 6) || &s[4..] > "59" {
                return Err(Error::Invalid("HIBAZ time"));
            }
            Time::strptime("%H%M%S", s).map_err(|_| Error::Invalid("HIBAZ time"))
        })
        .transpose()?;
    Ok(Some(Timestamp {
        date: date(&day)?,
        time,
    }))
}

/// View of a width-checked positional group.
struct Group<'a> {
    /// Parsed fields, still unescaped Latin-1 bytes.
    fields: &'a [RawDe],
}
impl<'a> Group<'a> {
    /// Permits binary framing only in the file hash slot.
    fn read(seg: &'a ParsedSegment, i: usize, max: usize) -> Result<Self, Error> {
        let fields = &seg.deg(i).ok_or(Error::Invalid("missing HIBAZ group"))?.0;
        if fields.len() > max || (0..fields.len()).any(|j| seg.is_binary(i, j) && (i, j) != (2, 10))
        {
            return Err(Error::Invalid("HIBAZ group width or binary framing"));
        }
        Ok(Self { fields })
    }
    /// Decodes one nonempty text field with its positional bound.
    fn opt(&self, i: usize, max: usize) -> Result<Option<String>, Error> {
        let Some(de) = self.fields.get(i).filter(|d| !d.0.is_empty()) else {
            return Ok(None);
        };
        if de.0.len() > max {
            return Err(Error::Invalid("HIBAZ field length"));
        }
        let s: String = de.0.iter().copied().map(char::from).collect();
        text(&s, max, i == 9)?;
        Ok(Some(s))
    }
    /// Reads a mandatory text field.
    fn req(&self, i: usize, max: usize) -> Result<String, Error> {
        self.opt(i, max)?
            .ok_or(Error::Invalid("missing HIBAZ field"))
    }
    /// Reads a signature identity, including nested `kik` slots.
    fn signer(&self) -> Result<Signer, Error> {
        let bank = BankId {
            country: self.req(0, 3)?.parse()?,
            code: self.opt(1, 30)?,
        };
        super::institution::validate(&bank)?;
        let user = self.opt(2, 30)?;
        let name = self.opt(3, 35)?;
        if user.is_none() && name.is_none() {
            return Err(Error::Invalid("HIBAZ signer"));
        }
        Ok(Signer { bank, user, name })
    }
}

impl SegmentPayload for Hibaz1 {
    const TYPE: &'static str = "HIBAZ";
    const VERSION: u16 = 1;
    type DecodeError = Error;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        super::check_reference::<Self>(seg)?;
        if seg.deg(8).is_some() {
            return Err(Error::Invalid("too many HIBAZ groups"));
        }
        let account = Account::decode_kti(seg, 0)?;
        if account.national().is_some() && seg.deg(0).is_none_or(|g| g.0.len() != 6) {
            return Err(Error::Invalid("truncated nested kik"));
        }
        let order_id = Group::read(seg, 1, 1)?.req(0, 99)?;
        let g = Group::read(seg, 2, 13)?;
        let format = Format::parse(&g.req(0, 1)?)?;
        if !format.accepts(&account) {
            return Err(Error::Invalid("account incompatible with file format"));
        }
        let currency = g.req(2, 3)?.parse()?;
        let payment_count = g
            .opt(4, 7)?
            .map(|s| {
                if !digits(&s, s.len()) || (s.len() > 1 && s.starts_with('0')) {
                    return Err(Error::Invalid("HIBAZ payment count"));
                }
                s.parse().map_err(|_| Error::Invalid("HIBAZ payment count"))
            })
            .transpose()?;
        let created = stamp(g.opt(7, 8)?, g.opt(8, 6)?)?;
        if created.is_some() && g.fields.len() < 9 {
            return Err(Error::Invalid("truncated nested timestamp"));
        }
        let hash = match g.fields.get(10) {
            Some(de) if seg.is_binary(2, 10) && valid_hash(&de.0) => Some(de.0.clone()),
            Some(de) if seg.is_binary(2, 10) || !de.0.is_empty() => {
                return Err(Error::Invalid("HIBAZ hash framing or repertoire"));
            }
            _ => None,
        };
        let file = FileInfo {
            format,
            total: Amount {
                value: g.req(1, 15)?.parse()?,
                currency,
            },
            direction: Direction::parse(&g.req(3, 1)?)?,
            payment_count,
            execution: g.opt(5, 8)?.as_deref().map(date).transpose()?,
            submitter: g.opt(6, 35)?,
            created,
            file_id: g.opt(9, 35)?,
            hash,
            new_execution: g.opt(11, 8)?.as_deref().map(date).transpose()?,
            additional: g.opt(12, 200)?,
        };
        let mut present = [None, None];
        let mut missing = [None, None, None];
        for i in 3..8 {
            if seg.deg(i).is_none() {
                break;
            }
            let g = Group::read(seg, i, if i < 5 { 7 } else { 5 })?;
            if g.fields.len() <= 1 && g.fields.iter().all(|d| d.0.is_empty()) {
                continue;
            }
            let signer = g.signer()?;
            if i < 5 {
                if g.fields.len() != 7 {
                    return Err(Error::Invalid("misplaced or incomplete present signature"));
                }
                present[i - 3] = Some(Present {
                    signer,
                    action: Signed::parse(&g.req(4, 1)?)?,
                    signed_at: stamp(Some(g.req(5, 8)?), g.opt(6, 6)?)?
                        .ok_or(Error::Invalid("signature date"))?,
                });
            } else {
                missing[i - 5] = Some(Missing {
                    signer,
                    action: g
                        .opt(4, 1)?
                        .as_deref()
                        .map(Outstanding::parse)
                        .transpose()?,
                });
            }
        }
        Ok(Self {
            account,
            order_id,
            file,
            present,
            missing,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        let mut account = self
            .account
            .encode_kti()
            .map_err(|_| WriteError::InvalidField("HIBAZ account"))?;
        if self.account.national().is_some() {
            account.0.resize_with(6, || RawDe(Vec::new()));
        }
        seg.write_raw_body(&[account])?;
        seg.deg().de(output_text(Some(&self.order_id), 99, false)?);
        let f = &self.file;
        if !f.format.accepts(&self.account) {
            return Err(WriteError::InvalidField(
                "HIBAZ account incompatible with file format",
            ));
        }
        let count = f.payment_count.map(|n| n.to_string());
        let creation = f
            .created
            .as_ref()
            .map(|t| date_string(t.date))
            .transpose()?;
        let time = f
            .created
            .as_ref()
            .and_then(|t| t.time)
            .map(time_string)
            .transpose()?;
        let value = f.total.value.to_string();
        let execution = f.execution.map(date_string).transpose()?;
        let new_execution = f.new_execution.map(date_string).transpose()?;
        let fields = [
            Some(f.format.code()),
            Some(value.as_str()),
            Some(f.total.currency.as_str()),
            Some(f.direction.code()),
            count.as_deref(),
            execution.as_deref(),
            f.submitter.as_deref(),
            creation.as_deref(),
            time.as_deref(),
            f.file_id.as_deref(),
            None,
            new_execution.as_deref(),
            f.additional.as_deref(),
        ];
        let width = occupied(&fields).max(if f.hash.is_some() {
            11
        } else if f.created.is_some() {
            9
        } else {
            0
        });
        let mut group = seg.deg();
        let bounds = [1, 15, 3, 1, 7, 8, 35, 8, 6, 35, 0, 8, 200];
        for (i, s) in fields[..width].iter().enumerate() {
            if i == 10
                && let Some(h) = &f.hash
            {
                if !valid_hash(h) {
                    return Err(WriteError::InvalidField("HIBAZ hash"));
                }
                group.de_binary(h);
            } else {
                group.de(output_text(*s, bounds[i], i == 9)?);
            }
        }
        let present_width = if self.missing.iter().any(Option::is_some) {
            2
        } else {
            occupied(&self.present)
        };
        for p in &self.present[..present_width] {
            let Some(p) = p else {
                seg.deg();
                continue;
            };
            let day = date_string(p.signed_at.date)?;
            let time = p.signed_at.time.map(time_string).transpose()?;
            write_signature(
                seg,
                &p.signer,
                &[Some(p.action.code()), Some(&day), time.as_deref()],
                7,
            )?;
        }
        for m in &self.missing[..occupied(&self.missing)] {
            let Some(m) = m else {
                seg.deg();
                continue;
            };
            write_signature(seg, &m.signer, &[m.action.map(Outstanding::code)], 0)?;
        }
        Ok(())
    }
}

/// Checks the binary hash display's repertoire and wire width.
fn valid_hash(bytes: &[u8]) -> bool {
    (1..=512).contains(&bytes.len())
        && bytes
            .iter()
            .all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F' | b' '))
}

/// Returns the number of positions through the last occupied slot.
fn occupied<T>(slots: &[Option<T>]) -> usize {
    slots.iter().rposition(Option::is_some).map_or(0, |i| i + 1)
}

/// Preserves the distinction between absent and present text.
fn output_text(
    value: Option<&str>,
    max: usize,
    multiline: bool,
) -> Result<WireText<'_>, WriteError> {
    if value == Some("") {
        return Err(WriteError::InvalidField("empty HIBAZ text"));
    }
    text(value.unwrap_or_default(), max, multiline)
        .map_err(|_| WriteError::InvalidField("HIBAZ text"))
}

/// Writes a date only if the year fits the unsigned wire representation.
fn date_string(d: Date) -> Result<String, WriteError> {
    if d.year() < 0 {
        return Err(WriteError::InvalidField("HIBAZ year"));
    }
    Ok(d.strftime("%Y%m%d").to_string())
}

/// Rejects subsecond information not representable in a wire timestamp.
fn time_string(t: Time) -> Result<String, WriteError> {
    if t.subsec_nanosecond() != 0 {
        return Err(WriteError::InvalidField("HIBAZ time"));
    }
    Ok(t.strftime("%H%M%S").to_string())
}

/// Emits shared identity positions followed by role-specific fields.
fn write_signature(
    seg: &mut SegmentWriter<'_>,
    s: &Signer,
    suffix: &[Option<&str>],
    min: usize,
) -> Result<(), WriteError> {
    if s.user.is_none() && s.name.is_none() {
        return Err(WriteError::InvalidField("HIBAZ signer"));
    }
    super::institution::validate(&s.bank)
        .map_err(|_| WriteError::InvalidField("HIBAZ signer bank"))?;
    let fields = [
        Some(s.bank.country.as_str()),
        s.bank.code.as_deref(),
        s.user.as_deref(),
        s.name.as_deref(),
    ];
    let fields: Vec<_> = fields.iter().chain(suffix).copied().collect();
    let width = occupied(&fields).max(min);
    let mut group = seg.deg();
    for (s, max) in fields[..width].iter().zip([3, 30, 30, 35, 1, 8, 6]) {
        group.de(output_text(*s, max, false)?);
    }
    Ok(())
}
