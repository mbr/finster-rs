//! Archived mobile management orders and parameters (PIN/TAN E.2.3).
//! The caller checks account and consent requirements against negotiated BPD.

use sec::Secret;

use super::{SecurityError, groups, read_job, shape, tan::Account, text};
use crate::{field::job::JobParameters, wire::ParsedSegment};

mod encode;

/// Archived segment layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Version {
    /// Original layout.
    V1 = 1,
    /// Extended activation code and contact consent.
    V2 = 2,
}

/// Medium selected for deactivation or deletion.
#[derive(Debug)]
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

/// Position-dependent fields shared by registration and change orders.
#[derive(Debug, Default)]
pub struct Options {
    /// Account to charge for messages.
    pub debit_account: Option<Account>,
    /// Decision on bank contact (version two only).
    pub consent: Option<bool>,
}

/// Requirements specific to mobile connection orders.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Requirements {
    /// Whether an SMS debit account is required.
    pub debit_account_required: bool,
    /// Whether contact consent is supported (present only in version two).
    pub consent_supported: Option<bool>,
}

impl Options {
    /// Checks the conditional presence rules against the associated bank BPD.
    pub fn check_requirements(&self, requirements: Requirements) -> Result<(), SecurityError> {
        if requirements.debit_account_required && self.debit_account.is_none() {
            return Err(SecurityError::Field("SMS debit account required"));
        }
        if requirements.consent_supported == Some(true) && self.consent.is_none() {
            return Err(SecurityError::Field("contact decision required"));
        }
        Ok(())
    }
}

/// Operation-specific parameter group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parameters {
    /// Registration conditions.
    Register(Requirements),
    /// Change conditions.
    Change(Requirements),
    /// No activation-specific fields.
    Activate,
    /// No removal-specific fields.
    Remove,
}

/// Segment body for a single mobile management operation.
#[derive(Debug)]
pub enum Body {
    /// Register a connection.
    Register {
        /// Use the alternative charge arrangement (`HKMTS`).
        alternate: bool,
        /// National phone number.
        phone: Secret<String>,
        /// New medium name.
        name: Secret<String>,
        /// Account and consent.
        options: Options,
    },
    /// Change a connection.
    Change {
        /// Use the alternative charge arrangement (`HKMTB`).
        alternate: bool,
        /// Replacement phone number.
        phone: Option<Secret<String>>,
        /// Current medium name.
        old_name: Secret<String>,
        /// Replacement medium name.
        new_name: Secret<String>,
        /// Account and consent.
        options: Options,
    },
    /// Activate a registered connection.
    Activate {
        /// Medium to activate.
        name: Secret<String>,
        /// Bank-issued activation code.
        code: Secret<String>,
    },
    /// Remove an active or available medium.
    Remove(Target, Action),
    /// Bank parameters referencing the `HKVVB` request.
    Parameters {
        /// Segment number of the `HKVVB` request in the customer message.
        reference: u16,
        /// Common order limits.
        header: JobParameters,
        /// Operation-specific parameters.
        parameters: Parameters,
    },
}

/// Versioned mobile management segment.
#[derive(Debug)]
pub struct Mobile {
    /// Wire layout.
    pub version: Version,
    /// Typed operation.
    pub body: Body,
}

/// Checks the national number repertoire, including the printed separators.
fn phone_valid(value: &str) -> bool {
    value.bytes().any(|b| b.is_ascii_digit())
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b' ' | b'/' | b'(' | b')'))
}

/// Reads a scalar secret, rejecting composite groups.
fn secret(s: &ParsedSegment, g: usize, max: usize) -> Result<Secret<String>, SecurityError> {
    shape(s, g, 1, 1)?;
    text(s, g, 0, max).map(Secret::new)
}

/// Reads a FinTS boolean at the supplied position.
fn flag(s: &ParsedSegment, g: usize, d: usize) -> Result<bool, SecurityError> {
    match text(s, g, d, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("boolean")),
    }
}

