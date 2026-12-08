//! Serializes table fields with deferred separators and atomic segment writes.

use jiff::civil::{Date, Time};

use super::VirtualDate;
use crate::wire::writer::{DegWriter, MessageWriter, SegmentWriter, WireText, WriteError};

/// Result of writing one syntactic unit.
type Written = Result<(), WriteError>;

/// Validates the protocol header before appending a complete table.
pub(super) fn segment(
    out: &mut MessageWriter<'_>,
    code: &str,
    version: u16,
    number: u16,
    reference: Option<u16>,
    write: impl FnOnce(&mut Segment<'_, '_>) -> Written,
) -> Written {
    if super::layouts::requires_reference(code, version) != reference.is_some() {
        return Err(WriteError::InvalidHeader);
    }
    out.append_with_reference(code, number, version, reference, |out| {
        write(&mut Segment { out, pending: 0 })
    })
}

/// Tracks omitted top-level positions that precede the next present DEG.
pub(super) struct Segment<'a, 'b> {
    /// Writes each present or intervening DEG.
    out: &'a mut SegmentWriter<'b>,
    /// Counts interior omissions without emitting trailing delimiters.
    pending: usize,
}

impl Segment<'_, '_> {
    /// Defers omitted DEGs.
    pub(super) fn skip(&mut self, width: usize) {
        self.pending += width;
    }

    /// Writes one nonempty top-level position, including its group delimiter.
    pub(super) fn put(&mut self, write: impl FnOnce(&mut Group<'_, '_>) -> Written) -> Written {
        for _ in 0..std::mem::take(&mut self.pending) {
            self.out.deg();
        }
        Group {
            out: &mut self.out.deg(),
            pending: 0,
            emitted: 0,
        }
        .put(write)
    }
}

/// Tracks flattened component positions across nested record boundaries.
pub(super) struct Group<'a, 'b> {
    /// Writes components within the current top-level DEG.
    out: &'a mut DegWriter<'b>,
    /// Counts components omitted since the previous scalar.
    pending: usize,
    /// Counts present scalars, including empty binary frames.
    emitted: usize,
}

/// Checks cardinality using table bounds, including unbounded lists.
pub(super) fn count(n: usize, min: usize, max: usize) -> Written {
    if (min..=max).contains(&n) {
        Ok(())
    } else {
        Err(WriteError::InvalidField("repetitions"))
    }
}

/// Checks wire length and the table's permitted literals before escaping.
fn bounds(len: usize, min: usize, max: usize, bytes: &[u8], allowed: &[&str]) -> Written {
    if !(min..=max).contains(&len)
        || (!allowed.is_empty() && !allowed.iter().any(|a| a.as_bytes() == bytes))
    {
        return Err(WriteError::InvalidField("length or allowed codes"));
    }
    Ok(())
}

