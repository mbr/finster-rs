//! Tax-exemption inquiries (Messages C.9.1.1.3, D and Formals B.4, H.1).
//! Bank permission flags, institution membership and continuation state are
//! dialog constraints, not properties of an isolated request.

use crate::{
    business::{Error, check_header, reject_binary},
    wire::{ParsedSegment, RawDe, RawDeg, RawSegment, writer::WireText},
};

/// Verified tax-exemption inquiry layouts.
pub const LAYOUTS: &[(&str, u16)] = &[("HKFRD", 4)];

/// Identifies a bank by the country and national code of its `kik` group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BankId {
    /// Three-digit FinTS country code, retaining leading zeros.
    pub country: String,
    /// National bank identifier where the country uses one.
    pub code: Option<String>,
}

/// Names the institution, account and years whose exemption data are sought.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Body {
    /// Bank selected by national identifier.
    pub bank: Option<BankId>,
    /// Institution selector from the bank parameters.
    pub institution: Option<u8>,
    /// Whether to query all institutions in the bank's list.
    pub all_institutions: Option<bool>,
    /// Account or custody-account identifier (leading zeros are significant).
    pub account: Option<String>,
    /// Maximum number of entries to return.
    pub max_entries: Option<u16>,
    /// Positional validity-year slots; omitting every year requests all years.
    pub years: [Option<u16>; 9],
    /// Opaque continuation supplied by the bank.
    pub continuation: Option<String>,
}

/// Reads one optional DE, distinguishing an omitted group from a compound DEG.
fn scalar(seg: &ParsedSegment, i: usize) -> Result<Option<&[u8]>, Error> {
    match seg.deg(i).map(|g| g.0.as_slice()) {
        None | Some([]) => Ok(None),
        Some([de]) => Ok((!de.0.is_empty()).then_some(&de.0)),
        _ => Err(Error::Invalid("expected HKFRD scalar")),
    }
}

/// Checks the unescaped `an` repertoire and byte width.
fn check_text(s: &str, max: usize) -> Result<(), Error> {
    if !(1..=max).contains(&s.chars().count()) || s.trim_matches(' ') != s {
        return Err(Error::Invalid("invalid HKFRD text width or padding"));
    }
    WireText::an(s)
        .map(|_| ())
        .map_err(|_| Error::Invalid("invalid HKFRD text"))
}

/// Converts a bounded Latin-1 DE to text.
fn text(bytes: &[u8], max: usize) -> Result<String, Error> {
    if bytes.len() > max {
        return Err(Error::Invalid("oversized HKFRD text"));
    }
    let s = bytes.iter().copied().map(char::from).collect::<String>();
    check_text(&s, max)?;
    Ok(s)
}

/// Applies Messages B.2 and the listed national profiles in E.5.
fn check_bank(bank: &BankId) -> Result<(), Error> {
    if let Some(s) = &bank.code {
        check_text(s, 30)?;
    }
    super::institution::valid(&bank.country, bank.code.as_deref().unwrap_or_default())
        .then_some(())
        .ok_or(Error::Invalid("invalid HKFRD national bank code"))
}

/// Reads a canonical `num` in the field's inclusive range.
fn number(bytes: &[u8], min: u16, max: u16) -> Result<u16, Error> {
    std::str::from_utf8(bytes)
        .ok()
        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()) && !(s.len() > 1 && s.starts_with('0')))
        .and_then(|s| s.parse().ok())
        .filter(|n| (min..=max).contains(n))
        .ok_or(Error::Invalid("invalid HKFRD number"))
}

/// Makes one group of unescaped, previously validated Latin-1 DEs.
fn group(fields: &[&str]) -> RawDeg {
    RawDeg(
        fields
            .iter()
            .map(|s| RawDe(s.chars().map(|c| c as u8).collect()))
            .collect(),
    )
}

impl Body {
    /// Decodes exactly version four, never guessing a continuation from its value.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        if !LAYOUTS.contains(&(seg.seg_type(), seg.version())) {
            return Err(Error::Unsupported);
        }
        check_header(seg.seg_type(), seg.seg_num(), seg.reference())?;
        reject_binary(seg)?;
        if seg.deg(15).is_some() {
            return Err(Error::Invalid("excess HKFRD fields"));
        }
        let bank = match seg.deg(0).map(|g| g.0.as_slice()) {
            None | Some([]) => None,
            Some([country, rest @ ..]) if rest.len() <= 1 => {
                let bank = BankId {
                    country: text(&country.0, 3)?,
                    code: rest
                        .first()
                        .filter(|d| !d.0.is_empty())
                        .map(|d| text(&d.0, 30))
                        .transpose()?,
                };
                check_bank(&bank)?;
                Some(bank)
            }
            _ => return Err(Error::Invalid("invalid HKFRD bank group")),
        };
        let mut years = [None; 9];
        for (i, slot) in years.iter_mut().enumerate() {
            *slot = scalar(seg, 5 + i)?
                .map(|b| number(b, 1000, 9999))
                .transpose()?;
        }
        Ok(Self {
            bank,
            institution: scalar(seg, 1)?
                .map(|b| number(b, 0, 99).map(|v| v as u8))
                .transpose()?,
            all_institutions: scalar(seg, 2)?
                .map(|b| match b {
                    b"J" => Ok(true),
                    b"N" => Ok(false),
                    _ => Err(Error::Invalid("invalid HKFRD flag")),
                })
                .transpose()?,
            account: scalar(seg, 3)?.map(|b| text(b, 30)).transpose()?,
            max_entries: scalar(seg, 4)?.map(|b| number(b, 1, 9999)).transpose()?,
            years,
            continuation: scalar(seg, 14)?.map(|b| text(b, 35)).transpose()?,
        })
    }

    /// Encodes the shortest positional form, padding all nine year slots before
    /// a continuation as required by Formals H.1.2.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        check_header("HKFRD", number, reference)?;
        if self.institution.is_some_and(|n| n > 99)
            || self.max_entries.is_some_and(|n| !(1..=9999).contains(&n))
            || self
                .years
                .iter()
                .flatten()
                .any(|n| !(1000..=9999).contains(n))
        {
            return Err(Error::Invalid("invalid HKFRD numeric selection"));
        }
        let mut groups = vec![group(&["HKFRD", &number.to_string(), "4"])];
        let mut put = |index: usize, g| {
            groups.resize_with(index + 1, RawDeg::default);
            groups.push(g);
        };
        if let Some(bank) = &self.bank {
            check_bank(bank)?;
            put(
                0,
                if let Some(code) = &bank.code {
                    group(&[&bank.country, code])
                } else {
                    group(&[&bank.country])
                },
            );
        }
        if let Some(n) = self.institution {
            put(1, group(&[&n.to_string()]));
        }
        if let Some(all) = self.all_institutions {
            put(2, group(&[if all { "J" } else { "N" }]));
        }
        if let Some(s) = &self.account {
            check_text(s, 30)?;
            put(3, group(&[s]));
        }
        if let Some(n) = self.max_entries {
            put(4, group(&[&n.to_string()]));
        }
        for (i, y) in self.years.iter().enumerate() {
            if let Some(year) = y {
                put(5 + i, group(&[&year.to_string()]));
            }
        }
        if let Some(s) = &self.continuation {
            check_text(s, 35)?;
            put(14, group(&[s]));
        }
        let mut bytes = Vec::new();
        RawSegment(groups).write(&mut bytes);
        Ok(bytes)
    }
}
