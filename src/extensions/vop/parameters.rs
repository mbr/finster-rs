//! Bank parameters for verification of payee (FinTS 3.0 VOP, C.10.7 and D).

use super::{an, group, member, number};
use crate::{
    extensions::{DecodePayload, end, latin1},
    field::job::JobParameters,
    segments::SegmentPayload,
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
pub struct Hivpps {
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

impl SegmentPayload for Hivpps {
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

impl DecodePayload for Hivpps {
    fn decode_body(seg: &ParsedSegment) -> Result<Self, WriteError> {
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
    }
}

/// Advertises support for confirming the verification result (`HIVPAS`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hivpas {
    /// Common bank job parameters; no job-specific group follows.
    pub job: JobParameters,
}

impl SegmentPayload for Hivpas {
    const TYPE: &'static str = "HIVPAS";
    const VERSION: u16 = 1;

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        Ok(())
    }
}

impl DecodePayload for Hivpas {
    fn decode_body(seg: &ParsedSegment) -> Result<Self, WriteError> {
        end(seg, 3)?;
        Ok(Self {
            job: JobParameters::read(seg)?,
        })
    }
}

/// Advertises the payment orders eligible for opt-out (`HIVOOS`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hivoos {
    /// Common bank job parameters.
    pub job: JobParameters,
    /// Whether the opt-out disclosure may contain formatting markup.
    pub structured_disclosure: bool,
    /// Segment identifiers for eligible batch orders.
    pub payment_orders: Vec<String>,
}

impl SegmentPayload for Hivoos {
    const TYPE: &'static str = "HIVOOS";
    const VERSION: u16 = 1;

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(out);
        let mut params = out.deg();
        params.de(jn(self.structured_disclosure));
        write_orders(&mut params, &self.payment_orders)
    }
}

impl DecodePayload for Hivoos {
    fn decode_body(seg: &ParsedSegment) -> Result<Self, WriteError> {
        end(seg, 4)?;
        Ok(Self {
            job: JobParameters::read(seg)?,
            structured_disclosure: flag(seg, 0)?,
            payment_orders: read_orders(seg, 1)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use super::{Hivoos, Hivpas, Hivpps, ReportDelivery};
    use crate::{
        extensions::{DecodePayload, decode},
        field::job::{JobParameters, SecurityClass},
        segments::Segment,
        wire::writer::MessageWriter,
    };

    /// Compares the typed payload and its wire image independently.
    fn fixture<T: DecodePayload + Debug + Eq>(value: T, wire: &[u8]) {
        assert_eq!(decode::<T>(wire).expect("valid fixture"), value);
        let mut bytes = Vec::new();
        Segment::new(2, value)
            .write_to(&mut MessageWriter::new(&mut bytes))
            .expect("valid parameters");
        assert_eq!(bytes, wire);
    }

    /// Checks scalar prefixes, escaped URNs and repeated fields within a DEG.
    #[test]
    fn parameter_fixtures() {
        let job = JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation)
            .expect("valid limits");
        fixture(Hivpas { job }, b"HIVPAS:2:1+999+3+4'");
        fixture(
            Hivoos {
                job,
                structured_disclosure: false,
                payment_orders: vec!["HKCCM".into(), "HKIPM".into()],
            },
            b"HIVOOS:2:1+999+3+4+N:HKCCM:HKIPM'",
        );
        fixture(
            Hivpps {
                job,
                max_transactions: 0,
                structured_disclosure: true,
                delivery: ReportDelivery::Cumulative,
                single_order_batches: false,
                allow_entry_count: true,
                report_formats: "urn:pain.002;urn:pain.002.001.10".into(),
                payment_orders: vec!["HKCCS".into(), "HKCCM".into()],
            },
            b"HIVPPS:2:1+999+3+4+0:J:V:N:J:urn?:pain.002;urn?:pain.002.001.10:HKCCS:HKCCM'",
        );
    }

    /// Rejects invalid codes, framing, counts, lengths and group boundaries.
    #[test]
    fn malformed_parameters() {
        for fields in [
            "10000000:J:S:J:N:fmt:HKCCS",
            "00:J:S:J:N:fmt:HKCCS",
            "1:J:X:J:N:fmt:HKCCS",
            "1:J:S:N:Y:fmt:HKCCS",
            "1:J:S:N:N::HKCCS",
            "1:J:S:N:N:fmt;;fmt:HKCCS",
            "1:J:S:N:N:fmt",
            "1:J:S:N:N:fmt:HKCCS+HKCCM",
        ] {
            assert!(
                decode::<Hivpps>(format!("HIVPPS:2:1+1+0+0+{fields}'").as_bytes()).is_err(),
                "{fields}"
            );
        }
        let long = format!("HIVPPS:2:1+1+0+0+1:N:S:N:N:{}:HKCCS'", "x".repeat(1025));
        assert!(decode::<Hivpps>(long.as_bytes()).is_err());
        for fields in [
            "J",
            "N:HKCCM::HKIPM",
            "N:HkCCM",
            "N:1CCM",
            "N:HKABCDE",
            "N:@5@HKCCM",
            "X:HKCCM",
        ] {
            assert!(
                decode::<Hivoos>(format!("HIVOOS:2:1+1+0+0+{fields}'").as_bytes()).is_err(),
                "{fields}"
            );
        }
        for fields in ["1+0+0+J", "1+0", "1+4+0", "1+0+5", "0001+0+0"] {
            assert!(
                decode::<Hivpas>(format!("HIVPAS:2:1+{fields}'").as_bytes()).is_err(),
                "{fields}"
            );
        }
    }
}
