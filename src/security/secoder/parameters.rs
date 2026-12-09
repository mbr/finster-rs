//! Version-one Secoder bank parameter segments (Secoder B.3, B.5 and E).

mod body;

use std::collections::HashMap;

use super::{
    super::{SecurityError, groups, read_job, shape, text},
    Hiazss1, Hiviss1, check_reference,
};
use crate::{
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// First transaction record after the fillers, SAK slot and nine EMV slots.
const AZS_FIRST: usize = 12;
/// The enclosing version-one DEG restricts the larger standalone DE to 4 KiB.
const RULE_LIMIT: usize = 4096;

/// Checks a nested canonical `num` without treating codes as integers.
fn num(s: &str, digits: usize) -> bool {
    (1..=digits).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_digit())
        && !(s.len() > 1 && s.starts_with('0'))
}

/// Checks the common transaction identifier and version at a record's start.
fn transaction_prefix(id: &str, version: &str) -> bool {
    id.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
        && id.chars().count() <= 6
        && !id.ends_with(' ')
        && !id.chars().any(char::is_lowercase)
        && num(version, 3)
}

/// Checks a function-811 transaction permission record and its v1 fillers.
fn check_permission(s: &str) -> Result<(), SecurityError> {
    let fields: Vec<_> = s.split_terminator(';').collect();
    match fields.as_slice() {
        [id, version, "0", "1", functions @ ..]
            if transaction_prefix(id, version)
                && functions.len() <= 99
                && functions.iter().all(|f| *f == "811") =>
        {
            Ok(())
        }
        _ => Err(SecurityError::Field("AZS transaction")),
    }
}

/// Validates the ordered seven-column display table and counts placeholders per index.
fn display_indices(s: &str) -> Result<HashMap<&str, (usize, usize)>, SecurityError> {
    let mut indices = HashMap::new();
    let columns: Vec<_> = s.split_terminator(';').collect();
    for row in columns.chunks(7) {
        let col = |i| row.get(i).copied().unwrap_or("");
        if !num(row[0], 3)
            || !matches!(col(1), "" | "L" | "R")
            || !(col(2).is_empty() || num(col(2), 2))
            || col(3).chars().count() > 32
            || !matches!(col(4), "" | "0")
            || !matches!(col(5), "" | "00" | "01" | "03" | "05" | "07")
            || !matches!(col(6), "" | "D0" | "DF" | "E0" | "EF")
        {
            return Err(SecurityError::Field("Secoder dataset"));
        }
        let (datasets, placeholders) = indices.entry(row[0]).or_insert((0, 0));
        *datasets += 1;
        *placeholders += col(3).matches('#').count();
        if *datasets > 2 || *placeholders > 1 || (col(3).contains('#') && col(2).is_empty()) {
            return Err(SecurityError::Field("Secoder display definition"));
        }
    }
    Ok(indices)
}

/// Checks address syntax without resolving an order field or XML occurrence.
fn valid_position(format: &str, position: &str) -> bool {
    let ordinal = |s: &str| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && s.bytes().any(|b| b != b'0')
    };
    match format {
        "" => position.is_empty(),
        "1" => position.split_once(',').map_or_else(
            || ordinal(position),
            |(group, element)| ordinal(group) && ordinal(element),
        ),
        "2" | "3" | "4" => position.rsplit_once('.').is_some_and(|(name, index)| {
            !name.is_empty() && !name.chars().any(char::is_whitespace) && ordinal(index)
        }),
        _ => false,
    }
}

/// Checks the v2 compound DE layout used inside a v1 visualization segment.
fn check_rule(s: &str, indices: &HashMap<&str, (usize, usize)>) -> Result<(), SecurityError> {
    let fields: Vec<_> = s.split_terminator(';').collect();
    let [id, version, "J" | "N", "0" | "811", bindings @ ..] = fields.as_slice() else {
        return Err(SecurityError::Field("Secoder rule"));
    };
    if !transaction_prefix(id, version) || bindings.is_empty() {
        return Err(SecurityError::Field("Secoder rule"));
    }
    for binding in bindings.chunks(4) {
        let Some((_, placeholders)) = indices.get(binding[0]) else {
            return Err(SecurityError::Field("Secoder display index"));
        };
        let format = binding.get(1).copied().unwrap_or("");
        let position = binding.get(2).copied().unwrap_or("");
        if (*placeholders == 0) != position.is_empty()
            || !valid_position(format, position)
            || position.chars().count() > 256
            || binding.get(3).is_some_and(|s| s.chars().count() > 64)
        {
            return Err(SecurityError::Field("Secoder data binding"));
        }
    }
    Ok(())
}

