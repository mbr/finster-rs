//! Account turnover retrieval parameters (FinTS 3.0 Messages, C.2.1.1).

use crate::{
    business::{Error, check_header, reject_binary},
    wire::{ParsedSegment, RawDe, RawDeg, RawSegment},
};

/// Verified segment identifiers and versions.
pub const LAYOUTS: &[(&str, u16)] = &[("HIKAZS", 6), ("HIKAZS", 7), ("HIKANS", 6), ("HIKANS", 7)];

/// Describes the bank's limits and supported request options for account turnover.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TurnoverParameters {
    /// Maximum orders of this type per customer message.
    pub max_orders: u16,
    /// Minimum signatures on each order.
    pub min_signatures: u8,
    /// Required signature security class.
    pub security_class: u8,
    /// Number of days for which the bank retains turnover data.
    pub retention_days: u16,
    /// Whether a request may limit the number of entries returned.
    pub permits_entry_limit: bool,
    /// Whether a request may select all accounts.
    pub permits_all_accounts: bool,
}

impl TurnoverParameters {
    /// Enforces the ranges in C.2.1.1 and the parameter DEGs in section D.
    fn validate(&self) -> Result<(), Error> {
        if self.max_orders > 999 || self.min_signatures > 3 || self.security_class > 4 {
            return Err(Error::Invalid("turnover order limits"));
        }
        if !(1..=9999).contains(&self.retention_days) {
            return Err(Error::Invalid("turnover retention days"));
        }
        Ok(())
    }
}

/// Selects the turnover retrieval operation advertised by the bank.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Settings {
    /// Advertises date-range requests for domestic account identifiers.
    DateRange6(TurnoverParameters),
    /// Advertises date-range requests for SEPA account identifiers.
    DateRange7(TurnoverParameters),
    /// Advertises new-turnover requests for domestic account identifiers.
    NewEntries6(TurnoverParameters),
    /// Advertises new-turnover requests for SEPA account identifiers.
    NewEntries7(TurnoverParameters),
}

/// Reads an unsigned `num` without a sign or redundant leading zeroes.
fn num(bytes: &[u8], width: usize) -> Result<u16, Error> {
    if !(1..=width).contains(&bytes.len())
        || (bytes.len() > 1 && bytes[0] == b'0')
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(Error::Invalid("turnover numeric field"));
    }
    Ok(bytes
        .iter()
        .fold(0, |n, digit| n * 10 + u16::from(digit - b'0')))
}

/// Reads a scalar field without accepting a populated or omitted second DE.
fn scalar(seg: &ParsedSegment, index: usize) -> Result<&[u8], Error> {
    match seg.deg(index).map(|d| d.0.as_slice()) {
        Some([value]) => Ok(&value.0),
        _ => Err(Error::Invalid("turnover scalar group")),
    }
}

/// Reads a German yes/no field.
fn yes_no(bytes: &[u8]) -> Result<bool, Error> {
    match bytes {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(Error::Invalid("turnover yes/no field")),
    }
}

/// Builds a decimal data element.
fn decimal(n: u16) -> RawDe {
    RawDe(n.to_string().into_bytes())
}

impl Settings {
    /// Reads an exact versioned layout, rejecting binary framing in text fields.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        let constructor = match (seg.seg_type(), seg.version()) {
            ("HIKAZS", 6) => Self::DateRange6,
            ("HIKAZS", 7) => Self::DateRange7,
            ("HIKANS", 6) => Self::NewEntries6,
            ("HIKANS", 7) => Self::NewEntries7,
            _ => return Err(Error::Unsupported),
        };
        check_header(seg.seg_type(), seg.seg_num(), seg.reference())?;
        reject_binary(seg)?;
        let Some([days, limit, all]) = seg.deg(3).map(|deg| deg.0.as_slice()) else {
            return Err(Error::Invalid("turnover parameter group"));
        };
        if seg.deg(4).is_some() {
            return Err(Error::Invalid("unexpected turnover field"));
        }
        let params = TurnoverParameters {
            max_orders: num(scalar(seg, 0)?, 3)?,
            min_signatures: num(scalar(seg, 1)?, 1)? as u8,
            security_class: num(scalar(seg, 2)?, 1)? as u8,
            retention_days: num(&days.0, 4)?,
            permits_entry_limit: yes_no(&limit.0)?,
            permits_all_accounts: yes_no(&all.0)?,
        };
        params.validate()?;
        Ok(constructor(params))
    }

    /// Builds the advertised layout with a caller-provided number and reference.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<RawSegment, Error> {
        let (id, version, p) = match self {
            Self::DateRange6(p) => ("HIKAZS", 6, p),
            Self::DateRange7(p) => ("HIKAZS", 7, p),
            Self::NewEntries6(p) => ("HIKANS", 6, p),
            Self::NewEntries7(p) => ("HIKANS", 7, p),
        };
        check_header(id, number, reference)?;
        p.validate()?;
        let flag = |value| RawDe(vec![if value { b'J' } else { b'N' }]);
        let mut header = vec![
            RawDe(id.as_bytes().to_vec()),
            decimal(number),
            decimal(version),
        ];
        header.extend(reference.map(decimal));
        Ok(RawSegment(vec![
            RawDeg(header),
            RawDeg(vec![decimal(p.max_orders)]),
            RawDeg(vec![decimal(p.min_signatures.into())]),
            RawDeg(vec![decimal(p.security_class.into())]),
            RawDeg(vec![
                decimal(p.retention_days),
                flag(p.permits_entry_limit),
                flag(p.permits_all_accounts),
            ]),
        ]))
    }
}
