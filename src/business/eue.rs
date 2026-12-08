//! Bank parameters for euro express transfers (Messages C.5.5 and D).
//! The version-2 parameter DEG repeats the version-1 DTAZV DEG. Formals
//! H.1.2 forbids shortening nested groups: even the final handbook occupies
//! all 105 positions. Never infer a handbook boundary from a field's value.

use crate::{
    business::{Error, check_header, reject_binary, value::Value},
    wire::{
        ParsedSegment, RawDe,
        writer::{DegWriter, MessageWriter, WireText},
    },
};

/// Verified identifier and version pairs.
pub const LAYOUTS: &[(&str, u16)] = &[("HIEUES", 2)];

/// Number of country entries in one handbook's parameter block.
const COUNTRIES: usize = 99;
/// Six scalar fields followed by the country entries.
const WIDTH: usize = 6 + COUNTRIES;

/// Maximum express transfer amount for a destination.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Limit {
    /// Alphabetic currency identifier.
    pub currency: String,
    /// Unsigned amount denominated in that currency.
    pub amount: Value,
}

/// Destination advertised for one handbook revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destination {
    /// ISO alpha-2 destination country.
    pub country: String,
    /// Optional currency and ceiling, supplied together.
    pub limit: Option<Limit>,
}

/// Bank-specific parameters associated with a DTAZV handbook year.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Handbook {
    /// Four-digit handbook edition.
    pub year: u16,
    /// Maximum T-EUE records in one order; zero means unlimited.
    pub max_transfer_records: u16,
    /// Threshold in EUR above which reporting is required.
    pub reporting_threshold: Value,
    /// Reporting record identifiers from the advertised handbook.
    pub reporting_records: Vec<String>,
    /// Instruction keys from that handbook, retaining significant zeroes.
    pub instruction_keys: Vec<String>,
    /// Maximum number of keys usable together.
    pub max_instruction_keys: Option<u8>,
    /// Up to 99 destination slots. Decoding omits only trailing empty slots.
    pub destinations: Vec<Option<Destination>>,
}

/// Parameters for the euro express transfer order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Body {
    /// Maximum orders of this type per customer message.
    pub max_orders: u16,
    /// Minimum number of signatures per order.
    pub min_signatures: u8,
    /// Required signature security class.
    pub security_class: u8,
    /// One block per advertised DTAZV edition, in wire order.
    pub handbooks: Vec<Handbook>,
}

/// Reads canonical unsigned decimal in a field of up to four digits.
fn num(bytes: &[u8], width: usize) -> Result<u16, Error> {
    if bytes.is_empty()
        || bytes.len() > width
        || (bytes.len() > 1 && bytes[0] == b'0')
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(Error::Invalid("invalid numeric parameter"));
    }
    Ok(bytes.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')))
}

/// Reads a semicolon-delimited list without mistaking an empty item for omission.
fn list(bytes: &[u8], max: usize) -> Result<Vec<String>, Error> {
    if bytes.len() > max {
        return Err(Error::Invalid("DTAZV list too long"));
    }
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    bytes
        .split(|&b| b == b';')
        .map(|s| {
            let token: String = s.iter().copied().map(char::from).collect();
            check_token(&token)?;
            Ok(token)
        })
        .collect()
}

/// Validates the lexical envelope; the handbook supplies the code vocabulary.
fn check_token(token: &str) -> Result<(), Error> {
    if token.is_empty()
        || token.contains(';')
        || token.trim_matches(' ') != token
        || WireText::an(token).is_err()
    {
        return Err(Error::Invalid("invalid handbook code"));
    }
    Ok(())
}

/// Writes a bounded list as a single Latin-1 text DE.
fn write_list(out: &mut DegWriter<'_>, items: &[String], max: usize) -> Result<(), Error> {
    let mut field = String::new();
    let mut len = 0;
    for token in items {
        check_token(token)?;
        len += token.chars().count() + usize::from(!field.is_empty());
        if len > max {
            return Err(Error::Invalid("DTAZV list too long"));
        }
        if !field.is_empty() {
            field.push(';');
        }
        field.push_str(token);
    }
    out.de(WireText::an(&field).map_err(|_| Error::Invalid("invalid handbook code"))?);
    Ok(())
}

/// Checks the shape of an alphabetic country or currency identifier.
fn alpha(code: &str, width: usize) -> bool {
    code.len() == width && code.bytes().all(|b| b.is_ascii_uppercase())
}

impl Destination {
    /// Reads the country and optional currency/amount pair (Messages D).
    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let invalid = Error::Invalid("invalid EUE destination");
        let mut fields = std::str::from_utf8(bytes).map_err(|_| invalid)?.split(';');
        let country = fields
            .next()
            .filter(|s| alpha(s, 2))
            .ok_or(invalid)?
            .to_owned();
        let limit = match (fields.next(), fields.next(), fields.next()) {
            (None, None, None) => None,
            (Some(cur), Some(value), None) if alpha(cur, 3) => Some(Limit {
                currency: cur.to_owned(),
                amount: value.parse()?,
            }),
            _ => return Err(invalid),
        };
        Ok(Self { country, limit })
    }

    /// Formats the single composite `an` DE for this country.
    fn encode(&self) -> Result<String, Error> {
        if !alpha(&self.country, 2) {
            return Err(Error::Invalid("invalid destination country"));
        }
        match &self.limit {
            None => Ok(self.country.clone()),
            Some(l) if alpha(&l.currency, 3) => {
                Ok(format!("{};{};{}", self.country, l.currency, l.amount))
            }
            _ => Err(Error::Invalid("invalid limit currency")),
        }
    }
}

