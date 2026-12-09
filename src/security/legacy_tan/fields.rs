//! Positional field codecs for the archived two-step TAN layouts.

use jiff::civil::DateTime;
use sec::Secret;

use super::SecurityError;
use crate::{
    security::{binary, number, shape, tan::Account, text},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Encodes and decodes one optional group in a version-specific layout.
pub(super) trait Slot: Sized {
    /// Decodes the group at its fixed position.
    fn read(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError>;
    /// Reports whether the group occupies a wire position.
    fn present(&self) -> bool;
    /// Appends a populated group.
    fn write(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError>;

    /// Emits this field and its leading placeholders only when populated.
    fn write_at(
        &self,
        out: &mut SegmentWriter,
        next: &mut usize,
        idx: usize,
        max: usize,
    ) -> Result<(), WriteError> {
        if self.present() {
            for _ in *next..idx {
                out.deg();
            }
            self.write(out, max)?;
            *next = idx + 1;
        }
        Ok(())
    }
}

/// Codec for the populated form of an optional group.
trait Value: Sized {
    /// Reads a populated group.
    fn read_value(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError>;
    /// Appends one populated group.
    fn write_value(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError>;
}

impl<T: Value> Slot for Option<T> {
    fn read(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError> {
        if s.de(g, 0).is_none() {
            Ok(None)
        } else {
            T::read_value(s, g, max).map(Some)
        }
    }
    fn present(&self) -> bool {
        self.is_some()
    }
    fn write(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError> {
        if let Some(value) = self {
            value.write_value(out, max)?;
        }
        Ok(())
    }
}

/// Checks that encoding does not normalize or truncate the supplied text.
fn bounded(s: &str, max: usize) -> Result<WireText<'_>, WriteError> {
    if s.trim_matches(' ') != s {
        return Err(WriteError::InvalidField("TAN text"));
    }
    WireText::an_required(s, max, "TAN text")
}

impl Value for Secret<String> {
    fn read_value(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError> {
        shape(s, g, 1, 1)?;
        Ok(Secret::new(text(s, g, 0, max)?))
    }
    fn write_value(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError> {
        out.deg().de(bounded(self.reveal(), max)?);
        Ok(())
    }
}

impl Value for Secret<Vec<u8>> {
    fn read_value(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError> {
        shape(s, g, 1, 1)?;
        Ok(Secret::new(binary(s, g, 0, max)?.to_vec()))
    }
    fn write_value(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError> {
        if !(1..=max).contains(&self.reveal().len()) {
            return Err(WriteError::InvalidField("TAN binary"));
        }
        out.deg().de_binary(self.reveal());
        Ok(())
    }
}

impl Value for bool {
    fn read_value(s: &ParsedSegment, g: usize, _: usize) -> Result<Self, SecurityError> {
        shape(s, g, 1, 1)?;
        match text(s, g, 0, 1)?.as_str() {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(SecurityError::Field("TAN flag")),
        }
    }
    fn write_value(&self, out: &mut SegmentWriter, _: usize) -> Result<(), WriteError> {
        out.deg().de(WireText::an(if *self { "J" } else { "N" })?);
        Ok(())
    }
}

impl Value for u16 {
    fn read_value(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError> {
        shape(s, g, 1, 1)?;
        number(s, g, 0, max)?
            .try_into()
            .map_err(|_| SecurityError::Field("TAN number"))
    }
    fn write_value(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError> {
        out.deg().de(bounded(&self.to_string(), max)?);
        Ok(())
    }
}

impl Value for Account {
    fn read_value(s: &ParsedSegment, g: usize, _: usize) -> Result<Self, SecurityError> {
        Account::decode(s, g)?.ok_or(SecurityError::Field("kti"))
    }
    fn write_value(&self, out: &mut SegmentWriter, _: usize) -> Result<(), WriteError> {
        for field in [
            &self.iban,
            &self.bic,
            &self.account,
            &self.subaccount,
            &self.country,
            &self.bank,
        ]
        .into_iter()
        .flatten()
        {
            let text = field.reveal();
            if text.trim_matches(' ') != text {
                return Err(WriteError::InvalidField("kti"));
            }
        }
        Account::write(self, out).map_err(WriteError::from)
    }
}

impl Value for DateTime {
    fn read_value(s: &ParsedSegment, g: usize, _: usize) -> Result<Self, SecurityError> {
        shape(s, g, 2, 2)?;
        let date = text(s, g, 0, 8)?;
        let time = text(s, g, 1, 6)?;
        let error = SecurityError::Field("challenge expiry");
        if date.len() != 8
            || time.len() != 6
            || !date.bytes().chain(time.bytes()).all(|b| b.is_ascii_digit())
            || &time[4..] > "59"
        {
            return Err(error);
        }
        Self::strptime("%Y%m%d%H%M%S", format!("{date}{time}")).map_err(|_| error)
    }
    fn write_value(&self, out: &mut SegmentWriter, _: usize) -> Result<(), WriteError> {
        if self.year() < 0 || self.subsec_nanosecond() != 0 {
            return Err(WriteError::InvalidField("challenge expiry"));
        }
        out.deg()
            .de(WireText::an(&self.strftime("%Y%m%d").to_string())?)
            .de(WireText::an(&self.strftime("%H%M%S").to_string())?);
        Ok(())
    }
}

impl Slot for Vec<Option<Secret<String>>> {
    fn read(s: &ParsedSegment, g: usize, max: usize) -> Result<Self, SecurityError> {
        let Some(group) = s.deg(g) else {
            return Ok(Vec::new());
        };
        shape(s, g, 0, 9)?;
        let values = (0..group.0.len())
            .map(|i| {
                if s.de(g, i) == Some(&[][..]) && !s.is_binary(g, i) {
                    Ok(None)
                } else {
                    text(s, g, i, max).map(|v| Some(Secret::new(v)))
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !values.is_empty() && values.iter().all(Option::is_none) {
            return Err(SecurityError::Field("challenge parameters"));
        }
        Ok(values)
    }
    fn present(&self) -> bool {
        !self.is_empty()
    }
    fn write(&self, out: &mut SegmentWriter, max: usize) -> Result<(), WriteError> {
        let end = self
            .iter()
            .rposition(Option::is_some)
            .ok_or(WriteError::InvalidField("challenge parameters"))?;
        if self.len() > 9 {
            return Err(WriteError::InvalidField("challenge parameters"));
        }
        let mut group = out.deg();
        for field in &self[..=end] {
            group.de(match field {
                Some(s) => bounded(s.reveal(), max)?,
                None => WireText::an("")?,
            });
        }
        Ok(())
    }
}
