//! Checks header restrictions determined by the fields of the segment itself.
//! No BPD, signature, key material or dialog state is consulted.

use super::{
    encryption::EncryptionHeader,
    fields::{Identification, KeyType, SecurityProfile},
    signature::SignatureHeader,
};
use crate::wire::writer::WriteError;

/// Returns a static schema error, never a transmitted value.
fn require(condition: bool, field: &'static str) -> Result<(), WriteError> {
    condition
        .then_some(())
        .ok_or(WriteError::InvalidField(field))
}

/// Checks PIN/TAN and Secoder identification constraints (B.9.3 and C.2.4).
fn identity(
    profile: &SecurityProfile,
    function: &str,
    id: &Identification,
) -> Result<(), WriteError> {
    if profile.method == "PIN" {
        require(
            matches!(profile.version, 1 | 2) && id.cid.is_none() && id.system_id.is_some(),
            "PIN/TAN identification",
        )?;
    }
    if function == "811" {
        require(
            matches!(
                (profile.method.as_str(), profile.version),
                ("RAH", 7 | 9) | ("RDH", 3 | 5..=9)
            ) && id.cid.is_some()
                && id.system_id.is_some(),
            "AZS identification",
        )?;
    }
    Ok(())
}

/// Checks signature roles, timestamp use and known profile-specific fields.
pub(super) fn signature(h: &SignatureHeader) -> Result<(), WriteError> {
    require(matches!(h.role.as_str(), "1" | "3" | "4"), "signature role")?;
    require(h.timestamp.kind == 1, "security timestamp")?;
    identity(&h.profile, &h.function, &h.identification)?;
    if h.profile.method == "PIN" {
        let allowed = match h.profile.version {
            1 => h.function == "999",
            2 => {
                h.function.len() == 3
                    && h.function.bytes().all(|c| c.is_ascii_digit())
                    && ("900"..="997").contains(&h.function.as_str())
            }
            _ => false,
        };
        require(
            allowed && h.key_name.key_type == KeyType::Signature && h.certificate.is_none(),
            "PIN/TAN signature header",
        )?;
    } else if h.function == "811" {
        require(
            h.profile.version == 7 || h.certificate.is_none(),
            "AZS signature certificate",
        )?;
    } else if h.profile.method == "RAH" && matches!(h.profile.version, 7 | 9 | 10) {
        require(
            matches!(
                (h.profile.version, h.function.as_str(), h.key_name.key_type),
                (7, "1", KeyType::DigitalSignature) | (_, "2", KeyType::Signature)
            ),
            "RAH signature function",
        )?;
        require(
            h.profile.version != 10 || h.certificate.is_none(),
            "RAH signature certificate",
        )?;
    }
    Ok(())
}

/// Checks encryption roles, timestamp use and known profile-specific fields.
pub(super) fn encryption(h: &EncryptionHeader) -> Result<(), WriteError> {
    require(matches!(h.role.as_str(), "1" | "4"), "encryption role")?;
    require(
        h.timestamp.kind == 1 && h.key_name.key_type == KeyType::Encryption,
        "encryption header",
    )?;
    identity(&h.profile, &h.function, &h.identification)?;
    if h.profile.method == "PIN" {
        require(
            h.function == "998" && h.certificate.is_none(),
            "PIN/TAN encryption header",
        )?;
    } else if h.function == "811" {
        require(h.certificate.is_none(), "AZS encryption certificate")?;
    } else if h.profile.method == "RAH" && matches!(h.profile.version, 7 | 9 | 10) {
        require(
            h.function == "4" && (h.profile.version != 10 || h.certificate.is_none()),
            "RAH encryption header",
        )?;
    }
    Ok(())
}
