//! Bank parameters for euro express transfers (Messages C.5.5 and D).
//! The version-2 parameter DEG repeats the version-1 DTAZV DEG. Formals
//! H.1.2 forbids shortening nested groups: even the final handbook occupies
//! all 105 positions. Never infer a handbook boundary from a field's value.

use serde::{Deserialize, Serialize, Serializer, ser::Error as _};

use crate::{
    business::{Error, check_reference, reject_binary},
    field::{Amount, Decimal, job::JobParameters},
    segments::SegmentPayload,
    serde::value::{Body, Element, Group},
    wire::{
        ParsedSegment, RawDe,
        writer::{DegWriter, SegmentWriter, WireText, WriteError},
    },
};

/// Number of country entries in one handbook's parameter block.
const COUNTRIES: usize = 99;
/// Six scalar fields followed by the country entries.
const WIDTH: usize = 6 + COUNTRIES;

/// Destination advertised for one handbook revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destination {
    /// ISO alpha-2 destination country.
    pub country: String,
    /// Optional currency and ceiling, supplied together.
    pub limit: Option<Amount>,
}

/// Bank-specific parameters associated with a DTAZV handbook year.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Handbook {
    /// Four-digit handbook edition.
    pub year: u16,
    /// Maximum T-EUE records in one order; zero means unlimited.
    pub max_transfer_records: u16,
    /// Threshold in EUR above which reporting is required.
    pub reporting_threshold: Decimal,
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
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hieues2 {
    /// Per-job bank parameters.
    pub job: JobParameters,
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
    parse_list(
        &bytes.iter().copied().map(char::from).collect::<String>(),
        max,
    )
}

/// Parses handbook codes after Latin-1 decoding.
fn parse_list(text: &str, max: usize) -> Result<Vec<String>, Error> {
    if text.chars().count() > max {
        return Err(Error::Invalid("DTAZV list too long"));
    }
    if text.is_empty() {
        return Ok(Vec::new());
    }
    text.split(';')
        .map(|token| {
            if !valid_token(token) {
                return Err(Error::Invalid("invalid handbook code"));
            }
            Ok(token.to_owned())
        })
        .collect()
}

/// Validates the lexical envelope; the handbook supplies the code vocabulary.
fn valid_token(token: &str) -> bool {
    !token.is_empty()
        && !token.contains(';')
        && token.trim_matches(' ') == token
        && WireText::an(token).is_ok()
}

/// Writes a bounded list as a single Latin-1 text DE.
fn write_list(out: &mut DegWriter<'_>, items: &[String], max: usize) -> Result<(), WriteError> {
    out.de(WireText::an(&format_list(items, max)?)?);
    Ok(())
}

/// Joins validated codes into one bounded field.
fn format_list(items: &[String], max: usize) -> Result<String, WriteError> {
    let mut field = String::new();
    let mut len = 0;
    for token in items {
        if !valid_token(token) {
            return Err(WriteError::InvalidField("handbook code"));
        }
        len += token.chars().count() + usize::from(!field.is_empty());
        if len > max {
            return Err(WriteError::InvalidField("DTAZV list too long"));
        }
        if !field.is_empty() {
            field.push(';');
        }
        field.push_str(token);
    }
    Ok(field)
}

/// Checks the shape of an alphabetic country or currency identifier.
fn alpha(code: &str, width: usize) -> bool {
    code.len() == width && code.bytes().all(|b| b.is_ascii_uppercase())
}

