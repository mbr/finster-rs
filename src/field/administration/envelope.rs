//! Message boundaries and synchronization replies (FinTS 3.0 Formals B.5 and C.8).
//!
//! These codecs validate single segments. The message layer must compare the
//! declared size and message numbers, check the reply's request reference,
//! and match its synchronization data against the request mode and profile.

pub(crate) mod body;

use serde::{Deserialize, Deserializer, Serialize, de};

use crate::{
    segments::hi::Hisyn4,
    serde::de::WithHeader,
    wire::writer::{MessageWriter, WriteError},
};

/// Identifies a message within a dialog.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct MessageReference {
    /// Bank-assigned dialog identifier when referring to an init request.
    #[serde(with = "body::identifier")]
    pub dialog_id: String,
    /// Number of the referenced customer message.
    #[serde(with = "body::msg_num")]
    pub message_number: u16,
}

redacted_debug!(MessageReference, message_number);

/// Contains exactly the data associated with one synchronization mode.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "body::Sync", into = "body::Sync")]
pub enum SyncData {
    /// Assigned identifier for the customer system (mode 0).
    SystemId(String),
    /// Synchronized message number (mode 1).
    MessageNumber(u16),
    /// Security references for the signing keys (mode 2).
    SecurityReferences {
        /// Signing key's signature ID.
        signing: u64,
        /// Digital signature key's ID for profiles with a separate D key.
        digital: Option<u64>,
    },
}

impl std::fmt::Debug for SyncData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SystemId(_) => f.write_str("SystemId(..)"),
            Self::MessageNumber(n) => f.debug_tuple("MessageNumber").field(n).finish(),
            Self::SecurityReferences { .. } => f.write_str("SecurityReferences { .. }"),
        }
    }
}

impl<'de> Deserialize<'de> for Hisyn4 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let reply = WithHeader::<SyncData>::deserialize(deserializer)?;
        Ok(Self {
            segment_number: reply.number,
            reference: reply
                .reference
                .ok_or_else(|| de::Error::custom("missing HISYN reference"))?,
            data: reply.body,
        })
    }
}

impl Hisyn4 {
    /// Emits a referenced bank response, preserving positional omissions.
    pub fn write_to(&self, msg: &mut MessageWriter<'_>) -> Result<(), WriteError> {
        msg.write_payload(self.segment_number, Some(self.reference), self)
    }
}
