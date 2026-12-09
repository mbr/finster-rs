//! Closed code domains in the business data dictionary.

use std::{fmt, str::FromStr};

use super::Error;

/// Defines the correspondence between a dictionary variant and its wire code.
macro_rules! domain {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $code:literal),+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub enum $name {
            $(#[doc = concat!("Corresponds to wire code `", $code, "`.")]
            $variant),+
        }

        impl $name {
            /// Returns the FinTS dictionary spelling.
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $code),+ }
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(s: &str) -> Result<Self, Error> {
                match s {
                    $($code => Ok(Self::$variant),)+
                    _ => Err(Error("unknown dictionary code")),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

domain!(
    /// Method of cancelling a SEPA order (`SEPA-C-Code`).
    SepaCancellation { Reversal = "1", Revocation = "2", Delete = "3", Recall = "4" }
);
domain!(
    /// Format of an electronic account statement (`Kontoauszugsformat`).
    StatementFormat { Mt940 = "1", Iso8583 = "2", PrintReady = "3" }
);
domain!(
    /// Period in which a recurrence interval is expressed (`Zeiteinheit`).
    ScheduleUnit { Month = "M", Week = "W" }
);
domain!(
    /// Disposition of a maturing term deposit (`Wiederanlagekennzeichen`).
    MaturityInstruction { PayOut = "1", Renew = "2", ConvertToThreeMonthNoticeSavings = "3" }
);
domain!(
    /// Acknowledgement status of an account statement (`Quittierung`).
    ReceiptStatus { NotRequired = "0", Acknowledged = "1", Outstanding = "2" }
);
domain!(
    /// Outcome of a customer confirmation (`Ergebnis Kundeninteraktion`).
    CustomerDecision { Accepted = "1", Rejected = "2", Cancelled = "3" }
);
domain!(
    /// Grounds for objecting to a direct debit (`Rückgabegrund`).
    DirectDebitReturnReason { NoMandate = "MD01", DisputedAuthorizedDebit = "MD06" }
);
domain!(
    /// Registered third-party provider role (`TPP-Rolle`).
    ThirdPartyRole {
        PaymentInitiation = "1", AccountInformation = "2", CardIssuing = "3", Bilateral = "9"
    }
);
