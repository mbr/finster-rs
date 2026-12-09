//! Constructors for administrative request and message boundary payloads.

use crate::{
    field::{BankId, CountryCode, administration::envelope::MessageReference},
    segments::{
        Segment,
        hk::{Hkidn2, Hksyn3, Hkvvb3},
        hn::{Hnhbk3, Hnhbs1},
    },
    wire::writer::{MessageWriter, WriteError},
};

impl Hkidn2 {
    /// Identifies a customer system at a German bank.
    pub fn new(
        bank_code: impl AsRef<str>,
        customer: impl AsRef<str>,
        system: impl AsRef<str>,
    ) -> Self {
        Self {
            bank: BankId {
                country: CountryCode::GERMANY,
                code: Some(bank_code.as_ref().trim_matches(' ').into()),
            },
            customer: customer.as_ref().trim_matches(' ').into(),
            system: system.as_ref().trim_matches(' ').into(),
            system_required: true,
        }
    }
}

impl Hksyn3 {
    /// Requests a new customer system identifier.
    pub fn new_system_id() -> Self {
        Self { mode: 0 }
    }
}

impl Hkvvb3 {
    /// Requests fresh bank and user parameters in the bank's default language.
    pub fn new(product: impl AsRef<str>, version: impl AsRef<str>) -> Self {
        Self {
            bpd: 0,
            upd: 0,
            language: 0,
            product: product.as_ref().trim_matches(' ').into(),
            version: version.as_ref().trim_matches(' ').into(),
        }
    }
}

impl Hnhbs1 {
    /// Repeats the current message number in its trailer.
    pub fn new(message_number: u16) -> Self {
        Self { message_number }
    }
}

impl Hnhbk3 {
    /// Measures the complete request including its encoded header.
    pub fn new(
        dialog_id: impl Into<String>,
        message_number: u16,
        body_len: usize,
    ) -> Result<Segment<Self>, WriteError> {
        Self::measured(dialog_id.into(), message_number, body_len, None)
    }

    /// Measures a reply header including its request reference.
    pub fn reply(
        dialog_id: impl Into<String>,
        message_number: u16,
        body_len: usize,
        request_dialog_id: impl Into<String>,
        request_number: u16,
    ) -> Result<Segment<Self>, WriteError> {
        Self::measured(
            dialog_id.into(),
            message_number,
            body_len,
            Some(MessageReference {
                dialog_id: request_dialog_id.into(),
                message_number: request_number,
            }),
        )
    }

    /// Encodes the fixed-width size placeholder to account for quoted identifiers.
    fn measured(
        dialog_id: String,
        message_number: u16,
        body_len: usize,
        reference: Option<MessageReference>,
    ) -> Result<Segment<Self>, WriteError> {
        let mut segment = Segment::new(
            1,
            Self {
                message_size: 0,
                dialog_id,
                message_number,
                reference,
            },
        );
        let mut header = Vec::new();
        segment.write_to(&mut MessageWriter::new(&mut header))?;
        let size = header
            .len()
            .checked_add(body_len)
            .and_then(|n| u64::try_from(n).ok())
            .filter(|&n| n <= 999_999_999_999)
            .ok_or(WriteError::MessageTooLarge)?;
        segment.inner.message_size = size;
        Ok(segment)
    }
}