impl<'b> Group<'_, 'b> {
    /// Defers the full component span of an absent group or scalar.
    pub(super) fn skip(&mut self, width: usize) {
        if width != usize::MAX {
            self.pending += width;
        }
    }

    /// Refuses to encode a present group indistinguishable from an absent one.
    pub(super) fn put(&mut self, write: impl FnOnce(&mut Self) -> Written) -> Written {
        let before = self.emitted;
        write(self)?;
        if self.emitted == before {
            return Err(WriteError::InvalidField("empty group"));
        }
        Ok(())
    }

    /// Writes a nested DEG in full, even at the end of the outer group (H.1.2).
    pub(super) fn nested(&mut self, write: impl FnOnce(&mut Self) -> Written) -> Written {
        self.put(write)?;
        self.flush();
        Ok(())
    }

    /// Writes all deferred component positions.
    fn flush(&mut self) {
        for _ in 0..std::mem::take(&mut self.pending) {
            self.out.de(&b""[..]);
        }
    }

    /// Flushes pending interior holes before writing the next actual value.
    fn next(&mut self) -> &mut DegWriter<'b> {
        self.flush();
        self.emitted += 1;
        self.out
    }

    /// Emits opaque bytes without escaping or copying into an intermediate buffer.
    pub(super) fn bin(&mut self, v: &[u8], min: usize, max: usize, allowed: &[&str]) -> Written {
        bounds(v.len(), min, max, v, allowed)?;
        self.next().de_binary(v);
        Ok(())
    }

    /// Validates and writes single-line FinTS text.
    pub(super) fn an(&mut self, v: &str, min: usize, max: usize, allowed: &[&str]) -> Written {
        self.text(v, min, max, allowed, false)
    }

    /// Validates and writes multiline FinTS text.
    pub(super) fn txt(&mut self, v: &str, min: usize, max: usize, allowed: &[&str]) -> Written {
        self.text(v, min, max, allowed, true)
    }

    /// Measures single-byte encoded characters rather than UTF-8 bytes.
    fn text(
        &mut self,
        v: &str,
        min: usize,
        max: usize,
        allowed: &[&str],
        multiline: bool,
    ) -> Written {
        let v = v.trim_matches(' ');
        let text = if multiline {
            WireText::txt(v)?
        } else {
            WireText::an(v)?
        };
        bounds(v.chars().count(), min, max, v.as_bytes(), allowed)?;
        self.next().de(text);
        Ok(())
    }

    /// Emits a checked ASCII representation using the common escaping path.
    fn ascii(&mut self, v: &[u8], min: usize, max: usize, allowed: &[&str]) -> Written {
        bounds(v.len(), min, max, v, allowed)?;
        self.next().de(v);
        Ok(())
    }

    /// Writes a digit sequence without discarding leading zeros.
    pub(super) fn dig(&mut self, v: &str, min: usize, max: usize, allowed: &[&str]) -> Written {
        if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
            return Err(WriteError::InvalidField("digits"));
        }
        self.ascii(v.as_bytes(), min, max, allowed)
    }

    /// Writes canonical unsigned decimal numbers.
    pub(super) fn num(&mut self, v: &u64, min: usize, max: usize, allowed: &[&str]) -> Written {
        self.ascii(itoa::Buffer::new().format(*v).as_bytes(), min, max, allowed)
    }

    /// Checks the numeric domain separately from its encoded length.
    pub(super) fn bounded(
        &mut self,
        v: &u64,
        min: usize,
        max: usize,
        allowed: &[&str],
        domain: std::ops::RangeInclusive<u64>,
    ) -> Written {
        if !domain.contains(v) {
            return Err(WriteError::InvalidField("numeric range"));
        }
        self.num(v, min, max, allowed)
    }

    /// Writes the FinTS yes/no representation.
    pub(super) fn jn(&mut self, v: &bool, min: usize, max: usize, allowed: &[&str]) -> Written {
        self.ascii(if *v { b"J" } else { b"N" }, min, max, allowed)
    }

    /// Writes an uppercase currency code.
    pub(super) fn cur(&mut self, v: &str, min: usize, max: usize, allowed: &[&str]) -> Written {
        if !v.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(WriteError::InvalidField("currency code"));
        }
        self.ascii(v.as_bytes(), min, max, allowed)
    }

    /// Writes a comma-delimited canonical decimal without floating-point conversion.
    pub(super) fn wrt(&mut self, v: &str, min: usize, max: usize, allowed: &[&str]) -> Written {
        let (whole, fraction) = v
            .split_once(',')
            .ok_or(WriteError::InvalidField("amount"))?;
        if super::scalar::num(whole.as_bytes()).is_err()
            || !fraction.bytes().all(|b| b.is_ascii_digit())
            || fraction.ends_with('0')
        {
            return Err(WriteError::InvalidField("amount"));
        }
        self.ascii(v.as_bytes(), min, max, allowed)
    }

    /// Writes an amount that must be strictly greater than zero.
    pub(super) fn positive(
        &mut self,
        v: &str,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Written {
        if v == "0," {
            return Err(WriteError::InvalidField("positive amount"));
        }
        self.wrt(v, min, max, allowed)
    }

    /// Writes a Gregorian date with four year digits.
    pub(super) fn dat(&mut self, v: &Date, min: usize, max: usize, allowed: &[&str]) -> Written {
        let year = u16::try_from(v.year()).map_err(|_| WriteError::InvalidField("year"))?;
        self.vdat(
            &VirtualDate {
                year,
                month: v.month() as u8,
                day: v.day() as u8,
            },
            min,
            max,
            allowed,
        )
    }

    /// Writes a virtual date without requiring a real Gregorian day.
    pub(super) fn vdat(
        &mut self,
        v: &VirtualDate,
        min: usize,
        max: usize,
        allowed: &[&str],
    ) -> Written {
        if v.year > 9999 || !(1..=12).contains(&v.month) || !(1..=31).contains(&v.day) {
            return Err(WriteError::InvalidField("virtual date"));
        }
        let number = u32::from(v.year) * 10000 + u32::from(v.month) * 100 + u32::from(v.day);
        self.ascii(&padded::<8>(number), min, max, allowed)
    }

    /// Writes local time without silently losing fractional seconds.
    pub(super) fn tim(&mut self, v: &Time, min: usize, max: usize, allowed: &[&str]) -> Written {
        if v.subsec_nanosecond() != 0 {
            return Err(WriteError::InvalidField("subsecond time"));
        }
        let number = v.hour() as u32 * 10000 + v.minute() as u32 * 100 + v.second() as u32;
        self.ascii(&padded::<6>(number), min, max, allowed)
    }
}

/// Extracts fixed-width decimal digits for validated date and time components.
fn padded<const N: usize>(mut n: u32) -> [u8; N] {
    let mut digits = [b'0'; N];
    for digit in digits.iter_mut().rev() {
        *digit += (n % 10) as u8;
        n /= 10;
    }
    digits
}
