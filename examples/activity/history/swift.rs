//! Reads booked postings from FinTS MT940 statements.

use finster::client::Error;
use jiff::civil::Date;

use super::Entry;

/// Extracts postings in statement order, using the account balance currency.
pub(super) fn parse(bytes: &[u8]) -> Result<Vec<Entry>, Error> {
    // FinTS text is Latin-1, including the narrative inside binary reports.
    let text: String = bytes.iter().copied().map(char::from).collect();
    let mut lines = text
        .split(['\r', '\n'])
        .filter(|s| !s.is_empty())
        .peekable();
    let mut entries: Vec<Entry> = Vec::new();
    let mut currency = None;
    let mut saw_balance = false;
    while let Some(line) = lines.next() {
        let line = if line.starts_with("-:") {
            &line[1..]
        } else {
            line
        };
        if line == "-" || line.starts_with(":20:") {
            if currency.is_some() {
                return Err(Error::Protocol("missing MT940 closing balance"));
            }
        } else if line.starts_with(":62F:") || line.starts_with(":62M:") {
            if currency.take().is_none() {
                return Err(Error::Protocol("missing MT940 opening balance"));
            }
        } else if let Some(balance) = line
            .strip_prefix(":60F:")
            .or_else(|| line.strip_prefix(":60M:"))
        {
            if currency.is_some() {
                return Err(Error::Protocol("missing MT940 closing balance"));
            }
            currency = Some(
                balance
                    .get(7..10)
                    .filter(|c| c.bytes().all(|b| b.is_ascii_uppercase()))
                    .ok_or(Error::Protocol("invalid MT940 balance currency"))?,
            );
            saw_balance = true;
        } else if let Some(field) = line.strip_prefix(":61:") {
            let mut entry = posting(
                field,
                currency.ok_or(Error::Protocol("MT940 posting without opening balance"))?,
            )?;
            // Supplementary details of :61: may precede the narrative.
            while lines.next_if(|l| !l.starts_with([':', '-'])).is_some() {}
            if let Some(field) = lines.peek().and_then(|l| l.strip_prefix(":86:")) {
                let mut narrative = field.to_owned();
                lines.next();
                let structured = field
                    .get(..3)
                    .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit()))
                    && field.as_bytes().get(3) == Some(&b'?');
                while let Some(more) =
                    lines.next_if(|l| !l.starts_with(':') && *l != "-" && !l.starts_with("-:"))
                {
                    if !structured {
                        narrative.push(' ');
                    }
                    narrative.push_str(more);
                }
                entry.description = if structured {
                    structured_description(&narrative[4..])
                } else {
                    narrative
                };
            }
            entries.push(entry);
        }
    }
    if currency.is_some() {
        return Err(Error::Protocol("missing MT940 closing balance"));
    }
    if !saw_balance && !text.trim().is_empty() {
        return Err(Error::Protocol("missing MT940 opening balance"));
    }
    Ok(entries)
}

