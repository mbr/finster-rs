//! CAMT turnover layouts from FinTS 3.0 Messages, B.3.2 and C.2.3.1.1.
//! Statement documents are transparent binary fields; XML is not interpreted.

use ::serde::{Deserialize, Serialize, Serializer, ser::Error as _};

use super::{CatalogError, job_groups, parse_job_groups};
use crate::{
    business::sal::{Account, International},
    field::job::JobParameters,
    serde::value::{Body, Element, Group},
    wire::{MAX_BINARY_LENGTH, writer::WireText},
};

/// Describes a bank's CAMT turnover capabilities.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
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
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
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
fn flag(v: &[u8]) -> Result<bool, CatalogError> {
    match v {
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

impl CamtParameters {
    /// Checks the numeric domains and format repetition count.
    fn validate(&self) -> Result<(), CatalogError> {
        if !(1..=9999).contains(&self.retention_days) || !(1..=99).contains(&self.formats.len()) {
            return Err(CatalogError);
        }
        Ok(())
    }
}

impl CamtReport {
    /// Checks the presence and representable size of the documents.
    fn validate_documents(&self) -> Result<(), CatalogError> {
        if self.booked.is_empty()
            || self
                .booked
                .iter()
                .chain(&self.pending)
                .any(|doc| !(1..=MAX_BINARY_LENGTH).contains(&doc.len()))
        {
            return Err(CatalogError);
        }
        Ok(())
    }
}

/// Reads a required physical text element with its field-specific width.
fn bounded_text(element: &Element, width: usize) -> Result<&str, CatalogError> {
    let Element::Text(s) = element else {
        return Err(CatalogError);
    };
    an(s, width)?;
    Ok(s)
}

impl TryFrom<Body> for CamtParameters {
    type Error = CatalogError;

    fn try_from(body: Body) -> Result<Self, CatalogError> {
        let [jobs @ .., Group(parameters)] = body.0.as_slice() else {
            return Err(CatalogError);
        };
        let [days, limit, all, formats @ ..] = parameters.as_slice() else {
            return Err(CatalogError);
        };
        if !(1..=99).contains(&formats.len()) {
            return Err(CatalogError);
        }
        let result = Self {
            common: parse_job_groups(jobs)?,
            retention_days: number(bounded_text(days, 4)?.as_bytes(), 4)?,
            permits_entry_limit: flag(bounded_text(limit, 1)?.as_bytes())?,
            permits_all_accounts: flag(bounded_text(all, 1)?.as_bytes())?,
            formats: formats
                .iter()
                .map(|f| bounded_text(f, 256).map(str::to_owned))
                .collect::<Result<_, _>>()?,
        };
        result.validate()?;
        Ok(result)
    }
}

impl Serialize for CamtParameters {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(S::Error::custom)?;
        let yn = |b| Element::Text(if b { "J" } else { "N" }.into());
        let mut fields = vec![
            Element::Text(self.retention_days.to_string()),
            yn(self.permits_entry_limit),
            yn(self.permits_all_accounts),
        ];
        for format in &self.formats {
            an(format, 256).map_err(S::Error::custom)?;
            fields.push(Element::Text(format.clone()));
        }
        let mut groups = Vec::from(job_groups(self.common));
        groups.push(Group(fields));
        Body(groups).serialize(serializer)
    }
}

impl ReportAccount {
    /// Interprets a physical account group without dropping the E.7 suffix.
    fn from_group(group: Group) -> Result<Self, CatalogError> {
        if let [
            iban,
            bic,
            Element::Omitted,
            Element::Omitted,
            Element::Text(country),
            Element::Omitted,
        ] = group.0.as_slice()
            && country == "280"
        {
            return Ok(Self::InternationalWithGermanCountry(International {
                iban: bounded_text(iban, 34)?.parse().map_err(|_| CatalogError)?,
                bic: bounded_text(bic, 11)?.parse().map_err(|_| CatalogError)?,
            }));
        }
        Account::from_kti_group(group)
            .map(Self::Standard)
            .map_err(|_| CatalogError)
    }

    /// Constructs the exact physical account spelling selected by the report.
    fn to_group(&self) -> Result<Group, CatalogError> {
        match self {
            Self::Standard(account) => account.to_kti_group().map_err(|_| CatalogError),
            Self::InternationalWithGermanCountry(a) => {
                an(a.iban.as_str(), 34)?;
                an(a.bic.as_str(), 11)?;
                Ok(Group(vec![
                    Element::Text(a.iban.to_string()),
                    Element::Text(a.bic.to_string()),
                    Element::Omitted,
                    Element::Omitted,
                    Element::Text("280".into()),
                    Element::Omitted,
                ]))
            }
        }
    }
}

/// Moves a required framed document out of its physical element.
fn document(element: Element) -> Result<Vec<u8>, CatalogError> {
    match element {
        Element::Binary(b) if (1..=MAX_BINARY_LENGTH).contains(&b.len()) => Ok(b),
        _ => Err(CatalogError),
    }
}

impl TryFrom<Body> for CamtReport {
    type Error = CatalogError;

    fn try_from(body: Body) -> Result<Self, CatalogError> {
        let mut groups = body.0.into_iter();
        let account = ReportAccount::from_group(groups.next().ok_or(CatalogError)?)?;
        let descriptor = groups.next().ok_or(CatalogError)?;
        let [field] = descriptor.0.as_slice() else {
            return Err(CatalogError);
        };
        let descriptor = bounded_text(field, 256)?.to_owned();
        let booked = groups
            .next()
            .ok_or(CatalogError)?
            .0
            .into_iter()
            .map(document)
            .collect::<Result<Vec<_>, _>>()?;
        if booked.is_empty() {
            return Err(CatalogError);
        }
        let mut tail = groups.next().unwrap_or_default().0.into_iter();
        let pending = tail.next().map(document).transpose()?;
        if tail.next().is_some() || groups.next().is_some() {
            return Err(CatalogError);
        }
        Ok(Self {
            account,
            descriptor,
            booked,
            pending,
        })
    }
}

impl Serialize for CamtReport {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate_documents().map_err(S::Error::custom)?;
        an(&self.descriptor, 256).map_err(S::Error::custom)?;
        let mut groups = vec![
            self.account.to_group().map_err(S::Error::custom)?,
            Group(vec![Element::Text(self.descriptor.clone())]),
            Group(self.booked.iter().cloned().map(Element::Binary).collect()),
        ];
        if let Some(pending) = &self.pending {
            groups.push(Group(vec![Element::Binary(pending.clone())]));
        }
        Body(groups).serialize(serializer)
    }
}

super::layouts! {
    reference = true;
    Hicazs1, "HICAZS", 1, CamtParameters;
    Hicaz1, "HICAZ", 1, CamtReport;
    Hican1, "HICAN", 1, CamtReport;
}