impl Destination {
    /// Reads the country and optional currency/amount pair (Messages D).
    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        Self::parse(
            std::str::from_utf8(bytes).map_err(|_| Error::Invalid("invalid EUE destination"))?,
        )
    }

    /// Splits the composite destination text into country and optional ceiling.
    fn parse(value: &str) -> Result<Self, Error> {
        let invalid = Error::Invalid("invalid EUE destination");
        let mut fields = value.split(';');
        let country = fields
            .next()
            .filter(|s| alpha(s, 2))
            .ok_or(invalid)?
            .to_owned();
        let limit = match (fields.next(), fields.next(), fields.next()) {
            (None, None, None) => None,
            (Some(cur), Some(value), None) => Some(Amount {
                currency: cur.parse()?,
                value: value.parse()?,
            }),
            _ => return Err(invalid),
        };
        Ok(Self { country, limit })
    }

    /// Formats the single composite `an` DE for this country.
    fn encode(&self) -> Result<String, WriteError> {
        if !alpha(&self.country, 2) {
            return Err(WriteError::InvalidField("destination country"));
        }
        match &self.limit {
            None => Ok(self.country.clone()),
            Some(l) => Ok(format!("{};{};{}", self.country, l.currency, l.value)),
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

    /// Checks numeric widths and available country slots before encoding.
    fn validate(&self) -> Result<(), WriteError> {
        if !(1000..=9999).contains(&self.year)
            || self.max_transfer_records > 9999
            || self.max_instruction_keys.is_some_and(|n| n > 9)
            || self.destinations.len() > COUNTRIES
        {
            return Err(WriteError::InvalidField("handbook parameter out of range"));
        }
        Ok(())
    }

    /// Writes all optional positions, including padding before the next edition.
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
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

/// Reads a physical text field without conflating binary and omitted slots.
fn text(element: &Element) -> Result<&str, Error> {
    match element {
        Element::Text(s) => Ok(s),
        Element::Omitted => Ok(""),
        Element::Binary(_) => Err(Error::Invalid("unexpected binary data element")),
    }
}

/// Reads the only field in a scalar job parameter group.
fn scalar(group: &Group) -> Result<&str, Error> {
    let [element] = group.0.as_slice() else {
        return Err(Error::Invalid("job parameters"));
    };
    text(element)
}

impl TryFrom<Body> for Hieues2 {
    type Error = Error;

    fn try_from(body: Body) -> Result<Self, Error> {
        let [max, signatures, class, editions] = body.0.as_slice() else {
            return Err(Error::Invalid("expected four parameter groups"));
        };
        let job_error = |_| Error::Invalid("job parameters");
        let job = JobParameters::new(
            num(scalar(max)?.as_bytes(), 3)?,
            num(scalar(signatures)?.as_bytes(), 1)? as u8,
            scalar(class)?.parse().map_err(job_error)?,
        )
        .map_err(job_error)?;
        if editions.0.is_empty() || !editions.0.len().is_multiple_of(WIDTH) {
            return Err(Error::Invalid("invalid nested handbook width"));
        }
        let mut handbooks = Vec::new();
        for fields in editions.0.chunks_exact(WIDTH) {
            let year = num(text(&fields[0])?.as_bytes(), 4)?;
            if year < 1000 {
                return Err(Error::Invalid("short handbook year"));
            }
            let keys = text(&fields[5])?;
            let mut destinations = Vec::new();
            for field in &fields[6..] {
                let code = text(field)?;
                if !code.is_empty() {
                    destinations.push(Some(Destination::parse(code)?));
                } else {
                    destinations.push(None);
                }
            }
            destinations.truncate(
                destinations
                    .iter()
                    .rposition(Option::is_some)
                    .map_or(0, |i| i + 1),
            );
            handbooks.push(Handbook {
                year,
                max_transfer_records: num(text(&fields[1])?.as_bytes(), 4)?,
                reporting_threshold: text(&fields[2])?.parse()?,
                reporting_records: parse_list(text(&fields[3])?, 16)?,
                instruction_keys: parse_list(text(&fields[4])?, 64)?,
                max_instruction_keys: (!keys.is_empty())
                    .then(|| num(keys.as_bytes(), 1).map(|n| n as u8))
                    .transpose()?,
                destinations,
            });
        }
        Ok(Self { job, handbooks })
    }
}

/// Represents an empty optional field by its explicit physical slot.
fn slot(value: String) -> Element {
    if value.is_empty() {
        Element::Omitted
    } else {
        Element::Text(value)
    }
}

impl Serialize for Hieues2 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.handbooks.is_empty() {
            return Err(S::Error::custom("missing handbook parameters"));
        }
        let mut fields = Vec::new();
        for h in &self.handbooks {
            h.validate().map_err(S::Error::custom)?;
            fields.extend([
                Element::Text(h.year.to_string()),
                Element::Text(h.max_transfer_records.to_string()),
                Element::Text(h.reporting_threshold.to_string()),
                slot(format_list(&h.reporting_records, 16).map_err(S::Error::custom)?),
                slot(format_list(&h.instruction_keys, 64).map_err(S::Error::custom)?),
                h.max_instruction_keys
                    .map_or(Element::Omitted, |n| Element::Text(n.to_string())),
            ]);
            let end = fields.len() + COUNTRIES;
            for destination in &h.destinations {
                fields.push(match destination {
                    Some(d) => Element::Text(d.encode().map_err(S::Error::custom)?),
                    None => Element::Omitted,
                });
            }
            fields.resize(end, Element::Omitted);
        }
        let max = self.job.max_orders();
        let signatures = self.job.min_signatures();
        let class = self.job.security_class;
        Body(vec![
            Group(vec![Element::Text(max.to_string())]),
            Group(vec![Element::Text(signatures.to_string())]),
            Group(vec![Element::Text(class.to_string())]),
            Group(fields),
        ])
        .serialize(serializer)
    }
}

impl SegmentPayload for Hieues2 {
    const TYPE: &'static str = "HIEUES";
    const VERSION: u16 = 2;
    type DecodeError = Error;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Error> {
        check_reference::<Self>(seg)?;
        reject_binary(seg)?;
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
            job: JobParameters::read(seg).map_err(|_| Error::Invalid("job parameters"))?,
            handbooks,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if self.handbooks.is_empty() {
            return Err(WriteError::InvalidField("missing handbook parameters"));
        }
        self.job.write(seg);
        let mut out = seg.deg();
        for h in &self.handbooks {
            h.write(&mut out)?;
        }
        Ok(())
    }
}
