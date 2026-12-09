//! Closed account-information codes from the business data dictionary.

use std::{fmt, str::FromStr};

use crate::field::business::Error;

/// Defines the two directions of a dictionary code from one mapping.
macro_rules! domain {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $wire:literal),+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name {
            $(#[doc = concat!("Dictionary code `", $wire, "`.")]
            $variant),+
        }
        impl FromStr for $name {
            type Err = Error;
            fn from_str(s: &str) -> Result<Self, Error> {
                match s { $($wire => Ok(Self::$variant),)+ _ => Err(Error::Invalid(stringify!($name))) }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self { $(Self::$variant => $wire),+ })
            }
        }
    };
}

domain!(
    /// Statement delivery channel; no statement is distinct from an omitted field.
    Delivery { NoStatement = "0", Post = "1", Printer = "2", Branch = "3", Electronic = "4" }
);
domain!(
    /// Frequency at which statements are produced.
    Frequency { Daily = "1", Weekly = "2", Monthly = "3", Quarterly = "4", Semiannual = "5", Annual = "6" }
);
domain!(
    /// Signatory's relationship to the account.
    Role { Holder = "1", Agent = "2", Creditor = "3" }
);
domain!(
    /// Authority in the version-two signatory group. Two category-three signers cannot act together.
    Authority { ReadOnly = "0", Sole = "1", Joint = "2", RestrictedJoint = "3" }
);
domain!(
    /// Period between interest, repayment, or payment dates (WM GD 811).
    Period {
        Monthly = "0", Annual = "1", Semiannual = "2", FourMonths = "3", Quarterly = "4",
        NineMonths = "5", TwoMonths = "6", Biennial = "7", AtMaturity = "8", Unscheduled = "9",
        FiveMonths = "A", SevenMonths = "B", EightMonths = "C", TenMonths = "D", ElevenMonths = "E", FiveYears = "F"
    }
);
domain!(
    /// Day-count convention used for interest calculations.
    InterestMethod {
        Thirty360 = "A", Actual360 = "B", ActualActual = "C", ThirtyActual = "D", Actual365 = "E", Thirty365 = "F", Bilateral = "Z"
    }
);
domain!(
    /// Maturity instruction for a term deposit.
    Reinvestment { PayOut = "1", ExtendTerm = "2", ConvertToNoticeSavings = "3" }
);
