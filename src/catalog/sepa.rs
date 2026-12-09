//! SEPA single-payment order bodies from the FinTS 3.0 business tables.
//!
//! The `kti` group follows GV B.3.2. The descriptor and binary document are
//! carried separately; checking the XML schema, account agreement and the
//! bank's negotiated payment options belongs to the payment application.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::CatalogError;
use crate::{
    business::sal::Account,
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment,
        writer::{SegmentWriter, WireText},
    },
};

/// The account and ISO 20022 message submitted with a single order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Order {
    /// Ordering customer's account, identified internationally or nationally.
    pub account: Account,
    /// SEPA format descriptor advertised by the bank.
    #[serde(with = "descriptor_field")]
    pub descriptor: String,
    /// Unescaped bytes of the SEPA pain document.
    #[serde(with = "document_field")]
    pub document: Vec<u8>,
}

/// Checks the descriptor without silently changing its wire representation.
fn descriptor(text: &str) -> Result<WireText<'_>, CatalogError> {
    if text.trim_matches(' ') != text {
        return Err(CatalogError);
    }
    WireText::an_required(text, 256, "SEPA descriptor").map_err(|_| CatalogError)
}

/// Enforces the order's descriptor bounds on a positional text field.
mod descriptor_field {
    use super::{Deserialize, Deserializer, Serializer, de, descriptor, ser};

    /// Writes a validated descriptor as text.
    pub(super) fn serialize<S: Serializer>(s: &str, serializer: S) -> Result<S::Ok, S::Error> {
        descriptor(s).map_err(ser::Error::custom)?;
        serializer.serialize_str(s)
    }

    /// Reads a bounded descriptor without trimming or transcoding its value.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let s = String::deserialize(d)?;
        descriptor(&s).map_err(de::Error::custom)?;
        Ok(s)
    }
}

/// Maps the mandatory payment document to a binary data element.
mod document_field {
    use super::{CatalogError, Deserialize, Deserializer, MAX_BINARY_LENGTH, Serializer, de, ser};

    /// Checks the binary field's size before copying or framing it.
    fn validate(bytes: &[u8]) -> Result<(), CatalogError> {
        if (1..=MAX_BINARY_LENGTH).contains(&bytes.len()) {
            Ok(())
        } else {
            Err(CatalogError)
        }
    }

    /// Writes the document without interpreting its contents as text.
    pub(super) fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        validate(bytes).map_err(ser::Error::custom)?;
        s.serialize_bytes(bytes)
    }

    /// Requires binary framing, independent of the document's contents.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let bytes = <&[u8]>::deserialize(d)?;
        validate(bytes).map_err(de::Error::custom)?;
        Ok(bytes.to_vec())
    }
}

impl Order {
    /// Reads an order with a text descriptor and a mandatory binary document.
    fn read(s: &ParsedSegment) -> Result<Self, CatalogError> {
        if s.de(1, 1).is_some()
            || s.is_binary(1, 0)
            || s.de(2, 1).is_some()
            || !s.is_binary(2, 0)
            || s.deg(3).is_some()
        {
            return Err(CatalogError);
        }
        let account = Account::decode_kti(s, 0).map_err(|_| CatalogError)?;
        let bytes = s.de(1, 0).filter(|b| b.len() <= 256).ok_or(CatalogError)?;
        let text: String = bytes.iter().copied().map(char::from).collect();
        descriptor(&text)?;
        let document = s.de(2, 0).filter(|b| !b.is_empty()).ok_or(CatalogError)?;
        Ok(Self {
            account,
            descriptor: text,
            document: document.to_vec(),
        })
    }

    /// Writes the checked order without interpreting the document contents.
    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), CatalogError> {
        if !(1..=MAX_BINARY_LENGTH).contains(&self.document.len()) {
            return Err(CatalogError);
        }
        let account = self.account.encode_kti().map_err(|_| CatalogError)?;
        let descriptor = descriptor(&self.descriptor)?;
        let mut kti = seg.deg();
        for de in account.0 {
            kti.de(de.0.as_slice());
        }
        seg.deg().de(descriptor);
        seg.deg().de_binary(&self.document);
        Ok(())
    }
}

super::layouts! {
    reference = false;
    Hkccs1, "HKCCS", 1, Order;
    Hkcse1, "HKCSE", 1, Order;
    Hkipz1, "HKIPZ", 1, Order;
    Hkdse1, "HKDSE", 1, Order;
    Hkdse2, "HKDSE", 2, Order;
    Hkdsc1, "HKDSC", 1, Order;
    Hkbse1, "HKBSE", 1, Order;
    Hkbse2, "HKBSE", 2, Order;
}
