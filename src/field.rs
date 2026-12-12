//! FinTS data element types shared across segment layouts.
//!
//! [`Decimal`] is an unsigned `wrt`, also used for rates; [`Amount`] pairs it
//! with a currency for the `btg` group. Neither rounds values to cents. A
//! debit or credit indicator belongs to the surrounding balance, not the value.
//!
//! ```
//! use finster::field::{Amount, Decimal};
//!
//! let fee = Amount {
//!     value: Decimal::from_parts(125, 3)?,
//!     currency: "EUR".parse()?,
//! };
//! assert_eq!(fee.value.to_string(), "0,125");
//! # Ok::<(), finster::field::Error>(())
//! ```

mod account_serde;
pub mod administration;
pub mod business;
pub mod catalog;
pub mod extensions;
pub mod job;
pub mod schema;
pub mod security;
pub mod signature;

use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::wire::writer::WireText;

/// Identifies a malformed field without retaining its contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    /// The input is not a canonical unsigned `wrt` value.
    #[error("invalid FinTS decimal")]
    Decimal,
    /// The input is not a three-letter uppercase code.
    #[error("invalid FinTS currency code")]
    CurrencyCode,
    /// The input is not a three-digit code.
    #[error("invalid FinTS country code")]
    CountryCode,
    /// The German bank code is absent or not eight ASCII digits.
    #[error("invalid German BLZ")]
    GermanBlz,
    /// The input is not representable in an IBAN data element.
    #[error("invalid FinTS IBAN field")]
    Iban,
    /// The input is not representable in a BIC data element.
    #[error("invalid FinTS BIC field")]
    Bic,
}

/// An unsigned FinTS `wrt` (Formals B.4), equal to `coefficient / 10^scale`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Decimal {
    /// Digits of the magnitude without the decimal comma.
    coefficient: u64,
    /// Number of decimal places in canonical form.
    scale: u8,
}

impl Decimal {
    /// Constructs an exact magnitude, shortening trailing fractional zeroes.
    ///
    /// Returns an error if the shortened value exceeds the `wrt` wire width.
    pub fn from_parts(mut coefficient: u64, mut scale: u8) -> Result<Self, Error> {
        if coefficient == 0 {
            scale = 0;
        } else {
            while scale > 0 && coefficient.is_multiple_of(10) {
                coefficient /= 10;
                scale -= 1;
            }
        }
        // Fourteen digits fit beside the comma. At least one precedes it.
        if coefficient >= 100_000_000_000_000 || scale > 13 {
            return Err(Error::Decimal);
        }
        Ok(Self { coefficient, scale })
    }

    /// Returns the integer coefficient at this decimal's scale.
    pub fn coefficient(self) -> u64 {
        self.coefficient
    }

    /// Returns the number of decimal places.
    pub fn scale(self) -> u8 {
        self.scale
    }
}

impl FromStr for Decimal {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (whole, fraction) = s.split_once(',').ok_or(Error::Decimal)?;
        if s.len() > 15
            || whole.is_empty()
            || (whole.len() > 1 && whole.starts_with('0'))
            || fraction.ends_with('0')
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(Error::Decimal);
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

impl fmt::Display for Decimal {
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

/// Deserializes a text element through its domain syntax check.
macro_rules! deserialize_text {
    ($name:ident) => {
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer)?
                    .parse()
                    .map_err(de::Error::custom)
            }
        }
    };
}

deserialize_text!(Decimal);

impl Serialize for Decimal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Represents a validated code or identifier as a single text element.
macro_rules! text_field {
    ($name:ident) => {
        deserialize_text!($name);

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }
    };
}