/// Checks a complete compound DE before splitting it or opening a segment.
fn field(s: &str, max: usize) -> Result<WireText<'_>, WriteError> {
    if s.trim_matches(' ') != s {
        return Err(WriteError::InvalidField("Secoder parameter whitespace"));
    }
    WireText::an_required(s, max, "Secoder parameter")
}

impl SegmentPayload for Hiazss1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HIAZSS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference(s, true)?;
        groups(s, 4, 4)?;
        let header = read_job(s)?;
        let group = s.deg(3).ok_or(SecurityError::Field("parameters"))?;
        shape(s, 3, AZS_FIRST + 1, usize::MAX)?;
        if text(s, 3, 0, 1)? != "1"
            || text(s, 3, 1, 1)? != "N"
            || (2..AZS_FIRST).any(|i| s.is_binary(3, i) || s.de(3, i) != Some(&[]))
        {
            return Err(SecurityError::Field("AZS fillers"));
        }
        let transactions = (AZS_FIRST..group.0.len())
            .map(|i| {
                let record = text(s, 3, i, 512)?;
                check_permission(&record)?;
                Ok(record)
            })
            .collect::<Result<_, SecurityError>>()?;
        Ok(Self {
            header,
            transactions,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if self.transactions.is_empty() {
            return Err(WriteError::InvalidField("AZS transactions"));
        }
        let mut fields = Vec::new();
        for record in &self.transactions {
            check_permission(record)?;
            fields.push(field(record, 512)?);
        }
        self.header.write(seg);
        let mut deg = seg.deg();
        deg.de(1u16).de(b"N".as_slice());
        for _ in 2..AZS_FIRST {
            deg.de(b"".as_slice());
        }
        for record in fields {
            deg.de(record);
        }
        Ok(())
    }
}