/// Joins the labelled narrative fields without changing wrapped words.
fn structured_description(fields: &str) -> String {
    fields
        .split('?')
        .map(|s| {
            if s.get(..2)
                .is_some_and(|tag| tag.bytes().all(|b| b.is_ascii_digit()))
            {
                &s[2..]
            } else {
                s
            }
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Reads two decimal digits and advances the field cursor.
fn pair(input: &mut &str) -> Result<i8, Error> {
    let (a, b) = input
        .split_at_checked(2)
        .filter(|(s, _)| s.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(Error::Protocol("invalid MT940 date"))?;
    *input = b;
    a.parse().map_err(|_| Error::Protocol("invalid MT940 date"))
}

/// Decodes the value date and optional month/day booking date.
fn booking_date(input: &mut &str) -> Result<Date, Error> {
    let short = i16::from(pair(input)?);
    let year = if short >= 70 { 1900 } else { 2000 } + short;
    let month = pair(input)?;
    let day = pair(input)?;
    let err = |_| Error::Protocol("invalid MT940 calendar date");
    let value = Date::new(year, month, day).map_err(err)?;
    if !input.starts_with(|c: char| c.is_ascii_digit()) {
        return Ok(value);
    }
    let booked = pair(input)?;
    let day = pair(input)?;
    // The booking date omits its year, even across a year boundary.
    let year = match booked - month {
        7.. => year - 1,
        ..=-7 => year + 1,
        _ => year,
    };
    Date::new(year, booked, day).map_err(err)
}

/// Decodes one statement line without rounding the bank's decimal amount.
fn posting(mut field: &str, currency: &str) -> Result<Entry, Error> {
    let date = booking_date(&mut field)?;
    let (sign, rest) = [("RC", "-"), ("RD", "+"), ("D", "-"), ("C", "+")]
        .into_iter()
        .find_map(|(mark, sign)| field.strip_prefix(mark).map(|rest| (sign, rest)))
        .ok_or(Error::Protocol("invalid MT940 debit/credit mark"))?;
    let rest = rest
        .strip_prefix(|c: char| c.is_ascii_uppercase())
        .unwrap_or(rest);
    let (number, reference) = rest
        .split_once('N')
        .ok_or(Error::Protocol("missing MT940 transaction code"))?;
    if !reference
        .get(..3)
        .is_some_and(|code| code.bytes().all(|b| b.is_ascii_alphanumeric()))
    {
        return Err(Error::Protocol("invalid MT940 transaction code"));
    }
    let (whole, fraction) = number
        .split_once(',')
        .filter(|(w, f)| !w.is_empty() && w.bytes().chain(f.bytes()).all(|b| b.is_ascii_digit()))
        .ok_or(Error::Protocol("invalid MT940 amount"))?;
    let dot = if fraction.is_empty() { "" } else { "." };
    Ok(Entry {
        date,
        amount: format!("{sign}{whole}{dot}{fraction} {currency}"),
        description: reference.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_bookings_across_statement_boundaries() {
        let statements = b":60F:C241231EUR0,\r\n\
            :61:2412310102DR12,30NTRFREF\r\n\
            /OCMT/USD13,00/\r\n\
            :86:105?00Transfer?20Geb\r\n\
            \xfchr\r\n\
            :62F:D250102EUR12,30\r\n\
            :86:Statement footer\r\n\
            -:20:next\n\
            :60M:C250102CHF0,\n\
            :61:2501021231RD1,NTRFREF\n\
            :86:Refund\nfrom shop\n\
            :61:250103RC0,005NCHGREF\n\
            :61:250104C2,00NTRFREF\n:62F:C250104CHF3,\n-";
        let entries = parse(statements).expect("synthetic statements");
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].date.to_string(), "2025-01-02");
        assert_eq!(entries[0].amount, "-12.30 EUR");
        assert_eq!(entries[0].description, "Transfer Geb\u{fc}hr");
        assert_eq!(entries[1].date.to_string(), "2024-12-31");
        assert_eq!(entries[1].amount, "+1 CHF");
        assert_eq!(entries[1].description, "Refund from shop");
        assert_eq!(entries[2].date.to_string(), "2025-01-03");
        assert_eq!(entries[2].amount, "-0.005 CHF");
        assert_eq!(entries[3].amount, "+2.00 CHF");
    }

    #[test]
    fn rejects_invalid_postings_instead_of_skipping_them() {
        for field in [
            "250230C1,NTRFX",
            "2502010230C1,NTRFX",
            "250201X1,NTRFX",
            "250201C1,2,3NTRFX",
        ] {
            assert!(
                parse(format!(":60F:C250201EUR0,\n:61:{field}\n:62F:C250201EUR0,").as_bytes())
                    .is_err()
            );
        }
        assert!(parse(b":61:250201C1,NTRFX").is_err());
        assert!(parse(b":60F:C250201EUR0,\n:61:250201C1,NTRFX").is_err());
    }
}
