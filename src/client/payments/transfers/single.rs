//! Preserves the negotiated transfer type and payload across payee verification.

use super::{Kti, document::TransferDocument, order};
use crate::{
    client::{Client, Error},
    dialog::{MessageBuilder, request::ResponseSegments},
    segments::{
        SegmentPayload,
        hk::{Hkccs1, Hkipz1, Hkipz2},
    },
    transport::Transport,
};

/// One frozen payment, including any explicit refusal of conversion.
pub(in crate::client::payments) enum Single {
    /// Regular SEPA transfer.
    Regular(Hkccs1),
    /// Instant transfer without a conversion option.
    Instant(Hkipz1),
    /// Instant transfer with a conditional conversion field.
    InstantV2(Hkipz2),
}

impl Single {
    /// Builds the selected version without ever requesting a fallback payment.
    pub(super) fn new(
        job: &str,
        version: u16,
        account: Kti,
        doc: TransferDocument<'_>,
        conversion: bool,
    ) -> Result<Self, Error> {
        match (job, version) {
            ("HKCCS", 1) => Ok(Self::Regular(Hkccs1(order(account, doc)?))),
            ("HKIPZ", 1) => Ok(Self::Instant(Hkipz1(order(account, doc)?))),
            ("HKIPZ", 2) => Ok(Self::InstantV2(Hkipz2 {
                kontoverbindung_international: account,
                sepa_descriptor: doc.descriptor().to_owned(),
                sepa_pain_message: doc.bytes().to_vec(),
                umwandlung_nach_sepaueberweisung_zulaessig: conversion.then_some(false),
            })),
            _ => Err(Error::Unsupported("unsupported single transfer version")),
        }
    }

    /// Identifies the payment for TAN binding and receipt validation.
    pub(in crate::client::payments) fn identity(&self) -> (&'static str, u16) {
        match self {
            Self::Regular(_) => (Hkccs1::TYPE, Hkccs1::VERSION),
            Self::Instant(_) => (Hkipz1::TYPE, Hkipz1::VERSION),
            Self::InstantV2(_) => (Hkipz2::TYPE, Hkipz2::VERSION),
        }
    }

    /// Borrows the exact XML submitted for verification.
    pub(in crate::client::payments) fn document(&self) -> Result<TransferDocument<'_>, Error> {
        match self {
            Self::Regular(Hkccs1(order)) | Self::Instant(Hkipz1(order)) => {
                TransferDocument::new(&order.descriptor, &order.document)
            }
            Self::InstantV2(order) => {
                TransferDocument::new(&order.sepa_descriptor, &order.sepa_pain_message)
            }
        }
    }

    /// Adds the original order alongside its payee check or confirmation.
    pub(in crate::client::payments) fn push(
        &self,
        builder: &mut MessageBuilder,
    ) -> Result<u16, Error> {
        Ok(match self {
            Self::Regular(p) => builder.push_ref(p)?,
            Self::Instant(p) => builder.push_ref(p)?,
            Self::InstantV2(p) => builder.push_ref(p)?,
        })
    }
}

impl<T: Transport> Client<T> {
    /// Submits a payment for which the bank requires no companion job.
    pub(super) async fn send_single(&mut self, payment: Single) -> Result<ResponseSegments, Error> {
        match payment {
            Single::Regular(p) => self.exchange(p).await,
            Single::Instant(p) => self.exchange(p).await,
            Single::InstantV2(p) => self.exchange(p).await,
        }
    }
}