impl Version {
    /// Returns the activation code length limit.
    fn code_limit(self) -> usize {
        if self == Self::V1 { 8 } else { 64 }
    }
}

/// Decodes the archived layouts without consulting bank or dialog state.
pub fn decode(s: &ParsedSegment) -> Result<Mobile, SecurityError> {
    let version = match s.version() {
        1 => Version::V1,
        2 => Version::V2,
        _ => return Err(SecurityError::Unsupported),
    };
    let v2 = version == Version::V2;
    let options = |g| -> Result<Options, SecurityError> {
        groups(s, g, g + 1 + usize::from(v2))?;
        let consent = if s.de(g + 1, 0).is_some() {
            shape(s, g + 1, 1, 1)?;
            Some(flag(s, g + 1, 0)?)
        } else {
            None
        };
        Ok(Options {
            debit_account: Account::decode(s, g)?,
            consent,
        })
    };
    let phone = || {
        let p = secret(s, 0, 35)?;
        if !phone_valid(p.reveal()) {
            return Err(SecurityError::Field("phone"));
        }
        Ok(p)
    };
    let requirements = || -> Result<Requirements, SecurityError> {
        groups(s, 4, 4)?;
        let count = 1 + usize::from(v2);
        shape(s, 3, count, count)?;
        Ok(Requirements {
            debit_account_required: flag(s, 3, 0)?,
            consent_supported: if v2 { Some(flag(s, 3, 1)?) } else { None },
        })
    };
    let body = match s.seg_type() {
        "HKMTR" | "HKMTS" => Body::Register {
            alternate: s.seg_type() == "HKMTS",
            phone: phone()?,
            name: secret(s, 1, 32)?,
            options: options(2)?,
        },
        "HKMTA" | "HKMTB" => Body::Change {
            alternate: s.seg_type() == "HKMTB",
            phone: if s.de(0, 0).is_some() {
                Some(phone()?)
            } else {
                None
            },
            old_name: secret(s, 1, 32)?,
            new_name: secret(s, 2, 32)?,
            options: options(3)?,
        },
        "HKMTF" => {
            groups(s, 2, 2)?;
            Body::Activate {
                name: secret(s, 0, 32)?,
                code: secret(s, 1, version.code_limit())?,
            }
        }
        "HKTML" if !v2 => {
            groups(s, 4, 4)?;
            shape(s, 0, 1, 1)?;
            shape(s, 3, 1, 1)?;
            let target = match text(s, 0, 0, 1)?.as_str() {
                "L" if s.de(2, 0).is_none() => Target::List(secret(s, 1, 20)?),
                "G" if s.de(1, 0).is_none() && s.de(2, 0).is_none() => Target::Generator,
                "M" if s.de(1, 0).is_none() => Target::Mobile(secret(s, 2, 32)?),
                _ => return Err(SecurityError::Field("medium selection")),
            };
            let action = match text(s, 3, 0, 1)?.as_str() {
                "D" => Action::Deactivate,
                "L" => Action::Delete,
                _ => return Err(SecurityError::Field("action")),
            };
            Body::Remove(target, action)
        }
        kind => {
            let parameters = match kind {
                "HIMTRS" => Parameters::Register(requirements()?),
                "HIMTAS" => Parameters::Change(requirements()?),
                "HIMTFS" => {
                    groups(s, 3, 3)?;
                    Parameters::Activate
                }
                "HITMLS" if !v2 => {
                    groups(s, 3, 3)?;
                    Parameters::Remove
                }
                _ => return Err(SecurityError::Unsupported),
            };
            Body::Parameters {
                reference: s
                    .reference()
                    .ok_or(SecurityError::Field("HKVVB reference"))?,
                header: read_job(s)?,
                parameters,
            }
        }
    };
    if s.reference().is_some() && !matches!(body, Body::Parameters { .. }) {
        return Err(SecurityError::Field("order reference"));
    }
    Ok(Mobile { version, body })
}
