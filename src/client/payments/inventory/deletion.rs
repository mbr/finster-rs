//! Single-shot deletion using the exact order identity retained from inventory.

use super::{
    Client, Error, Kti, PreparedTransfer, ResponseCode, ResponseSegments, ScheduledBatch,
    ScheduledDetails, ScheduledTransfer, SepaCancellation, Source, Transport, hi, hk,
};
use crate::client::{operation::Operation, payments::transfers::deletion_disposition};

/// Validates the current permission without re-querying an account after a mutation.
fn deletion_account<T: Transport>(
    client: &Client<T>,
    source: &Source,
    job: &str,
    parameter: &str,
    original: &Kti,
) -> Result<Kti, Error> {
    if source.message != client.dialog.message_number() {
        return Err(Error::Protocol("refresh payment inventory before deletion"));
    }
    client
        .capabilities()
        .negotiate(&source.account, job, parameter, &[1])?;
    if original.iban.is_none() || original.bic.is_none() {
        return Err(Error::Protocol("incomplete inventory account"));
    }
    Ok(Kti {
        iban: original.iban.clone(),
        bic: original.bic.clone(),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    })
}

/// Builds a prepared deletion without interpreting or regenerating the skeleton.
fn prepared_deletion(account: Kti, row: &hi::Hicvb1, full: bool) -> hk::Hkcvl1 {
    hk::Hkcvl1 {
        kontoverbindung_international: account,
        sepa_descriptor: full.then(|| row.sepa_descriptor.clone()),
        sepa_pain_message_skeleton: full.then(|| row.sepa_pain_message_skeleton.clone()),
        auftragsidentifikation: row.auftragsidentifikation.clone(),
    }
}

/// Keeps the acceptance code so receipt is not mistaken for completed deletion.
fn deletion_feedback(response: ResponseSegments) -> Result<Vec<ResponseCode>, Error> {
    deletion_disposition(&response, &["3020"])?;
    Ok(response.codes)
}

/// Borrows the original fields needed for scheduled deletion.
struct ScheduledFields<'a> {
    /// Bank-identified debtor.
    account: &'a Kti,
    /// Exact format returned by the bank.
    descriptor: &'a str,
    /// Original binary payment order.
    file: &'a [u8],
    /// Bank-issued order identifier.
    id: &'a str,
}

/// Selects the original order identity only for the documented deletion procedure.
fn scheduled_fields(record: &ScheduledDetails) -> Result<ScheduledFields<'_>, Error> {
    let (a, d, f, id) = match record {
        ScheduledDetails::Flags(r) if r.auftrag_loeschbar != Some(false) => (
            &r.kontoverbindung_international,
            r.sepa_descriptor.as_str(),
            r.sepa_pain_message.as_slice(),
            r.auftragsidentifikation.as_deref(),
        ),
        ScheduledDetails::Status(r)
            if matches!(r.sepaccode, None | Some(SepaCancellation::Delete)) =>
        {
            (
                &r.kontoverbindung_international,
                r.sepa_descriptor.as_str(),
                r.sepa_pain_message.as_slice(),
                r.auftragsidentifikation.as_deref(),
            )
        }
        _ => return Err(Error::Unsupported("inventory disallows ordinary deletion")),
    };
    Ok(ScheduledFields {
        account: a,
        descriptor: d,
        file: f,
        id: id.ok_or(Error::Unsupported("no bank order ID for deletion"))?,
    })
}