impl SegmentPayload for Hiviss1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HIVISS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference(s, true)?;
        groups(s, 4, 4)?;
        let header = read_job(s)?;
        let group = s.deg(3).ok_or(SecurityError::Field("parameters"))?;
        shape(s, 3, 2, usize::MAX)?;
        let display_table = text(s, 3, 0, 16384)?;
        let indices = display_indices(&display_table)?;
        let rules = (1..group.0.len())
            .map(|i| {
                let rule = text(s, 3, i, RULE_LIMIT)?;
                check_rule(&rule, &indices)?;
                Ok(rule)
            })
            .collect::<Result<_, SecurityError>>()?;
        Ok(Self {
            header,
            display_table,
            rules,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if self.rules.is_empty() {
            return Err(WriteError::InvalidField("Secoder rules"));
        }
        let table = field(&self.display_table, 16384)?;
        let indices = display_indices(&self.display_table)?;
        let mut fields = Vec::new();
        for rule in &self.rules {
            check_rule(rule, &indices)?;
            fields.push(field(rule, RULE_LIMIT)?);
        }
        self.header.write(seg);
        let mut deg = seg.deg();
        deg.de(table);
        for rule in fields {
            deg.de(rule);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Hiazss1, Hiviss1};
    use crate::{
        field::job::{JobParameters, SecurityClass},
        parse_message,
        security::SecurityError,
        segments::SegmentPayload,
        wire::writer::MessageWriter,
    };

    /// Checks independent wire fixtures including both repeated DEs and Latin-1 text.
    #[test]
    fn parameter_fixtures() {
        let header = JobParameters::new(99, 1, SecurityClass::CertifiedNonRepudiation)
            .expect("valid limits");
        let azs = Hiazss1 {
            header,
            transactions: vec!["HKUEB;0;0;1;811".into(), "HKIDN;2;0;1".into()],
        };
        let vis = Hiviss1 {
            header,
            display_table: "1;;;Empf\u{e4}nger:;;;;1;R;16;#;0;01;DF".into(),
            rules: vec!["HKUEB;0;N;811;1;1;3,1".into()],
        };
        let azs_wire = b"HIAZSS:3:1:2+99+1+4+1:N:::::::::::HKUEB;0;0;1;811:HKIDN;2;0;1'";
        let vis_wire =
            b"HIVISS:3:1:2+99+1+4+1;;;Empf\xe4nger?:;;;;1;R;16;#;0;01;DF:HKUEB;0;N;811;1;1;3,1'";
        fixture(azs_wire, azs);
        fixture(vis_wire, vis);
    }

    /// Checks the typed fields and exact bank segment encoding.
    fn fixture<T>(wire: &[u8], value: T)
    where
        T: SegmentPayload<DecodeError = SecurityError>
            + PartialEq
            + ::serde::Serialize
            + ::serde::de::DeserializeOwned,
    {
        let prefix = format!("{}:3:1:2", T::TYPE);
        assert_eq!(
            crate::serde::ser::to_body(&value).expect("serialize parameters"),
            wire.strip_prefix(prefix.as_bytes())
                .expect("header")
                .strip_suffix(b"'")
                .expect("terminator")
        );
        let parsed = parse_message(wire).expect("wire fixture");
        assert!(parsed[0].decode_as::<T>().expect("parameters") == value);
        assert!(
            parsed[0]
                .decode_serde_as::<T>()
                .expect("derived parameters")
                == value
        );
        let mut out = Vec::new();
        value
            .write(
                &mut MessageWriter::new(&mut out)
                    .segment_with_reference(T::TYPE, 3, T::VERSION, 2)
                    .expect("header"),
            )
            .expect("write");
        assert_eq!(out, wire);
    }

    /// Invalid public values must not leave a partial bank response on the wire.
    #[test]
    fn invalid_rule_leaves_output_untouched() {
        let value = Hiviss1 {
            header: JobParameters::new(1, 0, SecurityClass::NoService).expect("valid limits"),
            display_table: "1;;;Label".into(),
            rules: vec!["HKUEB;1;N;811;1".into(), "HKUEB;1;N;811;2".into()],
        };
        assert!(crate::serde::ser::to_body(&value).is_err());
        let mut out = b"prefix".to_vec();
        assert!(
            MessageWriter::new(&mut out)
                .append_with_reference(Hiviss1::TYPE, 3, Hiviss1::VERSION, Some(1), |s| value
                    .write(s))
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }

    /// Rejects shifted positions, invalid table references, framing and version errors.
    #[test]
    fn malformed_parameters() {
        for wire in [
            "HIAZSS:1:1:1+1+1+1+1:N:::HKUEB;0;0;1",
            "HIAZSS:1:1:1+1+1+1+1:N:::::::::::HKUEB;1;0;2",
            "HIVISS:1:1:1+1+1+1+1:HKUEB;0;N;0;2",
            "HIVISS:1:1:1+1+1+1+1;R;5;#:HKUEB;0;N;0;1",
            "HIVISS:1:1:1+1+1+1+1;R;5;#:HKUEB;0;N;0;1;4;CdtrAcct",
            "HIVISS:1:1:1+1+1+1+1;R;5;#:HKUEB;0;N;0;1;1;3,0",
            "HIVISS:1:1:1+1+1+1+@1@1:HKUEB;1;N;811;1",
            "HIVISS:1:2:1+1+1+1+1:HKUEB;0;N;0;1",
            "HIVISS:1:1+1+1+1+1:HKUEB;0;N;0;1",
        ] {
            let parsed = parse_message(format!("{wire}'").as_bytes()).expect("valid wire");
            assert!(
                parsed[0].decode_as::<Hiazss1>().is_err()
                    && parsed[0].decode_as::<Hiviss1>().is_err()
                    && parsed[0].decode_serde_as::<Hiazss1>().is_err()
                    && parsed[0].decode_serde_as::<Hiviss1>().is_err(),
                "{wire}"
            );
        }
    }
}
