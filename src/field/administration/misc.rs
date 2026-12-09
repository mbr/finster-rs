//! Dialog administration and communication access (Formals C.3, C.4, C.8, I.5).

mod codec;

use crate::{
    field::BankId,
    segments::{
        hi::{Hikim2, Hikom4},
        hk::{Hkend1, Hkidn2, Hkkom4, Hkvvb3},
    },
    wire::writer::{WireText, WriteError},
};

/// Communication access with the service-dependent fields from Formals F.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Access {
    /// Legacy service still defined in version 2 of the parameter group.
    TOnline {
        /// Dial-in address.
        address: String,
        /// Additional address component.
        suffix: String,
    },
    /// TCP/IP access with a transport filter.
    Tcp {
        /// Host address.
        address: String,
        /// Filter identifier, `MIM` or `UUE`.
        filter: String,
        /// Negotiated filter version.
        version: Option<u16>,
    },
    /// HTTPS service address.
    Https(String),
}

/// Validates the synchronization mode without changing its numeric wire type.
pub(crate) mod sync_mode {
    use ::serde::{Deserialize, Deserializer, Serializer, de, ser};

    use crate::wire::writer::WriteError;

    /// Checks the synchronization mode domain.
    fn validate(mode: u16) -> Result<(), WriteError> {
        if mode > 2 {
            return Err(WriteError::InvalidField("synchronization mode"));
        }
        Ok(())
    }

    /// Writes a checked mode as an unsigned number.
    pub(crate) fn serialize<S: Serializer>(mode: &u16, serializer: S) -> Result<S::Ok, S::Error> {
        validate(*mode).map_err(ser::Error::custom)?;
        serializer.serialize_u16(*mode)
    }

    /// Reads an unsigned number and checks its synchronization domain.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
        let mode = u16::deserialize(deserializer)?;
        validate(mode).map_err(de::Error::custom)?;
        Ok(mode)
    }
}

/// Validates a required Latin-1 field in its on-wire (already trimmed) form.
fn text(value: &str, max: usize, multiline: bool) -> Result<(), WriteError> {
    if value.is_empty()
        || value.chars().count() > max
        || (!multiline && value.trim_matches(' ') != value)
    {
        return Err(WriteError::InvalidField("text length or padding"));
    }
    if multiline {
        WireText::txt_untrimmed(value)?;
    } else {
        WireText::an(value)?;
    }
    Ok(())
}

/// Checks the country-specific code and the domestic BLZ convention.
fn validate_bank(bank: &BankId) -> Result<(), WriteError> {
    bank.validate_german_blz()
        .map_err(|_| WriteError::InvalidField("BLZ"))?;
    if let Some(code) = &bank.code {
        text(code, 30, false)?;
    }
    Ok(())
}

impl Hkidn2 {
    /// Checks identification fields in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        validate_bank(&self.bank)?;
        text(&self.customer, 30, false)?;
        text(&self.system, 30, false)?;
        Ok(())
    }
}

impl Hkvvb3 {
    /// Checks preparation fields in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        if self.bpd > 999 || self.upd > 999 || self.language > 3 {
            return Err(WriteError::InvalidField("processing preparation"));
        }
        text(&self.product, 25, false)?;
        text(&self.version, 5, false)?;
        Ok(())
    }
}

impl Hkend1 {
    /// Checks the dialog identifier in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        text(&self.id, 30, false)
    }
}

impl Hikim2 {
    /// Checks announcement text in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        text(&self.subject, 35, false)?;
        text(&self.text, 2048, true)
    }
}

impl Hkkom4 {
    /// Checks access request constraints in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        let Self {
            from,
            to,
            limit,
            continuation,
        } = self;
        for bank in [from, to].into_iter().flatten() {
            validate_bank(bank)?;
        }
        if let (Some(a), Some(b)) = (from, to)
            && (a.country != b.country || a.code > b.code)
        {
            return Err(WriteError::InvalidField("institution range"));
        }
        if limit.is_some_and(|v| !(1..=9999).contains(&v)) {
            return Err(WriteError::InvalidField("entry limit"));
        }
        if let Some(v) = continuation {
            text(v, 35, false)?;
        }
        Ok(())
    }
}

impl Hikom4 {
    /// Checks service and filter constraints in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        let Self {
            bank,
            language,
            access,
        } = self;
        validate_bank(bank)?;
        if !(1..=3).contains(language) || !(1..=9).contains(&access.len()) {
            return Err(WriteError::InvalidField("communication access"));
        }
        let mut bank_filter = None;
        for item in access {
            let address = match item {
                Access::Https(v) => v,
                Access::TOnline { address, suffix } => {
                    text(suffix, 512, false)?;
                    address
                }
                Access::Tcp {
                    address,
                    filter,
                    version,
                } => {
                    if !matches!(filter.as_str(), "MIM" | "UUE")
                        || version.is_some_and(|v| v > 999)
                        || bank_filter.replace(filter).is_some_and(|f| f != filter)
                    {
                        return Err(WriteError::InvalidField("filter"));
                    }
                    address
                }
            };
            text(address, 512, false)?;
        }
        Ok(())
    }
}