impl<T: Transport> Client<T> {
    /// Deletes a freshly listed prepared payment, preserving the skeleton when required.
    pub fn delete_prepared_transfer(
        &mut self,
        order: &PreparedTransfer,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            let r = order.details();
            let account = deletion_account(
                self,
                &order.1,
                "HKCVL",
                "HICVLS",
                &r.kontoverbindung_international,
            )?;
            let full = self
                .inventory_parameter::<hi::Hicvls1>()?
                .senden_der_auftragsdaten_erforderlich;
            let response = self.exchange(prepared_deletion(account, r, full)).await?;
            self.confirm_mutation(deletion_feedback(response))
        })
    }

    /// Requests deletion of a freshly listed single order, not reversal or recall.
    pub fn cancel_scheduled_transfer(
        &mut self,
        order: &ScheduledTransfer,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            let ScheduledFields {
                account,
                descriptor,
                file,
                id,
            } = scheduled_fields(order.details())?;
            let account = deletion_account(self, &order.1, "HKCSL", "HICSLS", account)?;
            let full = self
                .inventory_parameter::<hi::Hicsls1>()?
                .senden_der_auftragsdaten_erforderlich;
            let response = self
                .exchange(hk::Hkcsl1 {
                    kontoverbindung_international: account,
                    sepa_descriptor: full.then(|| descriptor.to_owned()),
                    sepa_pain_message: full.then(|| file.to_vec()),
                    auftragsidentifikation: id.to_owned(),
                })
                .await?;
            self.confirm_mutation(deletion_feedback(response))
        })
    }

    /// Requests deletion of a freshly listed batch, including its original summary.
    pub fn cancel_scheduled_transfer_batch(
        &mut self,
        order: &ScheduledBatch,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            let r = order.details();
            let account = deletion_account(
                self,
                &order.1,
                "HKCML",
                "HICMLS",
                &r.kontoverbindung_international,
            )?;
            self.inventory_parameter::<hi::Hicmls1>()?;
            let response = self
                .exchange(hk::Hkcml1 {
                    kontoverbindung_international: Some(account),
                    auftragsidentifikation: r.auftragsidentifikation.clone(),
                    einreichungsdatum: Some(r.einreichungsdatum),
                    ausfuehrungsdatum: Some(r.ausfuehrungsdatum),
                    anzahl_der_auftraege: Some(r.anzahl_der_auftraege),
                    summe_der_betraege: Some(r.summe_der_betraege),
                })
                .await?;
            self.confirm_mutation(deletion_feedback(response))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, ScheduledDetails, hi, scheduled_fields};
    use crate::{parse_message, segments::Segment, wire::writer::MessageWriter};

    /// Both BPD modes retain the ID, and the required binary is copied byte for byte.
    #[test]
    fn original_skeleton_and_placeholder_positions_survive_deletion() {
        let reply = parse_message(
            b"HICVB:9:1:4+DE02120300000000202051:BYLADEM1001+pain.001+@5@<'?+>+ord?+123'",
        )
        .expect("bank reply");
        for (full, expected) in [
            (
                true,
                b"HKCVL:4:1+DE02120300000000202051:BYLADEM1001+pain.001+@5@<'?+>+ord?+123'"
                    .as_slice(),
            ),
            (
                false,
                b"HKCVL:4:1+DE02120300000000202051:BYLADEM1001+++ord?+123'",
            ),
        ] {
            let row = reply[0]
                .decode_as::<hi::Hicvb1>()
                .expect("prepared payment");
            let account = reply[0]
                .decode_as::<hi::Hicvb1>()
                .expect("prepared payment")
                .kontoverbindung_international;
            let mut out = Vec::new();
            Segment::new(4, super::prepared_deletion(account, &row, full))
                .write_to(&mut MessageWriter::new(&mut out))
                .expect("prepared deletion request");
            assert_eq!(out, expected);
        }
    }

    /// A deletion needs exactly one disposition and no returned data.
    #[test]
    fn ambiguous_feedback_never_confirms_deletion() {
        for extra in ["3000", "0010", "0020"] {
            let response = super::ResponseSegments {
                data: Vec::new(),
                codes: ["0020", extra]
                    .map(|code| super::ResponseCode::new(code.into(), String::new()))
                    .to_vec(),
            };
            assert!(matches!(
                super::deletion_feedback(response),
                Err(Error::Unconfirmed { .. })
            ));
        }
        let response = super::ResponseSegments {
            data: parse_message(b"HICSE:4:1:3+ord'").expect("unexpected data"),
            codes: vec![super::ResponseCode::new("0020".into(), String::new())],
        };
        assert!(super::deletion_feedback(response).is_err());
    }

    /// A v2 cancellation code is not a boolean permission to delete.
    #[test]
    fn revocation_is_not_deletion() {
        let reply = parse_message(
            b"HICSB:6:2:4+DE02120300000000202051:BYLADEM1001+pain.001+@4@a'+?+opaque+2'",
        )
        .expect("bank reply");
        let row = reply[0].decode_as::<hi::Hicsb2>().expect("scheduled row");
        assert!(matches!(
            scheduled_fields(&ScheduledDetails::Status(row)),
            Err(Error::Unsupported(_))
        ));
    }
}
