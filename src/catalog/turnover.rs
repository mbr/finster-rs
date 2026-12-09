//! CAMT turnover layouts from FinTS 3.0 Messages, B.3.2 and C.2.3.1.1.
//! Statement documents are transparent binary fields; XML is not interpreted.

use super::CatalogError;
use crate::{
    business::sal::{Account, International},
    field::job::JobParameters,
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment, RawDe,
        writer::{MessageWriter, SegmentWriter, WireText},
    },
};

/// Describes a bank's CAMT turnover capabilities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CamtParameters {
    /// Order and security limits for this operation.
    pub common: JobParameters,
    /// Number of days of available history.
    pub retention_days: u16,
    /// Whether a request may limit the number of entries.
    pub permits_entry_limit: bool,
    /// Whether a request may select all accounts.
    pub permits_all_accounts: bool,
    /// Supported document descriptors in advertised order.
    pub formats: Vec<String>,
}

/// Identifies the reported account using the international account DEG.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReportAccount {
    /// Account following the B.3.2 international or domestic layout.
    Standard(Account),
    /// E.7 reports populate country `280` without a domestic account number
    /// or bank code. Preserve that specific spelling for incoming statements.
    InternationalWithGermanCountry(International),
}

/// Groups booked statements and an optional pending statement for one account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CamtReport {
    /// Account to which these statements belong.
    pub account: ReportAccount,
    /// Document format descriptor.
    pub descriptor: String,
    /// Booked statement documents in wire order.
    pub booked: Vec<Vec<u8>>,
    /// Pending statement document, if supplied.
    pub pending: Option<Vec<u8>>,
}

/// Represents a CAMT turnover report or a bank's advertised capabilities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Turnover {
    /// Parameters for retrieving a date range.
    Hicazs1(CamtParameters),
    /// Statements for a date range.
    Hicaz1(CamtReport),
    /// Statements added since the previous retrieval.
    Hican1(CamtReport),
}

/// Reads the fields of a mandatory group.
fn group(s: &ParsedSegment, i: usize) -> Result<&[RawDe], CatalogError> {
    s.deg(i).map(|d| d.0.as_slice()).ok_or(CatalogError)
}

/// Requires a group of text-framed elements.
fn text_group(s: &ParsedSegment, i: usize) -> Result<&[RawDe], CatalogError> {
    let fields = group(s, i)?;
    if (0..fields.len()).any(|j| s.is_binary(i, j)) {
        return Err(CatalogError);
    }
    Ok(fields)
}

/// Reads one standalone nonbinary element.
fn scalar(s: &ParsedSegment, i: usize) -> Result<&[u8], CatalogError> {
    let [v] = text_group(s, i)? else {
        return Err(CatalogError);
    };
    Ok(&v.0)
}

/// Parses an unsigned canonical decimal of bounded width.
fn number(v: &[u8], width: usize) -> Result<u16, CatalogError> {
    if v.is_empty()
        || v.len() > width
        || (v.len() > 1 && v[0] == b'0')
        || !v.iter().all(u8::is_ascii_digit)
    {
        return Err(CatalogError);
    }
    Ok(v.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')))
}

/// Reads a FinTS yes/no flag.
fn flag(v: &RawDe) -> Result<bool, CatalogError> {
    match v.0.as_slice() {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(CatalogError),
    }
}

/// Validates a required alphanumeric field without silently trimming it.
fn an(value: &str, width: usize) -> Result<WireText<'_>, CatalogError> {
    if value.trim_matches(' ') != value {
        return Err(CatalogError);
    }
    WireText::an_required(value, width, "CAMT field").map_err(|_| CatalogError)
}

/// Decodes a bounded Latin-1 text element.
fn text(bytes: &[u8], width: usize) -> Result<String, CatalogError> {
    if bytes.len() > width {
        return Err(CatalogError);
    }
    let value = bytes.iter().copied().map(char::from).collect::<String>();
    an(&value, width)?;
    Ok(value)
}

impl CamtParameters {
    /// Checks the numeric domains and format repetition count.
    fn validate(&self) -> Result<(), CatalogError> {
        if !(1..=9999).contains(&self.retention_days) || !(1..=99).contains(&self.formats.len()) {
            return Err(CatalogError);
        }
        Ok(())
    }

    /// Reads the three scalar limits and the grouped date-range parameters.
    fn read(s: &ParsedSegment) -> Result<Self, CatalogError> {
        super::required_reference(s.reference())?;
        let [days, limit, all, formats @ ..] = text_group(s, 3)? else {
            return Err(CatalogError);
        };
        if s.deg(4).is_some() || !(1..=99).contains(&formats.len()) {
            return Err(CatalogError);
        }
        let result = Self {
            common: JobParameters::read(s).map_err(|_| CatalogError)?,
            retention_days: number(&days.0, 4)?,
            permits_entry_limit: flag(limit)?,
            permits_all_accounts: flag(all)?,
            formats: formats
                .iter()
                .map(|f| text(&f.0, 256))
                .collect::<Result<_, _>>()?,
        };
        result.validate()?;
        Ok(result)
    }

