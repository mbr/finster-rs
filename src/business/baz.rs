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

use jiff::civil::{Date, Time};

use crate::{
    business::{
        Error, check_header,
        sal::{Account, Amount, Timestamp},
    },
    wire::{
        ParsedSegment, RawDe,
        writer::{WireText, WriteDe},
    },
};

/// Verified response layouts.
pub const LAYOUTS: &[(&str, u16)] = &[("HIBAZ", 1)];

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
    /// Three-digit institution country.
    pub country: String,
    /// Institution code where used by the country.
    pub bank: Option<String>,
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
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Body {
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
        let country = self.req(0, 3)?;
        let bank = self.opt(1, 30)?;
        let valid = super::institution::valid(&country, bank.as_deref().unwrap_or_default());
        let user = self.opt(2, 30)?;
        let name = self.opt(3, 35)?;
        if !valid || (user.is_none() && name.is_none()) {
            return Err(Error::Invalid("HIBAZ signer"));
        }
        Ok(Signer {
            country,
            bank,
            user,
            name,
        })
    }
}

impl Body {
    /// Decodes the file and the two positionally distinct signature lists.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        if !LAYOUTS.contains(&(seg.seg_type(), seg.version())) {
            return Err(Error::Unsupported);
        }
        check_header("HIBAZ", seg.seg_num(), seg.reference())?;
        if seg.deg(8).is_some() {
            return Err(Error::Invalid("too many HIBAZ groups"));
        }
        let account = Account::decode_kti(seg, 0)?;
        if account.national.is_some() && seg.deg(0).is_none_or(|g| g.0.len() != 6) {
            return Err(Error::Invalid("truncated nested kik"));
        }
        let order_id = Group::read(seg, 1, 1)?.req(0, 99)?;
        let g = Group::read(seg, 2, 13)?;
        let format = Format::parse(&g.req(0, 1)?)?;
        if (format == Format::Dtazv && account.national.is_none())
            || (format == Format::Sepa && account.international.is_none())
        {
            return Err(Error::Invalid("account incompatible with file format"));
        }
        let currency = g.req(2, 3)?;
        if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(Error::Invalid("HIBAZ currency"));
        }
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
            Some(de)
                if seg.is_binary(2, 10)
                    && (1..=512).contains(&de.0.len())
                    && de
                        .0
                        .iter()
                        .all(|b| matches!(b,b'0'..=b'9'|b'A'..=b'F'|b' ')) =>
            {
                Some(de.0.clone())
            }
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

    /// Encodes the shortest outer groups, retaining full nested widths and
    /// both present-signature positions when a missing signature follows.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        check_header("HIBAZ", number, reference)?;
        let reference = reference.ok_or(Error::Invalid("HIBAZ reference"))?;
        let mut out = format!("HIBAZ:{number}:1:{reference}+").into_bytes();
        let mut account = self.account.encode_kti()?;
        if self.account.national.is_some() {
            account.0.resize_with(6, || RawDe(Vec::new()));
        }
        account.write(&mut out);
        out.push(b'+');
        text(&self.order_id, 99, false)?.write_de(&mut out);
        let f = &self.file;
        let date_string = |d: Date| d.strftime("%Y%m%d").to_string();
        let count = f.payment_count.map(|n| n.to_string());
        let creation = f.created.as_ref().map(|t| date_string(t.date));
        let time = f
            .created
            .as_ref()
            .and_then(|t| t.time)
            .map(|t| t.strftime("%H%M%S").to_string());
        let value = f.total.value.to_string();
        let execution = f.execution.map(date_string);
        let new_execution = f.new_execution.map(date_string);
        let fields = [
            Some(f.format.code()),
            Some(value.as_str()),
            Some(&f.total.currency),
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
        let width = fields
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1)
            .max(if f.hash.is_some() {
                11
            } else if f.created.is_some() {
                9
            } else {
                0
            });
        out.push(b'+');
        for (i, s) in fields[..width].iter().enumerate() {
            if i > 0 {
                out.push(b':');
            }
            if i == 10
                && let Some(h) = &f.hash
            {
                if h.len() > 512 {
                    return Err(Error::Invalid("HIBAZ hash size"));
                }
                RawDe(h.clone()).write_binary(&mut out);
            } else {
                text(s.unwrap_or_default(), 200, i == 9)?.write_de(&mut out);
            }
        }
        let mut last_occupied = out.len();
        for p in &self.present {
            let Some(p) = p else {
                out.push(b'+');
                continue;
            };
            let day = date_string(p.signed_at.date);
            let time = p.signed_at.time.map(|t| t.strftime("%H%M%S").to_string());
            write_signature(
                &mut out,
                &p.signer,
                &[Some(p.action.code()), Some(&day), time.as_deref()],
                7,
            )?;
            last_occupied = out.len();
        }
        for m in &self.missing {
            let Some(m) = m else {
                out.push(b'+');
                continue;
            };
            write_signature(&mut out, &m.signer, &[m.action.map(Outstanding::code)], 0)?;
            last_occupied = out.len();
        }
        out.truncate(last_occupied);
        out.push(b'\'');
        // Apply the same dictionary and cross-field checks to constructed
        // values, including lossy civil-time or empty-option encodings.
        let segments =
            crate::parse_message(&out).map_err(|_| Error::Invalid("invalid encoded HIBAZ"))?;
        if !matches!(segments.as_slice(), [seg] if Self::decode(seg)?.eq(self)) {
            return Err(Error::Invalid("unrepresentable HIBAZ body"));
        }
        Ok(out)
    }
}

/// Emits shared identity positions followed by role-specific fields.
fn write_signature(
    out: &mut Vec<u8>,
    s: &Signer,
    suffix: &[Option<&str>],
    min: usize,
) -> Result<(), Error> {
    let fields = [
        Some(s.country.as_str()),
        s.bank.as_deref(),
        s.user.as_deref(),
        s.name.as_deref(),
    ];
    let fields: Vec<_> = fields.iter().chain(suffix).copied().collect();
    let width = fields
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |i| i + 1)
        .max(min);
    out.push(b'+');
    for (i, s) in fields[..width].iter().enumerate() {
        if i > 0 {
            out.push(b':');
        }
        text(s.unwrap_or_default(), 35, false)?.write_de(out);
    }
    Ok(())
}
