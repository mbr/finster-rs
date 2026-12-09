//! Message boundaries and synchronization replies (FinTS 3.0 Formals B.5 and C.8).
//!
//! These codecs validate single segments. The message layer must compare the
//! declared size and message numbers, check the reply's request reference,
//! and match its synchronization data against the request mode and profile.

mod body;

use serde::{Deserialize, Deserializer, Serialize, de};

use crate::{
    segments::SegmentPayload,
    serde::de::WithHeader,
    wire::writer::{MessageWriter, WriteError},
};

/// Identifies a message within a dialog.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MessageReference {
    /// Bank-assigned dialog identifier when referring to an init request.
    #[serde(with = "body::identifier")]
    pub dialog_id: String,
    /// Number of the referenced customer message.
    #[serde(with = "body::msg_num")]
    pub message_number: u16,
}

/// Declares the message size and identity (`HNHBK:3`, Formals B.5.2).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "body::Header", into = "body::Header")]
pub struct Hnhbk3 {
    /// Declared size of the complete message in wire bytes.
    pub message_size: u64,
    /// Current dialog identifier.
    pub dialog_id: String,
    /// Number of this message in the dialog.
    pub message_number: u16,
    /// Required for bank messages and absent on customer messages.
    pub reference: Option<MessageReference>,
}

impl SegmentPayload for Hnhbk3 {
    const TYPE: &'static str = "HNHBK";
    const VERSION: u16 = 3;
}

/// Repeats the message number at the end of the message (`HNHBS:1`, Formals B.5.3).
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Hnhbs1 {
    /// Number declared in the corresponding header.
    #[serde(with = "body::msg_num")]
    pub message_number: u16,
}

impl SegmentPayload for Hnhbs1 {
    const TYPE: &'static str = "HNHBS";
    const VERSION: u16 = 1;
}

/// Contains exactly the data associated with one synchronization mode.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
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

/// Correlates synchronized data with the requesting `HKSYN` (Formals C.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hisyn4 {
    /// Bank segment sequence number.
    pub segment_number: u16,
    /// Segment number of the customer synchronization request.
    pub reference: u16,
    /// Synchronization result.
    pub data: SyncData,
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

impl SegmentPayload for Hisyn4 {
    const TYPE: &'static str = "HISYN";
    const VERSION: u16 = 4;

    fn matches_header(&self, number: u16, reference: Option<u16>) -> bool {
        self.segment_number == number && Some(self.reference) == reference
    }
}

impl Hisyn4 {
    /// Emits a referenced bank response, preserving positional omissions.
    pub fn write_to(&self, msg: &mut MessageWriter<'_>) -> Result<(), WriteError> {
        msg.write_payload(self.segment_number, Some(self.reference), self)
    }
}
