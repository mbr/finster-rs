//! Bank parameters for verification of payee (FinTS 3.0 VOP, C.10.7 and D).

use super::{an, group, member, number};
use crate::{
    extensions::{end, latin1, validated},
    field::job::JobParameters,
    segments::{DecodePayload, SegmentPayload},
    wire::{
        ParsedSegment,
        writer::{DegWriter, SegmentWriter, WriteError},
    },
};

/// How the bank reports transaction results across partial deliveries.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportDelivery {
    /// Later deliveries report on previously pending transactions.
    Incremental,
    /// Each delivery includes the accumulated results.
    Cumulative,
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
        if !id.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
            || id.ends_with(' ')
            || id.chars().any(char::is_lowercase)
        {
            return Err(WriteError::InvalidField("payment order identifier"));
        }
        out.de(an(id, 6, "payment order identifier")?);
    }
    Ok(())
}

/// Reads the identifiers occupying the remainder of the parameter group.
fn read_orders(seg: &ParsedSegment, start: usize) -> Result<Vec<String>, WriteError> {
    let fields = group(seg, 3, start + 1, usize::MAX)?;
    (start..fields.0.len())
        .map(|i| member(seg, 3, i).map(latin1))
        .collect()
}

/// Advertises verification requirements and supported report formats (`HIVPPS`).
#[derive(Clone, Debug, Eq, PartialEq)]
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

impl SegmentPayload for Hivpps1 {
    const TYPE: &'static str = "HIVPPS";
    const VERSION: u16 = 1;

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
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
            .de(an(&self.report_formats, 1024, "report formats")?);
        write_orders(&mut params, &self.payment_orders)
    }
}

impl DecodePayload for Hivpps1 {
    type Error = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::Error> {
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hivpas1 {
    /// Common bank job parameters; no job-specific group follows.
    pub job: JobParameters,
}

impl SegmentPayload for Hivpas1 {
    const TYPE: &'static str = "HIVPAS";
    const VERSION: u16 = 1;

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        Ok(())
    }
}

impl DecodePayload for Hivpas1 {
    type Error = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::Error> {
        validated(seg, || {
            end(seg, 3)?;
            Ok(Self {
                job: JobParameters::read(seg)?,
            })
        })
    }
}

/// Advertises the payment orders eligible for opt-out (`HIVOOS`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hivoos1 {
    /// Common bank job parameters.
    pub job: JobParameters,
    /// Whether the opt-out disclosure may contain formatting markup.
    pub structured_disclosure: bool,
    /// Segment identifiers for eligible batch orders.
    pub payment_orders: Vec<String>,
}

impl SegmentPayload for Hivoos1 {
    const TYPE: &'static str = "HIVOOS";
    const VERSION: u16 = 1;

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        let mut params = out.deg();
        params.de(jn(self.structured_disclosure));
        write_orders(&mut params, &self.payment_orders)
    }
}

impl DecodePayload for Hivoos1 {
    type Error = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::Error> {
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
