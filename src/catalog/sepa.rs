//! SEPA single-payment order bodies from the FinTS 3.0 business tables.
//!
//! The `kti` group follows GV B.3.2. The descriptor and binary document are
//! carried separately; checking the XML schema, account agreement and the
//! bank's negotiated payment options belongs to the payment application.

use super::CatalogError;
use crate::{
    business::sal::Account,
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment,
        writer::{MessageWriter, WireText},
    },
};

/// The account and ISO 20022 message submitted with a single order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    /// Ordering customer's account, identified internationally or nationally.
    pub account: Account,
    /// SEPA format descriptor advertised by the bank.
    pub descriptor: String,
    /// Unescaped bytes of the SEPA pain document.
    pub document: Vec<u8>,
}

/// Version-specific SEPA customer orders with one payment document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Sepa {
    /// Single credit transfer.
    Hkccs1(Order),
    /// Scheduled single credit transfer.
    Hkcse1(Order),
    /// Instant payment.
    Hkipz1(Order),
    /// Scheduled single core direct debit.
    Hkdse1(Order),
    /// Scheduled single direct debit subject to the bank's instrument list.
    Hkdse2(Order),
    /// Scheduled single COR1 direct debit.
    Hkdsc1(Order),
    /// Scheduled single business-to-business direct debit.
    Hkbse1(Order),
    /// Scheduled single business-to-business direct debit, revised layout.
    Hkbse2(Order),
}

/// Checks the descriptor without silently changing its wire representation.
fn descriptor(text: &str) -> Result<WireText<'_>, CatalogError> {
    if text.trim_matches(' ') != text {
        return Err(CatalogError);
    }
    WireText::an_required(text, 256, "SEPA descriptor").map_err(|_| CatalogError)
}

impl Sepa {
    /// Decodes a supported identifier and version from a framed segment.
    pub fn decode(s: &ParsedSegment) -> Result<Option<Self>, CatalogError> {
        let constructor: fn(Order) -> Self = match (s.seg_type(), s.version()) {
            ("HKCCS", 1) => Self::Hkccs1,
            ("HKCSE", 1) => Self::Hkcse1,
            ("HKIPZ", 1) => Self::Hkipz1,
            ("HKDSE", 1) => Self::Hkdse1,
            ("HKDSE", 2) => Self::Hkdse2,
            ("HKDSC", 1) => Self::Hkdsc1,
            ("HKBSE", 1) => Self::Hkbse1,
            ("HKBSE", 2) => Self::Hkbse2,
            _ => return Ok(None),
        };
        if s.reference().is_some()
            || s.de(1, 1).is_some()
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
        Ok(Some(constructor(Order {
            account,
            descriptor: text,
            document: document.to_vec(),
        })))
    }

    /// Encodes the validated groups and common segment header.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, CatalogError> {
        let (kind, version, order) = match self {
            Self::Hkccs1(o) => ("HKCCS", 1, o),
            Self::Hkcse1(o) => ("HKCSE", 1, o),
            Self::Hkipz1(o) => ("HKIPZ", 1, o),
            Self::Hkdse1(o) => ("HKDSE", 1, o),
            Self::Hkdse2(o) => ("HKDSE", 2, o),
            Self::Hkdsc1(o) => ("HKDSC", 1, o),
            Self::Hkbse1(o) => ("HKBSE", 1, o),
            Self::Hkbse2(o) => ("HKBSE", 2, o),
        };
        if reference.is_some() || !(1..=MAX_BINARY_LENGTH).contains(&order.document.len()) {
            return Err(CatalogError);
        }
        let account = order.account.encode_kti().map_err(|_| CatalogError)?;
        let descriptor = descriptor(&order.descriptor)?;
        let mut out = Vec::new();
        let mut writer = MessageWriter::new(&mut out);
        let mut seg = writer
            .segment(kind, number, version)
            .map_err(|_| CatalogError)?;
        let mut kti = seg.deg();
        for de in account.0 {
            kti.de(de.0.as_slice());
        }
        seg.deg().de(descriptor);
        seg.deg().de_binary(&order.document);
        drop(seg);
        Ok(out)
    }
}
