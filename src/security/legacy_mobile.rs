//! Archived mobile management orders and parameters (PIN/TAN E.2.3).
//! The caller checks account and consent requirements against negotiated BPD.

use sec::Secret;

use super::{SecurityError, groups, read_job, shape, tan::Account, text};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
};

mod encode;
mod representation;
use ::serde::Deserialize;

use crate::serde::value::Body;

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

    /// Reads the optional trailing account.
    fn read(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        groups(s, g, g + 1)?;
        Ok(Self {
            debit_account: Account::decode(s, g)?,
        })
    }

    /// Writes the optional trailing account.
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        write_account(s, &self.debit_account, false)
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

    /// Reads position-dependent options after mandatory fields.
    fn read(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        groups(s, g, g + 2)?;
        let consent = if s.de(g + 1, 0).is_some() {
            shape(s, g + 1, 1, 1)?;
            Some(flag(s, g + 1, 0)?)
        } else {
            None
        };
        Ok(Self {
            debit_account: Account::decode(s, g)?,
            consent,
        })
    }

    /// Writes only the groups needed to preserve field positions.
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        write_account(s, &self.debit_account, self.consent.is_some())?;
        if let Some(value) = self.consent {
            s.deg().de(encode::flag(value));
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

/// Writes the account or a positional placeholder.
fn write_account(
    s: &mut SegmentWriter<'_>,
    account: &Option<Account>,
    placeholder: bool,
) -> Result<(), WriteError> {
    if let Some(a) = account {
        a.write(s).map_err(|_| WriteError::InvalidField("kti"))?;
    } else if placeholder {
        s.deg();
    }
    Ok(())
}

/// Checks the national number repertoire, including the printed separators.
fn phone_valid(value: &str) -> bool {
    value.bytes().any(|b| b.is_ascii_digit())
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b' ' | b'/' | b'(' | b')'))
}

/// Reads the phone number at the start of an order.
fn phone(s: &ParsedSegment) -> Result<Secret<String>, SecurityError> {
    let value = secret(s, 0, 35)?;
    if !phone_valid(value.reveal()) {
        return Err(SecurityError::Field("phone"));
    }
    Ok(value)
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

/// Binds a typed body codec to its exact header.
macro_rules! codec {
    ($name:ident, $id:literal, $v:literal, $bpd:literal, |$s:ident| $read:block, |$this:ident, $out:ident| $write:block) => {
        impl SegmentPayload for $name {
            type DecodeError = SecurityError;
            const TYPE: &'static str = $id;
            const VERSION: u16 = $v;

            fn decode_body($s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                if $s.reference().is_some() != $bpd {
                    let field = if $bpd { "HKVVB reference" } else { "order reference" };
                    return Err(SecurityError::Field(field));
                }
                $read
            }

            fn write(&$this, $out: &mut SegmentWriter<'_>) -> Result<(), WriteError> $write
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
        codec!(
            $name,
            $id,
            $v,
            false,
            |s| {
                Ok(Self {
                    phone: phone(s)?,
                    name: secret(s, 1, 32)?,
                    options: $options::read(s, 2)?,
                })
            },
            |self, s| {
                encode::phone(s, &self.phone)?;
                encode::field(s, &self.name, 32)?;
                self.options.write(s)
            }
        );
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
        codec!(
            $name,
            $id,
            $v,
            false,
            |s| {
                Ok(Self {
                    phone: s.de(0, 0).map(|_| phone(s)).transpose()?,
                    old_name: secret(s, 1, 32)?,
                    new_name: secret(s, 2, 32)?,
                    options: $options::read(s, 3)?,
                })
            },
            |self, s| {
                if let Some(p) = &self.phone {
                    encode::phone(s, p)?;
                } else {
                    s.deg();
                }
                encode::field(s, &self.old_name, 32)?;
                encode::field(s, &self.new_name, 32)?;
                self.options.write(s)
            }
        );
    };
}
change!(Hkmta1, "HKMTA", 1, Options1);
change!(Hkmta2, "HKMTA", 2, Options2);
change!(Hkmtb1, "HKMTB", 1, Options1);
change!(Hkmtb2, "HKMTB", 2, Options2);

/// Defines an activation order with its code length limit.
macro_rules! activate {
    ($name:ident, $v:literal, $limit:literal, $adapter:literal) => {
        /// Activates a registered mobile connection.
        #[derive(Debug, Deserialize, Eq, PartialEq, ::serde::Serialize)]
        pub struct $name {
            /// Medium to activate.
            #[serde(with = "representation::Field::<32>")]
            pub name: Secret<String>,
            /// Bank-issued activation code.
            #[serde(with = $adapter)]
            pub code: Secret<String>,
        }
        codec!(
            $name,
            "HKMTF",
            $v,
            false,
            |s| {
                groups(s, 2, 2)?;
                Ok(Self {
                    name: secret(s, 0, 32)?,
                    code: secret(s, 1, $limit)?,
                })
            },
            |self, s| {
                encode::field(s, &self.name, 32)?;
                encode::field(s, &self.code, $limit)
            }
        );
    };
}
activate!(Hkmtf1, 1, 8, "representation::Field::<8>");
activate!(Hkmtf2, 2, 64, "representation::Field::<64>");

/// Removes an active or available medium.
#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hktml1 {
    /// Selected medium.
    pub target: Target,
    /// Requested disposition.
    pub action: Action,
}
codec!(
    Hktml1,
    "HKTML",
    1,
    false,
    |s| {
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
        Ok(Self { target, action })
    },
    |self, s| { encode::removal(s, &self.target, self.action) }
);

/// Defines bank parameters with a fixed set of boolean requirements.
macro_rules! parameters {
    ($name:ident, $id:literal, $v:literal $(, $index:literal => $field:ident: $doc:literal)*) => {
        #[doc = concat!("Bank parameters for `", $id, "`.")]
        #[derive(Debug, Deserialize, Eq, PartialEq)]
        #[serde(try_from = "Body")]
        pub struct $name {
            /// Common order limits.
            pub header: JobParameters,
            $(#[doc = $doc] pub $field: bool,)*
        }
        representation::parameter_body!($name $(, $index => $field)*);
        codec!($name, $id, $v, true, |s| {
            let indices: &[usize] = &[$($index),*];
            let count = indices.len();
            let groups_required = if count == 0 { 3 } else { 4 };
            groups(s, groups_required, groups_required)?;
            if count > 0 {
                shape(s, 3, count, count)?;
            }
            Ok(Self {
                header: read_job(s)?,
                $($field: flag(s, 3, $index)?,)*
            })
        }, |self, s| {
            self.header.write(s);
            let flags: &[bool] = &[$(self.$field),*];
            if !flags.is_empty() {
                let mut group = s.deg();
                for &value in flags {
                    group.de(encode::flag(value));
                }
            }
            Ok(())
        });
    };
}
parameters!(Himtrs1, "HIMTRS", 1, 0 => debit_account_required: "Whether an SMS debit account is required.");
parameters!(Himtrs2, "HIMTRS", 2, 0 => debit_account_required: "Whether an SMS debit account is required.", 1 => consent_supported: "Whether contact consent is supported.");
parameters!(Himtas1, "HIMTAS", 1, 0 => debit_account_required: "Whether an SMS debit account is required.");
parameters!(Himtas2, "HIMTAS", 2, 0 => debit_account_required: "Whether an SMS debit account is required.", 1 => consent_supported: "Whether contact consent is supported.");
parameters!(Himtfs1, "HIMTFS", 1);
parameters!(Himtfs2, "HIMTFS", 2);
parameters!(Hitmls1, "HITMLS", 1);