/// Defines a fixed-width ASCII code with no registry lookup.
macro_rules! code {
    ($(#[$doc:meta])* $name:ident, $check:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name([u8; 3]);

        text_field!($name);

        impl $name {
            /// Borrows the three-character wire representation.
            pub fn as_str(&self) -> &str {
                std::str::from_utf8(&self.0).expect("validated ASCII code")
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let bytes: [u8; 3] = s.as_bytes().try_into().map_err(|_| Error::$name)?;
                if !bytes.iter().all(u8::$check) {
                    return Err(Error::$name);
                }
                Ok(Self(bytes))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

code!(
    /// A FinTS `cur`: three uppercase ASCII letters (Formals B.4).
    CurrencyCode, is_ascii_uppercase
);
code!(
    /// A FinTS `ctr`: three ASCII digits, including any leading zeroes.
    CountryCode, is_ascii_digit
);

impl CountryCode {
    /// Germany's FinTS country code (`280`, not modern ISO 3166-1 `276`).
    pub const GERMANY: Self = Self(*b"280");
}

/// A FinTS institution identifier (`kik` version 1).
///
/// Serde represents the country and optional national code as one group when
/// embedded in a body. Country-specific checks belong to the segment profile.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BankId {
    /// Country whose national identification scheme applies.
    pub country: CountryCode,
    /// National bank code, if supplied; leading zeroes are significant.
    pub code: Option<String>,
}

impl BankId {
    /// Requires an eight-digit BLZ for Germany; other countries pass unchanged.
    ///
    /// Use only in profiles requiring the German BLZ convention. This does
    /// not check other countries' rules or the general `an` repertoire.
    pub fn validate_german_blz(&self) -> Result<(), Error> {
        if self.country == CountryCode::GERMANY
            && !self
                .code
                .as_deref()
                .is_some_and(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(Error::GermanBlz);
        }
        Ok(())
    }
}

/// A domestic account or custody account at a financial institution.
///
/// The default Serde group orders the number, subaccount, bank country, and
/// national bank code as four element positions. Segment versions with a
/// different layout must supply their own representation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NationalAccount {
    /// Bank-assigned account number, retaining leading zeros.
    pub number: String,
    /// Qualifier for accounts sharing a number, if assigned.
    pub subaccount: Option<String>,
    /// Servicing institution.
    pub bank: BankId,
}

/// An unsigned magnitude denominated in a currency, without quantization.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Amount {
    /// Magnitude in units of the currency.
    pub value: Decimal,
    /// Currency of the amount.
    pub currency: CurrencyCode,
}

/// Defines a bounded identifier under FinTS `an` rules, not ISO validation.
macro_rules! identifier {
    ($(#[$doc:meta])* $name:ident, $max:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(String);

        text_field!($name);

        impl $name {
            /// Borrows the unescaped data element text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                if s.trim_matches(' ') != s {
                    return Err(Error::$name);
                }
                WireText::an_required(s, $max, stringify!($name)).map_err(|_| Error::$name)?;
                Ok(Self(s.to_owned()))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

identifier!(
    /// A FinTS IBAN field (`an ..34`), without ISO or checksum validation.
    Iban, 34
);
impl Iban {
    /// Checks the international shape and MOD 97 checksum, not account existence
    /// or country-specific domestic account rules.
    pub fn has_valid_checksum(&self) -> bool {
        iban_checksum(self.as_str().as_bytes())
    }
}

/// Checks ISO 13616 syntax and checksum without allocating a numeric string.
pub(crate) fn iban_checksum(s: &[u8]) -> bool {
    if !(15..=34).contains(&s.len())
        || !s[..2].iter().all(u8::is_ascii_uppercase)
        || !s[2..4].iter().all(u8::is_ascii_digit)
        || matches!(&s[2..4], b"00" | b"01" | b"99")
    {
        return false;
    }
    let mut r = 0u32;
    for &b in s[4..].iter().chain(&s[..4]) {
        r = match b {
            b'0'..=b'9' => r * 10 + u32::from(b - b'0'),
            b'A'..=b'Z' => r * 100 + 10 + u32::from(b - b'A'),
            _ => return false,
        } % 97;
    }
    r == 1
}

identifier!(
    /// A FinTS BIC field (`an ..11`), without ISO structure validation.
    Bic, 11
);
