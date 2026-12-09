//! PIN/TAN request constructors for the structural security payloads.

use jiff::civil::{DateTime, Time};
use sec::Secret;

use crate::{
    field::{
        BankId, CountryCode,
        security::envelope::{
            Authentication,
            encryption::EncryptionAlgorithm,
            fields::{Identification, KeyName, KeyType, SecurityProfile, Timestamp},
            signature::{HashAlgorithm, SignatureAlgorithm},
        },
        signature::UserSignature,
    },
    segments::{
        Segment,
        hn::{Hnsha2, Hnshk4, Hnvsd1, Hnvsk3},
    },
};

/// Identifies the single-step PIN/TAN procedure.
fn profile() -> SecurityProfile {
    SecurityProfile {
        method: "PIN".into(),
        version: 1,
    }
}

/// Identifies the sending software using its bank-assigned system ID.
fn identification(system: impl Into<String>) -> Identification {
    Identification {
        party: 1,
        cid: None,
        system_id: Some(Secret::new(system.into())),
    }
}

/// Converts the local clock reading to the protocol's whole-second precision.
fn timestamp(datetime: DateTime) -> Timestamp {
    Timestamp {
        kind: 1,
        date: Some(datetime.date()),
        time: Some(Time::constant(
            datetime.hour(),
            datetime.minute(),
            datetime.second(),
            0,
        )),
    }
}

/// Builds the German software key reference for the requested purpose.
fn key_name(bank: impl AsRef<str>, user: impl Into<String>, key_type: KeyType) -> KeyName {
    KeyName {
        bank: BankId {
            country: CountryCode::GERMANY,
            code: Some(bank.as_ref().trim_matches(' ').into()),
        },
        user_id: Secret::new(user.into()),
        key_type,
        key_num: 0,
        key_version: 0,
    }
}

impl Hnshk4 {
    /// Starts a one-step signature block with the supplied counter and timestamp.
    pub fn one_step(
        number: u16,
        reference: impl Into<String>,
        counter: u32,
        bank: impl AsRef<str>,
        user: impl Into<String>,
        system: impl Into<String>,
        datetime: DateTime,
    ) -> Segment<Self> {
        Segment::new(
            number,
            Self {
                profile: profile(),
                function: "999".into(),
                control_reference: reference.into(),
                role: "1".into(),
                identification: identification(system),
                reference_number: counter.into(),
                timestamp: timestamp(datetime),
                hash: HashAlgorithm {
                    usage: "1".into(),
                    algorithm: "999".into(),
                    parameter_name: "1".into(),
                },
                signature: SignatureAlgorithm {
                    usage: "6".into(),
                    algorithm: "10".into(),
                    mode: "16".into(),
                },
                key_name: key_name(bank, user, KeyType::Signature),
                certificate: None,
            },
        )
    }
}

impl Hnsha2 {
    /// Finishes a signature block with a PIN alone.
    pub fn pin_only(
        number: u16,
        reference: impl Into<String>,
        pin: impl Into<String>,
    ) -> Segment<Self> {
        Segment::new(
            number,
            Self {
                control_reference: reference.into(),
                authentication: Authentication::PinTan(UserSignature::pin_only(pin)),
            },
        )
    }

    /// Finishes a signature block with both a PIN and a TAN.
    pub fn with_tan(
        number: u16,
        reference: impl Into<String>,
        pin: impl Into<String>,
        tan: impl Into<String>,
    ) -> Segment<Self> {
        Segment::new(
            number,
            Self {
                control_reference: reference.into(),
                authentication: Authentication::PinTan(UserSignature::with_tan(pin, tan)),
            },
        )
    }
}

impl Hnvsk3 {
    /// Describes the uncompressed plaintext PIN/TAN container.
    pub fn pin_tan(
        bank: impl AsRef<str>,
        user: impl Into<String>,
        system: impl Into<String>,
        datetime: DateTime,
    ) -> Segment<Self> {
        Segment::new(
            998,
            Self {
                profile: profile(),
                function: "998".into(),
                role: "1".into(),
                identification: identification(system),
                timestamp: timestamp(datetime),
                algorithm: EncryptionAlgorithm {
                    usage: "2".into(),
                    mode: "2".into(),
                    cipher: "13".into(),
                    key: Secret::new(vec![0; 8]),
                    key_parameter_id: "5".into(),
                    iv_parameter_id: "1".into(),
                },
                key_name: key_name(bank, user, KeyType::Encryption),
                compression: "0".into(),
                certificate: None,
            },
        )
    }
}

impl Hnvsd1 {
    /// Wraps opaque inner wire bytes without reinterpreting their contents.
    pub fn new(number: u16, data: Vec<u8>) -> Segment<Self> {
        Segment::new(
            number,
            Self {
                data: Secret::new(data),
            },
        )
    }
}
