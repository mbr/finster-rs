//! Checks header restrictions determined by the fields of the segment itself.
//! No BPD, signature, key material or dialog state is consulted.

use super::fields::{Identification, KeyType, SecurityProfile};
use crate::{
    segments::hn::{Hnshk4, Hnvsk3},
    wire::writer::WriteError,
};

/// Returns a static schema error, never a transmitted value.
fn require(condition: bool, field: &'static str) -> Result<(), WriteError> {
    condition
        .then_some(())
        .ok_or(WriteError::InvalidField(field))
}

/// Determines when PIN/TAN identification must include a system ID.
pub(super) enum PinSystemId {
    /// Enforce B.9.3 for signatures and outgoing encryption headers.
    Required,
    /// Some banks omit the receiver's ID on plaintext reply containers.
    OptionalForReceiver,
}

/// Checks PIN/TAN and Secoder identification constraints (B.9.3 and C.2.4).
fn identity(
    profile: &SecurityProfile,
    function: &str,
    id: &Identification,
    system_id: PinSystemId,
) -> Result<(), WriteError> {
    if profile.method == "PIN" {
        let optional = id.party == 2 && matches!(system_id, PinSystemId::OptionalForReceiver);
        require(
            matches!(profile.version, 1 | 2)
                && id.cid.is_none()
                && (id.system_id.is_some() || optional),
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
pub(super) fn signature(h: &Hnshk4) -> Result<(), WriteError> {
    require(matches!(h.role.as_str(), "1" | "3" | "4"), "signature role")?;
    require(h.timestamp.kind == 1, "security timestamp")?;
    identity(
        &h.profile,
        &h.function,
        &h.identification,
        PinSystemId::Required,
    )?;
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
pub(super) fn encryption(h: &Hnvsk3, system_id: PinSystemId) -> Result<(), WriteError> {
    require(matches!(h.role.as_str(), "1" | "4"), "encryption role")?;
    require(
        h.timestamp.kind == 1 && h.key_name.key_type == KeyType::Encryption,
        "encryption header",
    )?;
    identity(&h.profile, &h.function, &h.identification, system_id)?;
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
