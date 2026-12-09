//! Customer orders to register, activate, change or remove a TAN medium.

use sec::Secret;

use super::parameters::Requirements;
use crate::{
    field::security::{SecurityError, tan::Account},
    wire::writer::WriteError,
};

/// Medium classes for mobile connection orders.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    /// A mobileTAN connection.
    Mobile,
    /// A bilaterally agreed method.
    Bilateral,
}

/// Information supplied for a new or changed connection.
#[derive(Debug, Eq, PartialEq)]
pub struct Connection {
    /// Class of the connection.
    pub class: Class,
    /// National phone number, required for mobileTAN.
    pub phone: Option<Secret<String>>,
    /// Desired medium name (the new name when changing a connection).
    pub name: Secret<String>,
    /// Account to debit for SMS charges.
    pub account: Option<Box<Account>>,
    /// Decision on being contacted by the bank.
    pub contact: Option<bool>,
}

impl Connection {
    /// Checks the two requirements whose applicability depends on bank parameters.
    pub fn check_requirements(&self, requirements: Requirements) -> Result<(), SecurityError> {
        if requirements.debit_account_required && self.account.is_none() {
            return Err(SecurityError::Field("SMS account required"));
        }
        if requirements.contact_consent_supported && self.contact.is_none() {
            return Err(SecurityError::Field("contact decision required"));
        }
        Ok(())
    }
}

/// Identifies a medium with exactly the fields required by its class.
#[derive(Debug, Eq, PartialEq)]
pub enum Target {
    /// All media.
    All,
    /// A TAN list identified by its number.
    List(Secret<String>),
    /// The active generator/card combination.
    Generator,
    /// A mobile or bilateral medium identified by its agreed name.
    Named(Class, Secret<String>),
    /// A Secoder medium.
    Secoder,
}

/// Requested state change for an existing medium.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Return the medium to available status.
    Deactivate,
    /// Remove the medium from inventory.
    Delete,
}

/// Checks the phone digits, allowing the national notation illustrated in C.3.4.
pub(super) fn check_phone(class: Class, value: Option<&Secret<String>>) -> Result<(), WriteError> {
    let valid = match value {
        None => class == Class::Bilateral,
        Some(phone) => {
            let digits = phone.reveal().as_bytes();
            digits.iter().any(u8::is_ascii_digit)
                && digits
                    .iter()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'/' | b'(' | b')' | b' '))
        }
    };
    if valid {
        Ok(())
    } else {
        Err(WriteError::InvalidField("phone"))
    }
}
