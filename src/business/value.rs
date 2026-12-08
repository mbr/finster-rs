//! Exact unsigned magnitudes for FinTS `wrt` fields.

use std::{fmt, str::FromStr};

use crate::business::Error;

/// An unsigned base-ten number representable as a FinTS `wrt` (Formals B.4).
/// Its value is `coefficient / 10^scale`; no binary floating point or
/// assumption about a currency's minor unit is involved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Value {
    /// All significant digits, including any interior zeroes.
    coefficient: u64,
    /// Number of decimal places after shortening.
    scale: u8,
}

impl Value {
    /// Returns the integer coefficient at this value's decimal scale.
    pub fn coefficient(self) -> u64 {
        self.coefficient
    }

    /// Returns the number of decimal places.
    pub fn scale(self) -> u8 {
        self.scale
    }
}

impl FromStr for Value {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (whole, fraction) = s
            .split_once(',')
            .ok_or(Error::Invalid("missing decimal comma"))?;
        if s.len() > 15
            || whole.is_empty()
            || (whole.len() > 1 && whole.starts_with('0'))
            || fraction.ends_with('0')
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(Error::Invalid("invalid FinTS monetary value"));
        }
        let coefficient = whole
            .bytes()
            .chain(fraction.bytes())
            .fold(0, |n, b| n * 10 + u64::from(b - b'0'));
        Ok(Self {
            coefficient,
            scale: fraction.len() as u8,
        })
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.scale == 0 {
            return write!(f, "{},", self.coefficient);
        }
        let divisor = 10u64.pow(self.scale.into());
        write!(
            f,
            "{},{:0width$}",
            self.coefficient / divisor,
            self.coefficient % divisor,
            width = usize::from(self.scale)
        )
    }
}
