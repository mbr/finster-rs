//! Converts individual schema values to and from unescaped FinTS elements.

use std::ops::RangeInclusive;

use jiff::civil::{Date, Time};

use super::{Error, VirtualDate};
use crate::{field::Decimal, serde::value::Element, wire::writer::WireText};

/// Checks a binary field's octet length and permitted literals.
fn binary(v: &[u8], min: usize, max: usize, allowed: &[&str]) -> Result<(), Error> {
    if !(min..=max).contains(&v.len())
        || !(allowed.is_empty() || allowed.iter().any(|a| a.as_bytes() == v))
    {
        return Err(Error("binary length or code"));
    }
    Ok(())
}

/// Validates repertoire, wire octet count and allowed literals on normalized text.
fn text(v: &str, min: usize, max: usize, allowed: &[&str], multiline: bool) -> Result<(), Error> {
    if multiline {
        WireText::txt(v)
    } else {
        WireText::an(v)
    }
    .map_err(|_| Error("text repertoire"))?;
    if v.trim_matches(' ') != v
        || !(min..=max).contains(&v.chars().count())
        || !(allowed.is_empty() || allowed.contains(&v))
    {
        return Err(Error("text padding, length or code"));
    }
    Ok(())
}

/// Rejects empty and non-ASCII digit strings before parsing or slicing.
fn digits(v: &str) -> Result<(), Error> {
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error("expected digits"));
    }
    Ok(())
}

/// Checks the component ranges without resolving to a calendar day.
fn virtual_date(v: &VirtualDate) -> Result<(), Error> {
    if v.year > 9999 || !(1..=12).contains(&v.month) || !(1..=31).contains(&v.day) {
        return Err(Error("virtual date"));
    }
    Ok(())
}

/// Interprets one present element according to its schema row.
pub(super) mod decode {
    use std::str::FromStr;

    use super::{
        Date, Decimal, Element, Error, RangeInclusive, Time, VirtualDate, binary, digits, text,
        virtual_date,
    };

