//! Payment files awaiting authorization (Messages C, pp. 570-571).
//!
//! The signature and file layouts come from Messages D, pp. 662-663 and
//! 710-711. Nested `btg`, `kik`, `kti` and `tsp` use Messages B and the
//! Formals field formats. File content and the referenced order are external
//! to this segment; the account cannot be matched to the debtor here.
//!
//! The file-information table lists format 0, but neither the format dictionary
//! nor the account allocation rules define it. Only formats 1 and 2 are usable.
//! Formals H.1.2 fixes signature positions; a shorter missing-signature group
//! must never be recognized by shape in a present-signature slot.

mod payload;

use jiff::civil::Date;

use crate::field::{
    Amount, BankId,
    business::{
        Error,
        sal::{Account, Timestamp},
    },
};

/// Defines the closed wire vocabulary of a file or signature attribute.
macro_rules! codes {
    ($(#[$meta:meta])* $name:ident { $($(#[$attr:meta])* $variant:ident = $code:literal),+ }) => {
        $(#[$meta])* #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name { $($(#[$attr])* $variant),+ }
        impl $name {
            /// Selects the documented code.
            fn parse(s: &str) -> Result<Self, Error> {
                match s { $($code => Ok(Self::$variant),)+ _ => Err(Error::Invalid(stringify!($name))) }
            }
            /// Returns the wire representation.
            fn code(self) -> &'static str { match self { $(Self::$variant => $code),+ } }
        }
    };
}
codes! {
    /// Payment file format.
    Format {
        /// Foreign payment file.
        Dtazv = "1",
        /// SEPA payment file.
        Sepa = "2"
    }
}
impl Format {
    /// Checks that the account supplies the identifiers used by this format.
    fn accepts(self, account: &Account) -> bool {
        match self {
            Self::Dtazv => account.national().is_some(),
            Self::Sepa => account.international().is_some(),
        }
    }
}

codes! {
    /// Payment direction.
    Direction {
        /// Credit transfer.
        Credit = "G",
        /// Direct debit.
        Debit = "L"
    }
}
codes! {
    /// Instruction already signed.
    Signed {
        /// Release the file.
        Release = "1",
        /// Delete the file.
        Delete = "2"
    }
}
codes! {
    /// Outstanding signature authority.
    Outstanding {
        /// Delete the file.
        Delete = "2",
        /// Release or delete the file.
        Either = "3"
    }
}

/// File information, dictionary version 3.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileInfo {
    /// Source file format.
    pub format: Format,
    /// Control sum over the file.
    pub total: Amount,
    /// Direction of the payments.
    pub direction: Direction,
    /// Number of payment records.
    pub payment_count: Option<u32>,
    /// Original execution date.
    pub execution: Option<Date>,
    /// Submitting party.
    pub submitter: Option<String>,
    /// File creation timestamp.
    pub created: Option<Timestamp>,
    /// Physical file identifier (`txt`).
    pub file_id: Option<String>,
    /// Bank-supplied hash display bytes (not a decoded digest).
    pub hash: Option<Vec<u8>>,
    /// Changed execution date.
    pub new_execution: Option<Date>,
    /// Supplementary information (`an` in this layout).
    pub additional: Option<String>,
}

/// Signing party at a particular institution.
#[derive(Clone, Eq, PartialEq)]
pub struct Signer {
    /// Institution at which the party signs.
    pub bank: BankId,
    /// Bank-assigned user identifier.
    pub user: Option<String>,
    /// Signer's name.
    pub name: Option<String>,
}

redacted_debug!(Signer, bank);

/// Signature already attached to the file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Present {
    /// Signing party.
    pub signer: Signer,
    /// Signed instruction.
    pub action: Signed,
    /// Time of signature.
    pub signed_at: Timestamp,
}

/// Signature still needed for the file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Missing {
    /// Party authorized to sign.
    pub signer: Signer,
    /// Permitted instruction, if specified.
    pub action: Option<Outstanding>,
}