impl Handbook {
    /// Reads a nested version-1 group at its fixed boundary.
    fn decode(fields: &[RawDe]) -> Result<Self, Error> {
        let year = num(&fields[0].0, 4)?;
        if year < 1000 {
            return Err(Error::Invalid("short handbook year"));
        }
        let max_transfer_records = num(&fields[1].0, 4)?;
        let reporting_threshold = std::str::from_utf8(&fields[2].0)
            .map_err(|_| Error::Invalid("invalid reporting threshold"))?
            .parse()?;
        let reporting_records = list(&fields[3].0, 16)?;
        let instruction_keys = list(&fields[4].0, 64)?;
        let max_instruction_keys = (!fields[5].0.is_empty())
            .then(|| num(&fields[5].0, 1).map(|n| n as u8))
            .transpose()?;
        let countries = &fields[6..];
        let used = countries
            .iter()
            .rposition(|f| !f.0.is_empty())
            .map_or(0, |i| i + 1);
        let destinations = countries[..used]
            .iter()
            .map(|f| {
                (!f.0.is_empty())
                    .then(|| Destination::decode(&f.0))
                    .transpose()
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            year,
            max_transfer_records,
            reporting_threshold,
            reporting_records,
            instruction_keys,
            max_instruction_keys,
            destinations,
        })
    }

    /// Writes all optional positions, including padding before the next edition.
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), Error> {
        if !(1000..=9999).contains(&self.year)
            || self.max_transfer_records > 9999
            || self.max_instruction_keys.is_some_and(|n| n > 9)
            || self.destinations.len() > COUNTRIES
        {
            return Err(Error::Invalid("handbook parameter out of range"));
        }
        out.de(self.year)
            .de(self.max_transfer_records)
            .de(self.reporting_threshold.to_string().as_bytes());
        write_list(out, &self.reporting_records, 16)?;
        write_list(out, &self.instruction_keys, 64)?;
        if let Some(n) = self.max_instruction_keys {
            out.de(u16::from(n));
        } else {
            out.de(b"".as_slice());
        }
        for i in 0..COUNTRIES {
            if let Some(Some(country)) = self.destinations.get(i) {
                out.de(country.encode()?.as_bytes());
            } else {
                out.de(b"".as_slice());
            }
        }
        Ok(())
    }
}

impl Body {
    /// Decodes the exact registered layout without guessing omitted boundaries.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        if !LAYOUTS.contains(&(seg.seg_type(), seg.version())) {
            return Err(Error::Unsupported);
        }
        check_header(seg.seg_type(), seg.seg_num(), seg.reference())?;
        reject_binary(seg)?;
        let scalar = |i, w| match seg.deg(i).map(|g| g.0.as_slice()) {
            Some([de]) => num(&de.0, w),
            _ => Err(Error::Invalid("invalid common parameter")),
        };
        let max_orders = scalar(0, 3)?;
        let min_signatures = scalar(1, 1)? as u8;
        let security_class = scalar(2, 1)? as u8;
        if min_signatures > 3 || security_class > 4 {
            return Err(Error::Invalid("invalid signature parameters"));
        }
        let fields = &seg
            .deg(3)
            .ok_or(Error::Invalid("missing handbook parameters"))?
            .0;
        if seg.deg(4).is_some() || fields.is_empty() || !fields.len().is_multiple_of(WIDTH) {
            return Err(Error::Invalid("invalid nested handbook width"));
        }
        let handbooks = fields
            .chunks_exact(WIDTH)
            .map(Handbook::decode)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            max_orders,
            min_signatures,
            security_class,
            handbooks,
        })
    }

    /// Encodes the complete bank parameter segment with a required reference.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        check_header("HIEUES", number, reference)?;
        if self.max_orders > 999
            || self.min_signatures > 3
            || self.security_class > 4
            || self.handbooks.is_empty()
        {
            return Err(Error::Invalid("invalid EUE parameters"));
        }
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        let mut seg = writer
            .segment_with_reference(
                "HIEUES",
                number,
                2,
                reference.ok_or(Error::Invalid("missing bank reference"))?,
            )
            .map_err(|_| Error::Invalid("invalid EUE header"))?;
        seg.deg().de(self.max_orders);
        seg.deg().de(u16::from(self.min_signatures));
        seg.deg().de(u16::from(self.security_class));
        let mut out = seg.deg();
        for h in &self.handbooks {
            h.write(&mut out)?;
        }
        drop(seg);
        Ok(bytes)
    }
}