    /// Borrows a validated text element without converting its encoding.
    fn string<'a>(
        e: &'a Element,
        min: usize,
        max: usize,
        allowed: &[&str],
        multiline: bool,
    ) -> Result<&'a str, Error> {
        let Element::Text(s) = e else {
            return Err(Error("expected text"));
        };
        text(s, min, max, allowed, multiline)?;
        Ok(s)
    }

    /// Copies opaque binary content, including an empty frame.
    pub(crate) fn bin(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Vec<u8>, Error> {
        let Element::Binary(v) = e else {
            return Err(Error("expected binary"));
        };
        binary(v, min, max, allowed)?;
        Ok(v.clone())
    }

    /// Reads single-line text.
    pub(crate) fn an(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<String, Error> {
        string(e, min, max, allowed, false).map(str::to_owned)
    }

    /// Reads multiline text.
    pub(crate) fn txt(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<String, Error> {
        string(e, min, max, allowed, true).map(str::to_owned)
    }

    /// Parses a validated identifier from its text representation.
    pub(crate) fn parsed_an<T: FromStr>(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<T, Error> {
        string(e, min, max, allowed, false)?
            .parse()
            .map_err(|_| Error("invalid identifier"))
    }

    /// Parses an ASCII code or amount.
    pub(crate) fn parsed<T: FromStr>(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<T, Error> {
        let s = string(e, min, max, allowed, false)?;
        if !s.is_ascii() {
            return Err(Error("expected ASCII"));
        }
        s.parse().map_err(|_| Error("invalid scalar"))
    }

    /// Reads a canonical nonzero amount.
    pub(crate) fn positive(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Decimal, Error> {
        let v: Decimal = parsed(e, min, max, allowed)?;
        if v.coefficient() == 0 {
            return Err(Error("amount must be positive"));
        }
        Ok(v)
    }

    /// Reads digits without removing leading zeros.
    pub(crate) fn dig(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<String, Error> {
        let s = string(e, min, max, allowed, false)?;
        digits(s)?;
        Ok(s.to_owned())
    }

    /// Reads an integer without insignificant leading zeros.
    pub(crate) fn num(e: &Element, min: usize, max: usize, allowed: &[&str]) -> Result<u64, Error> {
        let s = string(e, min, max, allowed, false)?;
        digits(s)?;
        if s.len() > 1 && s.starts_with('0') {
            return Err(Error("leading zero"));
        }
        s.parse().map_err(|_| Error("integer overflow"))
    }

    /// Applies numeric range constraints in addition to lexical constraints.
    pub(crate) fn bounded(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
        domain: RangeInclusive<u64>,
    ) -> Result<u64, Error> {
        let n = num(e, min, max, allowed)?;
        if !domain.contains(&n) {
            return Err(Error("numeric range"));
        }
        Ok(n)
    }

    /// Reads a FinTS yes/no indicator.
    pub(crate) fn jn(e: &Element, min: usize, max: usize, allowed: &[&str]) -> Result<bool, Error> {
        match string(e, min, max, allowed, false)? {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(Error("yes/no indicator")),
        }
    }

    /// Reads the three components of a virtual date.
    pub(crate) fn vdat(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<VirtualDate, Error> {
        let s = string(e, min, max, allowed, false)?;
        digits(s)?;
        let err = Error("virtual date");
        if s.len() != 8 {
            return Err(err);
        }
        let v = VirtualDate {
            year: s[..4].parse().map_err(|_| err)?,
            month: s[4..6].parse().map_err(|_| err)?,
            day: s[6..].parse().map_err(|_| err)?,
        };
        virtual_date(&v)?;
        Ok(v)
    }

    /// Reads a real Gregorian date.
    pub(crate) fn dat(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Date, Error> {
        let s = string(e, min, max, allowed, false)?;
        digits(s)?;
        Date::strptime("%Y%m%d", s).map_err(|_| Error("calendar date"))
    }

    /// Reads a whole-second time without normalizing leap seconds.
    pub(crate) fn tim(
        e: &Element,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Time, Error> {
        let s = string(e, min, max, allowed, false)?;
        digits(s)?;
        if s.len() != 6 || &s[4..] > "59" {
            return Err(Error("local time seconds"));
        }
        Time::strptime("%H%M%S", s).map_err(|_| Error("local time"))
    }
}

/// Builds a present element from a typed field and its schema constraints.
pub(super) mod encode {
    use super::{
        Date, Decimal, Element, Error, RangeInclusive, Time, VirtualDate, binary, digits, text,
        virtual_date,
    };

    /// Checks canonical formatted text before transferring ownership to the element.
    fn formatted(v: String, min: usize, max: usize, allowed: &[&str]) -> Result<Element, Error> {
        text(&v, min, max, allowed, false)?;
        Ok(Element::Text(v))
    }

    /// Preserves the binary kind regardless of length.
    pub(crate) fn bin(
        v: &[u8],
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Element, Error> {
        binary(v, min, max, allowed)?;
        Ok(Element::Binary(v.to_vec()))
    }

    /// Trims and validates single-line text.
    pub(crate) fn an(v: &str, min: usize, max: usize, allowed: &[&str]) -> Result<Element, Error> {
        let s = v.trim_matches(' ');
        text(s, min, max, allowed, false)?;
        Ok(Element::Text(s.to_owned()))
    }

    /// Trims multiline text without stripping line breaks.
    pub(crate) fn txt(v: &str, min: usize, max: usize, allowed: &[&str]) -> Result<Element, Error> {
        let s = v.trim_matches(' ');
        text(s, min, max, allowed, true)?;
        Ok(Element::Text(s.to_owned()))
    }

    /// Preserves significant leading zeros of a digit sequence.
    pub(crate) fn dig(v: &str, min: usize, max: usize, allowed: &[&str]) -> Result<Element, Error> {
        digits(v)?;
        an(v, min, max, allowed)
    }

    /// Formats an unsigned canonical integer.
    pub(crate) fn num(v: &u64, min: usize, max: usize, allowed: &[&str]) -> Result<Element, Error> {
        formatted(v.to_string(), min, max, allowed)
    }

    /// Formats an integer after checking the row's numeric domain.
    pub(crate) fn bounded(
        v: &u64,
        min: usize,
        max: usize,
        allowed: &[&str],
        domain: RangeInclusive<u64>,
    ) -> Result<Element, Error> {
        if !domain.contains(v) {
            return Err(Error("numeric range"));
        }
        num(v, min, max, allowed)
    }

    /// Emits the FinTS yes/no spelling.
    pub(crate) fn jn(v: &bool, min: usize, max: usize, allowed: &[&str]) -> Result<Element, Error> {
        an(if *v { "J" } else { "N" }, min, max, allowed)
    }

    /// Formats a canonical decimal amount.
    pub(crate) fn wrt(
        v: &Decimal,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Element, Error> {
        formatted(v.to_string(), min, max, allowed)
    }

    /// Formats a strictly positive amount.
    pub(crate) fn positive(
        v: &Decimal,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Element, Error> {
        if v.coefficient() == 0 {
            return Err(Error("amount must be positive"));
        }
        wrt(v, min, max, allowed)
    }

    /// Emits zero-padded virtual date components.
    pub(crate) fn vdat(
        v: &VirtualDate,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Element, Error> {
        virtual_date(v)?;
        formatted(
            format!("{:04}{:02}{:02}", v.year, v.month, v.day),
            min,
            max,
            allowed,
        )
    }

    /// Emits a four-digit Gregorian year and calendar day.
    pub(crate) fn dat(
        v: &Date,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Element, Error> {
        vdat(
            &VirtualDate {
                year: v.year().try_into().map_err(|_| Error("year"))?,
                month: v.month() as u8,
                day: v.day() as u8,
            },
            min,
            max,
            allowed,
        )
    }

    /// Formats a local time with no loss of precision.
    pub(crate) fn tim(
        v: &Time,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Result<Element, Error> {
        if v.subsec_nanosecond() != 0 {
            return Err(Error("subsecond time"));
        }
        formatted(
            format!("{:02}{:02}{:02}", v.hour(), v.minute(), v.second()),
            min,
            max,
            allowed,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Element, decode, encode};

    #[test]
    fn text_width_counts_latin1_octets_after_trimming() {
        let element = encode::an(" \u{fc} ", 1, 1, &[]).expect("one Latin-1 character");
        assert_eq!(
            decode::an(&element, 1, 1, &[]).expect("one octet"),
            "\u{fc}"
        );
        assert!(encode::an("\u{20ac}", 1, 1, &[]).is_err());
        assert!(decode::an(&Element::Text(" x".into()), 1, 2, &[]).is_err());
    }

    #[test]
    fn empty_frame_is_not_an_omission() {
        let empty = encode::bin(&[], 0, 3, &[]).expect("empty frame");
        assert!(
            decode::bin(&empty, 0, 3, &[])
                .expect("binary content")
                .is_empty()
        );
        assert!(decode::bin(&Element::Omitted, 0, 3, &[]).is_err());
        assert!(decode::an(&empty, 0, 3, &[]).is_err());
    }

    #[test]
    fn virtual_day_need_not_exist_in_the_calendar() {
        let element = Element::Text("20240231".into());
        let day = decode::vdat(&element, 8, 8, &[]).expect("virtual day");
        assert_eq!(encode::vdat(&day, 8, 8, &[]), Ok(element.clone()));
        assert!(decode::dat(&element, 8, 8, &[]).is_err());
    }
}
