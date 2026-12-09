//! Shared field interpretations for the two SRG 1998 securities profiles.

use super::{Date, Decimal, Instrument, ParseError, Sequence, SignedMoney, StatementTime, Time};

/// Parses a SWIFT decimal without FinTS `wrt` canonicalization restrictions.
pub(super) fn decimal(s: &str) -> Result<Decimal, ParseError> {
    let err = ParseError::Invalid("SWIFT decimal");
    let (whole, frac) = s.split_once(',').ok_or(err)?;
    if s.len() > 15
        || whole.is_empty()
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(err);
    }
    let coefficient = whole
        .bytes()
        .chain(frac.bytes())
        .fold(0u64, |acc, b| acc * 10 + u64::from(b - b'0'));
    Decimal::from_parts(coefficient, frac.len() as u8).map_err(|_| err)
}

/// Separates the optional negative sign from a three-letter currency.
pub(super) fn money(s: &str) -> Result<SignedMoney, ParseError> {
    let err = ParseError::Invalid("signed currency amount");
    let letters = s.bytes().take_while(u8::is_ascii_uppercase).count();
    let (prefix, amount) = s.split_at(letters);
    let (negative, currency) = match prefix.len() {
        3 => (false, prefix),
        4 if prefix.starts_with('N') => (true, &prefix[1..]),
        _ => return Err(err),
    };
    Ok(SignedMoney {
        negative,
        currency: currency.parse().map_err(|_| err)?,
        value: decimal(amount)?,
    })
}

/// Checks civil calendar/time ranges and preserves date-only precision.
pub(super) fn timestamp(value: &str, with_time: bool) -> Result<StatementTime, ParseError> {
    let err = ParseError::Invalid("SWIFT date or time");
    if value.len() != if with_time { 14 } else { 8 } || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(err);
    }
    let date = Date::strptime("%Y%m%d", &value[..8]).map_err(|_| err)?;
    let time = if with_time {
        Some(Time::strptime("%H%M%S", &value[8..]).map_err(|_| err)?)
    } else {
        None
    };
    Ok(StatementTime { date, time })
}

/// Reads the structured opening lines and leaves the designation unmodified.
pub(super) fn instrument(fin: &Sequence) -> Result<Instrument, ParseError> {
    let mut lines = fin.one("35B")?.split('\n').peekable();
    let mut read_id = |prefix: &str, max: usize| -> Result<Option<String>, ParseError> {
        let Some(id) = lines.peek().and_then(|line| line.strip_prefix(prefix)) else {
            return Ok(None);
        };
        if id.is_empty() || id.len() > max || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(ParseError::Invalid("security identifier"));
        }
        let id = id.to_owned();
        lines.next();
        Ok(Some(id))
    };
    let isin = read_id("ISIN ", 12)?;
    let wkn = read_id("/DE/", 6)?;
    if isin.is_none() && wkn.is_none() {
        return Err(ParseError::Invalid("missing security identifier"));
    }
    let description = lines.collect::<Vec<_>>().join("\n");
    Ok(Instrument {
        isin,
        wkn,
        description,
    })
}
