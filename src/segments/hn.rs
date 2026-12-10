//! Concrete `HN` segment payloads.

/// Declares the message size and identity (`HNHBK:3`, Formals B.5.2).
#[derive(Clone, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(
    try_from = "crate::field::administration::envelope::body::Header",
    into = "crate::field::administration::envelope::body::Header"
)]
pub struct Hnhbk3 {
    /// Declared size of the complete message in wire bytes.
    pub message_size: u64,
    /// Current dialog identifier.
    pub dialog_id: String,
    /// Number of this message in the dialog.
    pub message_number: u16,
    /// Required for bank messages and absent on customer messages.
    pub reference: Option<crate::field::administration::envelope::MessageReference>,
}

redacted_debug!(Hnhbk3, message_size, message_number, reference);

impl crate::segments::SegmentPayload for Hnhbk3 {
    const TYPE: &'static str = "HNHBK";
    const VERSION: u16 = 3;
}

/// Repeats the message number at the end of the message (`HNHBS:1`, Formals B.5.3).
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hnhbs1 {
    /// Number declared in the corresponding header.
    #[serde(with = "crate::field::administration::envelope::body::msg_num")]
    pub message_number: u16,
}

impl crate::segments::SegmentPayload for Hnhbs1 {
    const TYPE: &'static str = "HNHBS";
    const VERSION: u16 = 1;
}

/// Signature trailer accompanying a signature header.
#[derive(Clone, Eq, PartialEq)]
pub struct Hnsha2 {
    /// Identifies the corresponding signature header.
    pub control_reference: String,
    /// Authentication supplied by the signer.
    pub authentication: crate::field::security::envelope::Authentication,
}

/// Describes the signing context; decoding it does not authenticate a signature.
#[derive(Clone, Eq, PartialEq)]
pub struct Hnshk4 {
    /// Security procedure and version.
    pub profile: crate::field::security::envelope::fields::SecurityProfile,
    /// Requested security function.
    pub function: String,
    /// Pairs this header with its signature trailer.
    pub control_reference: String,
    /// Role of the security supplier.
    pub role: String,
    /// Identifies the signer and security medium.
    pub identification: crate::field::security::envelope::fields::Identification,
    /// Signature counter, up to sixteen decimal digits.
    pub reference_number: u64,
    /// Security date and time.
    pub timestamp: crate::field::security::envelope::fields::Timestamp,
    /// Hash operation used to form the digest.
    pub hash: crate::field::security::envelope::signature::HashAlgorithm,
    /// Signature operation applied to the digest.
    pub signature: crate::field::security::envelope::signature::SignatureAlgorithm,
    /// Identifies the signing key.
    pub key_name: crate::field::security::envelope::fields::KeyName,
    /// Certificate supplied by the signer, if present.
    pub certificate: Option<crate::field::security::envelope::fields::Certificate>,
}

/// Opaque encrypted data or plaintext inner message.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hnvsd1 {
    /// Serialized inner message bytes.
    #[serde(with = "crate::field::security::envelope::values::encrypted_data")]
    pub data: sec::Secret<Vec<u8>>,
}

/// Describes how the enclosed message data is secured and compressed.
#[derive(Clone, Eq, PartialEq)]
pub struct Hnvsk3 {
    /// Security profile for this envelope.
    pub profile: crate::field::security::envelope::fields::SecurityProfile,
    /// Security function code, including `998` for PIN/TAN plaintext.
    pub function: String,
    /// Role of the security supplier.
    pub role: String,
    /// Identification of the security party.
    pub identification: crate::field::security::envelope::fields::Identification,
    /// Time of the security operation.
    pub timestamp: crate::field::security::envelope::fields::Timestamp,
    /// Encryption algorithm and its transmitted parameters.
    pub algorithm: crate::field::security::envelope::encryption::EncryptionAlgorithm,
    /// Identifies the encryption key.
    pub key_name: crate::field::security::envelope::fields::KeyName,
    /// Message compression function code.
    pub compression: String,
    /// Certificate supplied by the security party.
    pub certificate: Option<crate::field::security::envelope::fields::Certificate>,
}
