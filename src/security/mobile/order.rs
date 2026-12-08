//! Customer orders to register, activate, change or remove a TAN medium.

use sec::Secret;

use super::{flag, parameters::Requirements, yes_no};
use crate::{
    security::{SecurityError, groups, shape, tan::Account, text},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WireText, WriteError},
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
    fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        match scalar(s, 0, 1)?.as_str() {
            "M" => Ok(Self::Mobile),
            "B" => Ok(Self::Bilateral),
            _ => Err(SecurityError::Field("medium class")),
        }
    }
    /// Returns the single-byte class code.
    fn code(self) -> &'static [u8] {
        match self {
            Self::Mobile => b"M",
            Self::Bilateral => b"B",
        }
    }
}

/// Information supplied for a new or changed connection.
#[derive(Debug)]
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
    fn decode(s: &ParsedSegment, name: usize) -> Result<Self, SecurityError> {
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
    fn write(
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
#[derive(Debug)]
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

/// A customer order in C.3.4.
#[derive(Debug)]
pub enum Order {
    /// Register a connection, optionally under the alternate SMS billing ID.
    Register {
        /// Select `HKMTS` rather than `HKMTR`.
        alternate: bool,
        /// Registration details.
        connection: Connection,
    },
    /// Change the connection identified by the old name.
    Change {
        /// Select `HKMTB` rather than `HKMTA`.
        alternate: bool,
        /// Name of the existing connection.
        old: Secret<String>,
        /// Replacement details.
        connection: Connection,
    },
    /// Activate a previously registered medium.
    Activate {
        /// Class of medium to activate.
        class: Class,
        /// Registered medium name.
        name: Secret<String>,
        /// Activation code supplied by the bank.
        code: Secret<String>,
    },
    /// Deactivate or delete a medium.
    Remove(Target, Action),
}

impl Order {
    /// Reads only the explicit customer identifiers and versions in C.3.4.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        let order = match (s.seg_type(), s.version()) {
            (kind @ ("HKMTR" | "HKMTS"), 3) => Self::Register {
                alternate: kind == "HKMTS",
                connection: Connection::decode(s, 2)?,
            },
            (kind @ ("HKMTA" | "HKMTB"), 3) => Self::Change {
                alternate: kind == "HKMTB",
                connection: Connection::decode(s, 3)?,
                old: Secret::new(scalar(s, 2, 32)?),
            },
            ("HKMTF", 3) => {
                groups(s, 3, 3)?;
                Self::Activate {
                    class: Class::decode(s)?,
                    name: Secret::new(scalar(s, 1, 32)?),
                    code: Secret::new(scalar(s, 2, 64)?),
                }
            }
            ("HKTML", 2) => {
                groups(s, 4, 4)?;
                let target = match (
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
                };
                let action = match scalar(s, 3, 1)?.as_str() {
                    "D" => Action::Deactivate,
                    "L" => Action::Delete,
                    _ => return Err(SecurityError::Field("medium action")),
                };
                Self::Remove(target, action)
            }
            _ => return Err(SecurityError::Unsupported),
        };
        if s.reference().is_some() {
            return Err(SecurityError::Field("customer reference"));
        }
        Ok(order)
    }
    /// Appends a complete customer order, rolling back on invalid input.
    pub(super) fn write(
        &self,
        out: &mut MessageWriter<'_>,
        number: u16,
    ) -> Result<(), SecurityError> {
        let (kind, version) = match self {
            Self::Register { alternate, .. } => (if *alternate { "HKMTS" } else { "HKMTR" }, 3),
            Self::Change { alternate, .. } => (if *alternate { "HKMTB" } else { "HKMTA" }, 3),
            Self::Activate { .. } => ("HKMTF", 3),
            Self::Remove(..) => ("HKTML", 2),
        };
        out.append_segment(kind, number, version, |s| match self {
            Self::Register { connection, .. } => connection.write(s, None),
            Self::Change {
                old, connection, ..
            } => connection.write(s, Some(old)),
            Self::Activate { class, name, code } => {
                s.deg().de(class.code());
                field(s, Some(name), 32)?;
                field(s, Some(code), 64)
            }
            Self::Remove(target, action) => {
                let (class, list, name) = match target {
                    Target::All => (b"A".as_slice(), None, None),
                    Target::List(l) => (b"L".as_slice(), Some(l), None),
                    Target::Generator => (b"G".as_slice(), None, None),
                    Target::Secoder => (b"S".as_slice(), None, None),
                    Target::Named(c, n) => (c.code(), None, Some(n)),
                };
                s.deg().de(class);
                field(s, list, 20)?;
                field(s, name, 32)?;
                s.deg().de(match action {
                    Action::Deactivate => b"D".as_slice(),
                    Action::Delete => b"L".as_slice(),
                });
                Ok(())
            }
        })?;
        Ok(())
    }
}

/// Reads a required scalar group.
fn scalar(s: &ParsedSegment, g: usize, max: usize) -> Result<String, SecurityError> {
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
fn check_phone(class: Class, value: Option<&Secret<String>>) -> Result<(), WriteError> {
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
fn field(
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
