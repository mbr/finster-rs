//! Archived mobile management orders and parameters (PIN/TAN E.2.3).
//! The caller checks account and consent requirements against negotiated BPD.

use ::serde::{Deserialize, Serialize};
use sec::Secret;

use super::{SecurityError, tan::Account};
use crate::{field::job::JobParameters, segments::SegmentPayload, serde::value::Body};

mod representation;

/// Medium selected for deactivation or deletion.
#[derive(Debug, Eq, PartialEq)]
pub enum Target {
    /// List identified by its number.
    List(Secret<String>),
    /// Active card and generator combination.
    Generator,
    /// Mobile phone identified by its medium name.
    Mobile(Secret<String>),
}

/// Disposition of a selected medium.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Retain the medium as available.
    Deactivate,
    /// Delete the medium.
    Delete,
}

/// Original mobile connection options.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Options1 {
    /// Account to charge for messages.
    pub debit_account: Option<Account>,
}

/// Mobile connection options with a contact decision.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Options2 {
    /// Account to charge for messages.
    pub debit_account: Option<Account>,
    /// Decision on bank contact.
    pub consent: Option<bool>,
}

impl Options1 {
    /// Checks the bank's debit account requirement.
    pub fn check_requirements(&self, debit_account_required: bool) -> Result<(), SecurityError> {
        check_account(&self.debit_account, debit_account_required)
    }
}

impl Options2 {
    /// Checks the bank's account and contact decision requirements.
    pub fn check_requirements(
        &self,
        debit_account_required: bool,
        consent_supported: bool,
    ) -> Result<(), SecurityError> {
        check_account(&self.debit_account, debit_account_required)?;
        if consent_supported && self.consent.is_none() {
            return Err(SecurityError::Field("contact decision required"));
        }
        Ok(())
    }
}

/// Checks whether a required account was supplied.
fn check_account(account: &Option<Account>, required: bool) -> Result<(), SecurityError> {
    if required && account.is_none() {
        Err(SecurityError::Field("SMS debit account required"))
    } else {
        Ok(())
    }
}

/// Checks the national number repertoire, including the printed separators.
fn phone_valid(value: &str) -> bool {
    value.bytes().any(|b| b.is_ascii_digit())
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b' ' | b'/' | b'(' | b')'))
}

/// Associates a mobile payload with its wire identifier and version.
macro_rules! layout {
    ($name:ident, $id:literal, $v:literal) => {
        impl SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $v;
        }
    };
}

/// Defines a registration order with layout-specific options.
macro_rules! register {
    ($name:ident, $id:literal, $v:literal, $options:ident) => {
        #[doc = concat!("Registers a mobile connection (", $id, ").")]
        #[derive(Debug, Deserialize, Eq, PartialEq)]
        #[serde(try_from = "Body")]
        pub struct $name {
            /// National phone number.
            pub phone: Secret<String>,
            /// New medium name.
            pub name: Secret<String>,
            /// Optional connection settings.
            pub options: $options,
        }
        representation::connection!($name, $options, phone: Phone, name: Name);
        layout!($name, $id, $v);
    };
}
register!(Hkmtr1, "HKMTR", 1, Options1);
register!(Hkmtr2, "HKMTR", 2, Options2);
register!(Hkmts1, "HKMTS", 1, Options1);
register!(Hkmts2, "HKMTS", 2, Options2);

/// Defines a change order with layout-specific options.
macro_rules! change {
    ($name:ident, $id:literal, $v:literal, $options:ident) => {
        #[doc = concat!("Changes a registered mobile connection (", $id, ").")]
        #[derive(Debug, Deserialize, Eq, PartialEq)]
        #[serde(try_from = "Body")]
        pub struct $name {
            /// Replacement national phone number.
            pub phone: Option<Secret<String>>,
            /// Current medium name.
            pub old_name: Secret<String>,
            /// Replacement medium name.
            pub new_name: Secret<String>,
            /// Optional connection settings.
            pub options: $options,
        }
        representation::connection!($name, $options, phone: OptionalPhone, old_name: Name, new_name: Name);
        layout!($name, $id, $v);
    };
}
change!(Hkmta1, "HKMTA", 1, Options1);
change!(Hkmta2, "HKMTA", 2, Options2);
change!(Hkmtb1, "HKMTB", 1, Options1);
change!(Hkmtb2, "HKMTB", 2, Options2);

/// Defines an activation order with its code length limit.
macro_rules! activate {
    ($name:ident, $v:literal, $adapter:literal) => {
        /// Activates a registered mobile connection.
        #[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub struct $name {
            /// Medium to activate.
            #[serde(with = "representation::Field::<32>")]
            pub name: Secret<String>,
            /// Bank-issued activation code.
            #[serde(with = $adapter)]
            pub code: Secret<String>,
        }
        layout!($name, "HKMTF", $v);
    };
}
activate!(Hkmtf1, 1, "representation::Field::<8>");
activate!(Hkmtf2, 2, "representation::Field::<64>");

/// Removes an active or available medium.
#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hktml1 {
    /// Selected medium.
    pub target: Target,
    /// Requested disposition.
    pub action: Action,
}
layout!(Hktml1, "HKTML", 1);

/// Defines bank parameters with a fixed set of boolean requirements.
macro_rules! parameters {
    ($name:ident, $id:literal, $v:literal $(, $field:ident: $doc:literal)*) => {
        #[doc = concat!("Bank parameters for `", $id, "`.")]
        #[derive(Debug, Deserialize, Eq, PartialEq)]
        #[serde(try_from = "Body")]
        pub struct $name {
            /// Common order limits.
            pub header: JobParameters,
            $(#[doc = $doc] pub $field: bool,)*
        }
        representation::parameter_body!($name $(, $field)*);
        layout!($name, $id, $v);
    };
}
parameters!(Himtrs1, "HIMTRS", 1, debit_account_required: "Whether an SMS debit account is required.");
parameters!(Himtrs2, "HIMTRS", 2, debit_account_required: "Whether an SMS debit account is required.", consent_supported: "Whether contact consent is supported.");
parameters!(Himtas1, "HIMTAS", 1, debit_account_required: "Whether an SMS debit account is required.");
parameters!(Himtas2, "HIMTAS", 2, debit_account_required: "Whether an SMS debit account is required.", consent_supported: "Whether contact consent is supported.");
parameters!(Himtfs1, "HIMTFS", 1);
parameters!(Himtfs2, "HIMTFS", 2);
parameters!(Hitmls1, "HITMLS", 1);
