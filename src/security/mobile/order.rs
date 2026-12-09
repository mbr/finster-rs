//! Customer orders to register, activate, change or remove a TAN medium.

use sec::Secret;

use super::{flag, parameters::Requirements, yes_no};
use crate::{
    security::{SecurityError, groups, shape, tan::Account, text},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Medium classes for mobile connection orders.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    /// A mobileTAN connection.
    Mobile,
    /// A bilaterally agreed method.
    Bilateral,
}

impl Class {
    /// Reads the restricted v4 class used in connection orders.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        match scalar(s, 0, 1)?.as_str() {
            "M" => Ok(Self::Mobile),
            "B" => Ok(Self::Bilateral),
            _ => Err(SecurityError::Field("medium class")),
        }
    }
    /// Returns the single-byte class code.
    pub(super) fn code(self) -> &'static [u8] {
        match self {
            Self::Mobile => b"M",
            Self::Bilateral => b"B",
        }
    }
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
    /// Reads the common fields, skipping the old name in change orders.
    pub(super) fn decode(s: &ParsedSegment, name: usize) -> Result<Self, SecurityError> {
        groups(s, name + 1, name + 3)?;
        let class = Class::decode(s)?;
        let phone = optional(s, 1, 35)?;
        check_phone(class, phone.as_ref()).map_err(|_| SecurityError::Field("phone"))?;
        let account = Account::decode(s, name + 1)?.map(Box::new);
        let contact = if s.deg(name + 2).is_some() {
            shape(s, name + 2, 1, 1)?;
            Some(flag(s, name + 2, 0)?)
        } else {
            None
        };
        Ok(Self {
            class,
            phone,
            name: Secret::new(scalar(s, name, 32)?),
            account,
            contact,
        })
    }
    /// Writes a connection in registration order or with an inserted old name.
    pub(super) fn write(
        &self,
        s: &mut SegmentWriter<'_>,
        old: Option<&Secret<String>>,
    ) -> Result<(), WriteError> {
        check_phone(self.class, self.phone.as_ref())?;
        s.deg().de(self.class.code());
        field(s, self.phone.as_ref(), 35)?;
        if let Some(old) = old {
            field(s, Some(old), 32)?;
        }
        field(s, Some(&self.name), 32)?;
        if let Some(account) = &self.account {
            account
                .write(s)
                .map_err(|_| WriteError::InvalidField("SMS account"))?;
        } else if self.contact.is_some() {
            s.deg();
        }
        if let Some(contact) = self.contact {
            s.deg().de(yes_no(contact));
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

impl Target {
    /// Reads the class and its matching identifier.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        Ok(
            match (
                scalar(s, 0, 1)?.as_str(),
                optional(s, 1, 20)?,
                optional(s, 2, 32)?,
            ) {
                ("A", None, None) => Target::All,
                ("G", None, None) => Target::Generator,
                ("S", None, None) => Target::Secoder,
                ("L", Some(list), None) => Target::List(list),
                ("M", None, Some(name)) => Target::Named(Class::Mobile, name),
                ("B", None, Some(name)) => Target::Named(Class::Bilateral, name),
                _ => return Err(SecurityError::Field("medium target")),
            },
        )
    }
    /// Emits the target class and its positional identifier fields.
    pub(super) fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        let (class, list, name) = match self {
            Target::All => (b"A".as_slice(), None, None),
            Target::List(l) => (b"L".as_slice(), Some(l), None),
            Target::Generator => (b"G".as_slice(), None, None),
            Target::Secoder => (b"S".as_slice(), None, None),
            Target::Named(c, n) => (c.code(), None, Some(n)),
        };
        s.deg().de(class);
        field(s, list, 20)?;
        field(s, name, 32)
    }
}

/// Reads a required scalar group.
pub(super) fn scalar(s: &ParsedSegment, g: usize, max: usize) -> Result<String, SecurityError> {
    shape(s, g, 1, 1)?;
    text(s, g, 0, max)
}

/// Reads either an empty placeholder group or one required text element.
fn optional(
    s: &ParsedSegment,
    g: usize,
    max: usize,
) -> Result<Option<Secret<String>>, SecurityError> {
    if s.deg(g).is_some_and(|v| v.0.is_empty()) {
        Ok(None)
    } else {
        scalar(s, g, max).map(Secret::new).map(Some)
    }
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

/// Writes a secret text scalar or its empty positional placeholder.
pub(super) fn field(
    s: &mut SegmentWriter<'_>,
    value: Option<&Secret<String>>,
    max: usize,
) -> Result<(), WriteError> {
    let mut g = s.deg();
    if let Some(v) = value {
        g.de(WireText::an_required(v.reveal(), max, "mobile text")?);
    }
    Ok(())
}
