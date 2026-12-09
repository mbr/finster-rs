//! Archived mobile management orders and parameters (PIN/TAN E.2.3).
//! The caller checks account and consent requirements against negotiated BPD.

use sec::Secret;

use super::{SecurityError, tan::Account};

pub(crate) mod representation;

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
