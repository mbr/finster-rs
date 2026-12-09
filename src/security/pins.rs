//! PIN/TAN-specific business parameter data (`HIPINS:1`, PIN/TAN B.8.1).

pub(crate) mod job;
mod serde_body;

use super::{SecurityError, groups, number, read_job, shape, text};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Describes TAN use for a supported order. Runtime exemptions are not inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderRule {
    /// Segment identifier of the order.
    pub segment: String,
    /// Bank's TAN requirement flag for the order.
    pub tan_required: bool,
}

/// Bank-supplied length hints, field labels and order rules, not credentials.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hipins1 {
    /// Generic business parameter prefix.
    pub header: JobParameters,
    /// Minimum PIN length if advertised.
    pub min_pin: Option<u16>,
    /// Maximum PIN length if advertised.
    pub max_pin: Option<u16>,
    /// Maximum TAN length if advertised.
    pub max_tan: Option<u16>,
    /// Bank's label for the user identifier.
    pub user_label: Option<String>,
    /// Bank's label for the customer identifier.
    pub customer_label: Option<String>,
    /// Ordered business transaction declarations.
    pub orders: Vec<OrderRule>,
}

/// Checks that a value can be written without trimming or truncation.
fn field(value: &str, max: usize) -> Result<WireText<'_>, WriteError> {
    if value.trim_matches(' ') != value {
        return Err(WriteError::InvalidField("parameter text"));
    }
    WireText::an_required(value, max, "parameter text")
}

/// Checks the embedded request identifier without consulting a registry.
fn identifier(value: &str) -> Result<WireText<'_>, WriteError> {
    if !value.starts_with(['B', 'D', 'G', 'H', 'V', 'X']) || value.chars().any(char::is_lowercase) {
        return Err(WriteError::InvalidField("order identifier"));
    }
    field(value, 6)
}

impl SegmentPayload for Hipins1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HIPINS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        if s.reference().is_none() {
            return Err(SecurityError::Field("reference"));
        }
        groups(s, 4, 4)?;
        shape(s, 3, 0, 5 + 2 * 999)?;
        let header = read_job(s)?;
        let n = s.deg(3).ok_or(SecurityError::Field("parameters"))?.0.len();
        let present = |d| !matches!(s.de(3, d), None | Some([])) || s.is_binary(3, d);
        let length = |d| {
            present(d)
                .then(|| number(s, 3, d, 2).map(|v| v as u16))
                .transpose()
        };
        let label = |d| present(d).then(|| text(s, 3, d, 30)).transpose();
        let min_pin = length(0)?;
        let max_pin = length(1)?;
        if min_pin.zip(max_pin).is_some_and(|(lo, hi)| lo > hi) {
            return Err(SecurityError::Field("PIN length range"));
        }
        let mut orders = Vec::new();
        for d in (5..n).step_by(2) {
            let segment = text(s, 3, d, 6)?;
            identifier(&segment).map_err(|_| SecurityError::Field("order identifier"))?;
            let tan_required = match text(s, 3, d + 1, 1)?.as_str() {
                "J" => true,
                "N" => false,
                _ => return Err(SecurityError::Field("TAN required")),
            };
            orders.push(OrderRule {
                segment,
                tan_required,
            });
        }
        Ok(Self {
            header,
            min_pin,
            max_pin,
            max_tan: length(2)?,
            user_label: label(3)?,
            customer_label: label(4)?,
            orders,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.header.write(seg);
        if self.orders.len() > 999
            || self
                .min_pin
                .zip(self.max_pin)
                .is_some_and(|(lo, hi)| lo > hi)
        {
            return Err(WriteError::InvalidField("PIN/TAN parameters"));
        }
        let lengths = [self.min_pin, self.max_pin, self.max_tan];
        let labels = [self.user_label.as_deref(), self.customer_label.as_deref()];
        let end = if self.orders.is_empty() {
            labels.iter().rposition(Option::is_some).map_or_else(
                || {
                    lengths
                        .iter()
                        .rposition(Option::is_some)
                        .map_or(0, |i| i + 1)
                },
                |i| i + 4,
            )
        } else {
            5
        };
        let mut deg = seg.deg();
        for value in lengths.into_iter().take(end) {
            match value {
                Some(v @ 0..=99) => {
                    deg.de(v);
                }
                Some(_) => return Err(WriteError::InvalidField("credential length")),
                None => {
                    deg.de(b"".as_slice());
                }
            }
        }
        for value in labels.into_iter().take(end.saturating_sub(3)) {
            if let Some(label) = value {
                deg.de(field(label, 30)?);
            } else {
                deg.de(b"".as_slice());
            }
        }
        for rule in &self.orders {
            deg.de(identifier(&rule.segment)?).de(if rule.tan_required {
                b"J".as_slice()
            } else {
                b"N".as_slice()
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Hipins1;
    use crate::{parse_message, segments::SegmentPayload, wire::writer::MessageWriter};

    /// Rejects invalid transaction identifiers without appending a partial response.
    #[test]
    fn invalid_order_does_not_append_partial_segment() {
        let parsed =
            parse_message(b"HIPINS:1:1:2+1+0+0+:::::HKCCS:J'").expect("valid wire framing");
        let mut info = parsed[0]
            .decode_as::<Hipins1>()
            .expect("PIN/TAN information");
        info.orders[0].segment = "invalid".into();
        assert!(crate::serde::ser::to_body(&info).is_err());
        let mut out = b"prefix".to_vec();
        assert!(
            MessageWriter::new(&mut out)
                .append_with_reference(Hipins1::TYPE, 1, Hipins1::VERSION, Some(2), |s| info
                    .write(s))
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }
}
