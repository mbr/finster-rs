//! Bank parameters for verification of payee (FinTS 3.0 VOP, C.10.7 and D).

use ::serde::{Deserialize, Serialize, Serializer, ser};

use super::{an, group, member, number};
use crate::{
    extensions::{Bpd, end, latin1, validated},
    field::job::JobParameters,
    segments::SegmentPayload,
    serde::value::{Element, Group},
    wire::{
        ParsedSegment,
        writer::{DegWriter, SegmentWriter, WireText, WriteError},
    },
};

/// How the bank reports transaction results across partial deliveries.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "char", into = "char")]
pub enum ReportDelivery {
    /// Later deliveries report on previously pending transactions.
    Incremental,
    /// Each delivery includes the accumulated results.
    Cumulative,
}

impl From<ReportDelivery> for char {
    fn from(mode: ReportDelivery) -> Self {
        match mode {
            ReportDelivery::Incremental => 'S',
            ReportDelivery::Cumulative => 'V',
        }
    }
}

impl TryFrom<char> for ReportDelivery {
    type Error = WriteError;

    fn try_from(code: char) -> Result<Self, Self::Error> {
        match code {
            'S' => Ok(Self::Incremental),
            'V' => Ok(Self::Cumulative),
            _ => Err(WriteError::InvalidField("report delivery mode")),
        }
    }
}

/// Reads a mandatory FinTS yes/no code in the job-specific parameter group.
fn flag(seg: &ParsedSegment, i: usize) -> Result<bool, WriteError> {
    match member(seg, 3, i)? {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(WriteError::InvalidField("VOP parameter flag")),
    }
}

/// Encodes a FinTS yes/no code.
fn jn(value: bool) -> &'static [u8] {
    if value { b"J" } else { b"N" }
}

/// Writes the mandatory repeated payment segment identifiers within one DEG.
fn write_orders(out: &mut DegWriter, orders: &[String]) -> Result<(), WriteError> {
    if orders.is_empty() {
        return Err(WriteError::InvalidField("missing payment order"));
    }
    for id in orders {
        out.de(payment_order(id)?);
    }
    Ok(())
}

/// Validates the repertoire, width and capitalization of a segment identifier.
fn payment_order(id: &str) -> Result<WireText<'_>, WriteError> {
    if !id.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
        || id.ends_with(' ')
        || id.chars().any(char::is_lowercase)
    {
        return Err(WriteError::InvalidField("payment order identifier"));
    }
    an(id, 6, "payment order identifier")
}

/// Reads the identifiers occupying the remainder of the parameter group.
fn read_orders(seg: &ParsedSegment, start: usize) -> Result<Vec<String>, WriteError> {
    let fields = group(seg, 3, start + 1, usize::MAX)?;
    (start..fields.0.len())
        .map(|i| member(seg, 3, i).map(latin1))
        .collect()
}

/// Advertises verification requirements and supported report formats (`HIVPPS`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "ParameterBody")]
pub struct Hivpps1 {
    /// Common bank job parameters.
    pub job: JobParameters,
    /// Maximum transactions per opt-in batch, or zero for unlimited.
    pub max_transactions: u32,
    /// Whether the disclosure may contain formatting markup.
    pub structured_disclosure: bool,
    /// Delivery mode for payment status reports.
    pub delivery: ReportDelivery,
    /// Whether batches containing just one transaction are permitted.
    pub single_order_batches: bool,
    /// Whether the customer may request a specific number of entries.
    pub allow_entry_count: bool,
    /// Semicolon-separated report schema URNs in one alphanumeric field.
    pub report_formats: String,
    /// Segment identifiers for orders requiring verification.
    pub payment_orders: Vec<String>,
}

impl Hivpps1 {
    /// Checks the batch limit and the nonempty list of report format names.
    fn check_reports(&self) -> Result<WireText<'_>, WriteError> {
        if self.max_transactions > 9_999_999 {
            return Err(WriteError::InvalidField("maximum opt-in transactions"));
        }
        if self
            .report_formats
            .split(';')
            .any(|urn| urn.trim().is_empty())
        {
            return Err(WriteError::InvalidField("empty report format"));
        }
        an(&self.report_formats, 1024, "report formats")
    }
}

impl SegmentPayload for Hivpps1 {
    const TYPE: &'static str = "HIVPPS";
    const VERSION: u16 = 1;

    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        let reports = self.check_reports()?;
        let mut params = out.deg();
        params
            .de(self.max_transactions)
            .de(jn(self.structured_disclosure))
            .de(match self.delivery {
                ReportDelivery::Incremental => b"S".as_slice(),
                ReportDelivery::Cumulative => b"V".as_slice(),
            })
            .de(jn(self.single_order_batches))
            .de(jn(self.allow_entry_count))
            .de(reports);
        write_orders(&mut params, &self.payment_orders)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 4)?;
            Ok(Self {
                job: JobParameters::read(seg)?,
                max_transactions: number(member(seg, 3, 0)?)?,
                structured_disclosure: flag(seg, 1)?,
                delivery: match member(seg, 3, 2)? {
                    b"S" => ReportDelivery::Incremental,
                    b"V" => ReportDelivery::Cumulative,
                    _ => return Err(WriteError::InvalidField("report delivery mode")),
                },
                single_order_batches: flag(seg, 3)?,
                allow_entry_count: flag(seg, 4)?,
                report_formats: latin1(member(seg, 3, 5)?),
                payment_orders: read_orders(seg, 6)?,
            })
        })
    }
}

