//! Decodes FinTS base and derived data formats without lossy numeric conversion.

use jiff::civil::{Date, Time};

use super::{Error, VirtualDate, cursor::Cursor};
use crate::wire::writer::WireText;

/// Applies printed octet bounds before interpreting an unescaped value.
pub(super) fn field<'a>(
    c: &mut Cursor<'a>,
    binary: bool,
    min: usize,
    max: usize,
    allowed: &[&str],
) -> Result<&'a [u8], Error> {
    let v = c.bytes(binary)?;
    if !(min..=max).contains(&v.len()) {
        return Err(Error("element length"));
    }
    if !allowed.is_empty() && !allowed.iter().any(|a| a.as_bytes() == v) {
        return Err(Error("code outside allowed set"));
    }
    Ok(v)
}

/// Preserves external documents byte-for-byte, including empty binary data.
pub(super) fn bin(v: &[u8]) -> Result<Vec<u8>, Error> {
    Ok(v.to_owned())
}

/// Decodes text in the FinTS Latin-1 subset.
pub(super) fn an(v: &[u8]) -> Result<String, Error> {
    text(v, false)
}

/// Decodes multiline FinTS text.
pub(super) fn txt(v: &[u8]) -> Result<String, Error> {
    text(v, true)
}

/// Checks repertoire and significant boundary spaces.
fn text(v: &[u8], multiline: bool) -> Result<String, Error> {
    let s: String = v.iter().copied().map(char::from).collect();
    let result = if multiline {
        WireText::txt(&s)
    } else {
        WireText::an(&s)
    };
    if result.is_err() || s.trim_matches(' ') != s {
        return Err(Error("text repertoire or padding"));
    }
    Ok(s)
}

/// Checks a nonempty ASCII digit sequence.
fn digits(v: &[u8]) -> Result<&str, Error> {
    if v.is_empty() || !v.iter().all(u8::is_ascii_digit) {
        return Err(Error("expected digits"));
    }
    std::str::from_utf8(v).map_err(|_| Error("expected ASCII"))
}

/// Preserves significant leading zeros of a `dig` field.
pub(super) fn dig(v: &[u8]) -> Result<String, Error> {
    digits(v).map(str::to_owned)
}

/// Decodes an unsigned canonical decimal integer.
pub(super) fn num(v: &[u8]) -> Result<u64, Error> {
    if v.len() > 1 && v.first() == Some(&b'0') {
        return Err(Error("leading zero"));
    }
    digits(v)?.parse().map_err(|_| Error("integer overflow"))
}

/// Applies an explicit inclusive numeric value range from a table cell.
pub(super) fn bounded(v: &[u8], min: u64, max: u64) -> Result<u64, Error> {
    let n = num(v)?;
    if !(min..=max).contains(&n) {
        return Err(Error("integer outside allowed range"));
    }
    Ok(n)
}

/// Decodes the defined yes/no indicator bytes.
pub(super) fn jn(v: &[u8]) -> Result<bool, Error> {
    match v {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(Error("yes/no indicator")),
    }
}

/// Validates the alphabetic currency representation.
pub(super) fn cur(v: &[u8]) -> Result<String, Error> {
    if !v.iter().all(u8::is_ascii_uppercase) {
        return Err(Error("currency code"));
    }
    an(v)
}

/// Parses a real local calendar date.
pub(super) fn dat(v: &[u8]) -> Result<Date, Error> {
    Date::strptime("%Y%m%d", digits(v)?).map_err(|_| Error("calendar date"))
}

/// Parses a local time with second precision.
pub(super) fn tim(v: &[u8]) -> Result<Time, Error> {
    // Jiff maps a leap second to 59; do not silently change a wire value.
    if v.len() != 6 || &v[4..] > b"59" {
        return Err(Error("local time seconds"));
    }
    Time::strptime("%H%M%S", digits(v)?).map_err(|_| Error("local time"))
}

/// Parses a day number independently of the month's actual last day.
pub(super) fn vdat(v: &[u8]) -> Result<VirtualDate, Error> {
    let s = digits(v)?;
    let err = Error("virtual date");
    if s.len() != 8 {
        return Err(err);
    }
    let year = s[..4].parse().map_err(|_| err)?;
    let month = s[4..6].parse().map_err(|_| err)?;
    let day = s[6..].parse().map_err(|_| err)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(err);
    }
    Ok(VirtualDate { year, month, day })
}

/// Applies a strictly positive value restriction to a canonical amount.
pub(super) fn positive(v: &[u8]) -> Result<String, Error> {
    if v == b"0," {
        return Err(Error("amount must be positive"));
    }
    wrt(v)
}

/// Preserves the exact, comma-delimited canonical decimal representation.
pub(super) fn wrt(v: &[u8]) -> Result<String, Error> {
    let comma = v
        .iter()
        .position(|&b| b == b',')
        .ok_or(Error("missing decimal separator"))?;
    num(&v[..comma])?;
    if !v[comma + 1..].iter().all(u8::is_ascii_digit) || v.last() == Some(&b'0') {
        return Err(Error("decimal fraction"));
    }
    an(v)
}