    /// Emits all format descriptors within the parameter group.
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), CatalogError> {
        self.validate()?;
        self.common.write(s);
        let yn = |b| if b { b"J".as_slice() } else { b"N".as_slice() };
        let mut group = s.deg();
        group
            .de(self.retention_days)
            .de(yn(self.permits_entry_limit))
            .de(yn(self.permits_all_accounts));
        for f in &self.formats {
            group.de(an(f, 256)?);
        }
        Ok(())
    }
}

impl ReportAccount {
    /// Reads a KTI, including the country-only suffix in the E.7 examples.
    fn read(s: &ParsedSegment) -> Result<Self, CatalogError> {
        if let [iban, bic, number, sub, country, bank] = text_group(s, 0)?
            && number.0.is_empty()
            && sub.0.is_empty()
            && country.0 == b"280"
            && bank.0.is_empty()
        {
            return Ok(Self::InternationalWithGermanCountry(International {
                iban: text(&iban.0, 34)?.parse().map_err(|_| CatalogError)?,
                bic: text(&bic.0, 11)?.parse().map_err(|_| CatalogError)?,
            }));
        }
        Ok(Self::Standard(
            Account::decode_kti(s, 0).map_err(|_| CatalogError)?,
        ))
    }

    /// Emits the account components as one group.
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), CatalogError> {
        let mut g = s.deg();
        match self {
            Self::Standard(a) => {
                for v in a.encode_kti().map_err(|_| CatalogError)?.0 {
                    g.de(v.0.as_slice());
                }
            }
            Self::InternationalWithGermanCountry(a) => {
                g.de(an(a.iban.as_str(), 34)?)
                    .de(an(a.bic.as_str(), 11)?)
                    .de(b"".as_slice())
                    .de(b"".as_slice())
                    .de(b"280".as_slice())
                    .de(b"".as_slice());
            }
        }
        Ok(())
    }
}

impl CamtReport {
    /// Reads framed binary documents without interpreting their payloads.
    fn read(s: &ParsedSegment) -> Result<Self, CatalogError> {
        super::required_reference(s.reference())?;
        let account = ReportAccount::read(s)?;
        let descriptor = text(scalar(s, 1)?, 256)?;
        let g = group(s, 2)?;
        if g.is_empty()
            || g.iter()
                .enumerate()
                .any(|(j, v)| !s.is_binary(2, j) || v.0.is_empty())
            || s.deg(4).is_some()
        {
            return Err(CatalogError);
        }
        let pending = match s.deg(3).map(|g| g.0.as_slice()) {
            None | Some([]) => None,
            Some([v]) if s.is_binary(3, 0) && !v.0.is_empty() => Some(v.0.clone()),
            _ => return Err(CatalogError),
        };
        Ok(Self {
            account,
            descriptor,
            booked: g.iter().map(|v| v.0.clone()).collect(),
            pending,
        })
    }

    /// Writes the booked group followed by the optional pending document.
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), CatalogError> {
        if self.booked.is_empty()
            || self
                .booked
                .iter()
                .chain(&self.pending)
                .any(|doc| !(1..=MAX_BINARY_LENGTH).contains(&doc.len()))
        {
            return Err(CatalogError);
        }
        self.account.write(s)?;
        s.deg().de(an(&self.descriptor, 256)?);
        let mut g = s.deg();
        for doc in &self.booked {
            g.de_binary(doc);
        }
        if let Some(doc) = &self.pending {
            s.deg().de_binary(doc);
        }
        Ok(())
    }
}

impl Turnover {
    /// Decodes a verified layout; unknown identifiers and versions return `None`.
    pub fn decode(s: &ParsedSegment) -> Result<Option<Self>, CatalogError> {
        Ok(Some(match (s.seg_type(), s.version()) {
            ("HICAZS", 1) => Self::Hicazs1(CamtParameters::read(s)?),
            ("HICAZ", 1) => Self::Hicaz1(CamtReport::read(s)?),
            ("HICAN", 1) => Self::Hican1(CamtReport::read(s)?),
            _ => return Ok(None),
        }))
    }

    /// Serializes one complete segment using the supplied number and reference.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, CatalogError> {
        let reference = super::required_reference(reference)?;
        let id = match self {
            Self::Hicazs1(_) => "HICAZS",
            Self::Hicaz1(_) => "HICAZ",
            Self::Hican1(_) => "HICAN",
        };
        let mut out = Vec::new();
        let mut w = MessageWriter::new(&mut out);
        let mut s = w
            .segment_with_reference(id, number, 1, reference)
            .map_err(|_| CatalogError)?;
        match self {
            Self::Hicazs1(p) => p.write(&mut s)?,
            Self::Hicaz1(r) | Self::Hican1(r) => r.write(&mut s)?,
        };
        drop(s);
        Ok(out)
    }
}