/// Advertises support for confirming the verification result (`HIVPAS`).
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Hivpas1 {
    /// Common bank job parameters; no job-specific group follows.
    pub job: JobParameters,
}

impl SegmentPayload for Hivpas1 {
    const TYPE: &'static str = "HIVPAS";
    const VERSION: u16 = 1;

    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 3)?;
            Ok(Self {
                job: JobParameters::read(seg)?,
            })
        })
    }
}

/// Advertises the payment orders eligible for opt-out (`HIVOOS`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "ParameterBody")]
pub struct Hivoos1 {
    /// Common bank job parameters.
    pub job: JobParameters,
    /// Whether the opt-out disclosure may contain formatting markup.
    pub structured_disclosure: bool,
    /// Segment identifiers for eligible batch orders.
    pub payment_orders: Vec<String>,
}

/// Job prefix followed by a variable-width parameter group.
type ParameterBody = Bpd<Group>;

/// Writes the fixed parameter fields followed by the repeated order identifiers.
fn serialize_params<S: Serializer>(
    job: JobParameters,
    mut fields: Vec<Element>,
    orders: &[String],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if orders.is_empty() {
        return Err(ser::Error::custom("missing payment order"));
    }
    for id in orders {
        payment_order(id).map_err(ser::Error::custom)?;
        fields.push(Element::Text(id.clone()));
    }
    Bpd::new(job, Group(fields)).serialize(serializer)
}

/// Encodes a boolean into a parameter group element.
fn flag_element(flag: bool) -> Element {
    Element::Text(if flag { "J" } else { "N" }.into())
}

impl Serialize for Hivoos1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_params(
            self.job,
            vec![flag_element(self.structured_disclosure)],
            &self.payment_orders,
            serializer,
        )
    }
}

impl Serialize for Hivpps1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.check_reports().map_err(ser::Error::custom)?;
        let fields = vec![
            Element::Text(self.max_transactions.to_string()),
            flag_element(self.structured_disclosure),
            Element::Text(char::from(self.delivery).to_string()),
            flag_element(self.single_order_batches),
            flag_element(self.allow_entry_count),
            Element::Text(self.report_formats.trim_matches(' ').into()),
        ];
        serialize_params(self.job, fields, &self.payment_orders, serializer)
    }
}

/// Consumes the mandatory text elements of a job-specific group in wire order.
struct Fields(std::vec::IntoIter<Element>);

impl Fields {
    /// Rejects missing, padded and binary fields rather than coercing to text.
    fn text(&mut self) -> Result<String, WriteError> {
        match self.0.next() {
            Some(Element::Text(s)) if !s.is_empty() && s.trim_matches(' ') == s => Ok(s),
            _ => Err(WriteError::InvalidField("VOP parameter text")),
        }
    }

    /// Reads a canonical FinTS boolean code.
    fn flag(&mut self) -> Result<bool, WriteError> {
        match self.text()?.as_str() {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(WriteError::InvalidField("VOP parameter flag")),
        }
    }

    /// Checks the entire remaining list, including its minimum cardinality.
    fn orders(mut self) -> Result<Vec<String>, WriteError> {
        if self.0.len() == 0 {
            return Err(WriteError::InvalidField("missing payment order"));
        }
        (0..self.0.len())
            .map(|_| {
                let id = self.text()?;
                payment_order(&id)?;
                Ok(id)
            })
            .collect()
    }
}

impl TryFrom<ParameterBody> for Hivoos1 {
    type Error = WriteError;

    fn try_from(body: ParameterBody) -> Result<Self, WriteError> {
        let job = body.job()?;
        let mut fields = Fields(body.params.0.into_iter());
        Ok(Self {
            job,
            structured_disclosure: fields.flag()?,
            payment_orders: fields.orders()?,
        })
    }
}

impl TryFrom<ParameterBody> for Hivpps1 {
    type Error = WriteError;

    fn try_from(body: ParameterBody) -> Result<Self, WriteError> {
        let job = body.job()?;
        let mut fields = Fields(body.params.0.into_iter());
        let value = Self {
            job,
            max_transactions: number(fields.text()?.as_bytes())?,
            structured_disclosure: fields.flag()?,
            delivery: fields
                .text()?
                .parse::<char>()
                .map_err(|_| WriteError::InvalidField("report delivery mode"))?
                .try_into()?,
            single_order_batches: fields.flag()?,
            allow_entry_count: fields.flag()?,
            report_formats: fields.text()?,
            payment_orders: fields.orders()?,
        };
        value.check_reports()?;
        Ok(value)
    }
}

impl SegmentPayload for Hivoos1 {
    const TYPE: &'static str = "HIVOOS";
    const VERSION: u16 = 1;

    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        let mut params = out.deg();
        params.de(jn(self.structured_disclosure));
        write_orders(&mut params, &self.payment_orders)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 4)?;
            Ok(Self {
                job: JobParameters::read(seg)?,
                structured_disclosure: flag(seg, 0)?,
                payment_orders: read_orders(seg, 1)?,
            })
        })
    }
}
