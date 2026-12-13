//! Returnable debit inventory and SEPA direct-debit objections.

use jiff::civil::Date;

use super::{Pages, require_acceptance};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        Amount, Bic, Iban,
        business::sal::Timestamp,
        schema::{
            codes::DirectDebitReturnReason,
            layouts::{KontoverbindungInternationalV1, PositiverBetragV1, ZeitstempelV1},
        },
    },
    segments::{
        hi::{Hidsb1, Hidsbs1, Hidsws1},
        hk::{Hkdsb1, Hkdsw1},
    },
    transport::Transport,
};

/// Booking information identifying a debit, from an inventory or statement.
pub struct DebitBooking {
    /// Account charged for the debit.
    pub debtor: KontoverbindungInternationalV1,
    /// Date and optional time of booking.
    pub booked: Timestamp,
    /// Positive amount of the debit.
    pub amount: Amount,
    /// Recipient of the original collection.
    pub creditor: KontoverbindungInternationalV1,
    /// Name of the recipient.
    pub creditor_name: String,
    /// Business identification code supplied with the collection.
    pub business_code: Option<String>,
    /// End-to-end reference supplied with the collection.
    pub end_to_end: Option<String>,
    /// Mandate cited by the creditor.
    pub mandate: Option<String>,
    /// SEPA creditor identifier.
    pub creditor_id: Option<String>,
    /// Remittance information.
    pub purpose: Option<String>,
    /// Bank-issued reference to the original debit.
    pub order_id: Option<String>,
}

/// A bank-reported booking and its current revocation status.
pub struct ReturnableDebit {
    /// Details that can be used to object to the debit.
    pub booking: DebitBooking,
    /// Value date, if reported.
    pub value_date: Option<Date>,
    /// Whether the debit has already been revoked.
    pub revoked: bool,
    /// Date of revocation, if reported.
    pub revoked_on: Option<Date>,
}

impl From<Hidsb1> for ReturnableDebit {
    fn from(row: Hidsb1) -> Self {
        Self {
            booking: DebitBooking {
                debtor: row.kontoverbindung_international_kunde,
                booked: Timestamp {
                    date: row.buchungszeitpunkt.datum,
                    time: row.buchungszeitpunkt.uhrzeit,
                },
                amount: Amount {
                    value: row.betrag.wert,
                    currency: row.betrag.waehrung,
                },
                creditor: row.kontoverbindung_international_zahlungsempfaenger,
                creditor_name: row.name_zahlungsempfaenger,
                business_code: row.code_zur_identifizierung_des_geschaefts,
                end_to_end: row.endezuendeidentifikation,
                mandate: row.mandatsreferenz,
                creditor_id: row.glaeubigerid,
                purpose: row.verwendungszweck_sepa,
                order_id: row.auftragsidentifikation,
            },
            value_date: row.valuta,
            revoked: row.widerrufen,
            revoked_on: row.datum_widerrufen,
        }
    }
}

impl DebitBooking {
    /// Selects the bank-required identification mode for the objection.
    fn objection(
        self,
        details: bool,
        reason: Option<DirectDebitReturnReason>,
    ) -> Result<Hkdsw1, Error> {
        if details && (self.creditor.iban.is_none() || self.debtor.iban.is_none()) {
            return Err(Error::Unsupported(
                "booking details require SEPA account identifiers",
            ));
        }
        if !details && self.order_id.as_deref().is_none_or(str::is_empty) {
            return Err(Error::Protocol("bank requires debit order identifier"));
        }
        Ok(Hkdsw1 {
            kontoverbindung_international_kunde: details.then_some(self.debtor),
            buchungszeitpunkt: details.then_some(ZeitstempelV1 {
                datum: self.booked.date,
                uhrzeit: self.booked.time,
            }),
            betrag: details.then_some(PositiverBetragV1 {
                wert: self.amount.value,
                waehrung: self.amount.currency,
            }),
            kontoverbindung_international_zahlungsempfaenger: details.then_some(self.creditor),
            name_zahlungsempfaenger: details.then_some(self.creditor_name),
            code_zur_identifizierung_des_geschaefts: details
                .then_some(self.business_code)
                .flatten(),
            endezuendeidentifikation: details.then_some(self.end_to_end).flatten(),
            mandatsreferenz: details.then_some(self.mandate).flatten(),
            glaeubigerid: details.then_some(self.creditor_id).flatten(),
            rueckgabegrund: reason,
            verwendungszweck_sepa: details.then_some(self.purpose).flatten(),
            auftragsidentifikation: self.order_id,
        })
    }
}

/// Inventory of returnable bookings, including bank notices about other inventories.
pub struct DebitObjections {
    /// Bank-reported bookings in page order.
    pub entries: Vec<ReturnableDebit>,
    /// Correlated feedback, including notices about separate legacy inventories.
    pub feedback: Vec<ResponseCode>,
}

/// Validates the page before exposing any of its entries to the caller.
fn append_page(
    output: &mut DebitObjections,
    pages: &mut Pages,
    mut page: ResponseSegments,
    iban: &Iban,
) -> Result<Option<String>, Error> {
    let mut feedback = Vec::new();
    // These notices describe a separate, legacy inventory, not a cursor.
    for code in std::mem::take(&mut page.codes) {
        if matches!(code.message.code(), "3041" | "3042" | "3043") {
            feedback.push(code);
        } else {
            page.codes.push(code);
        }
    }
    let next = pages.next(&page)?;
    let no_entries = page.codes.iter().any(|c| c.message.code() == "3010");
    if page.data.is_empty() && next.is_none() && !no_entries {
        return Err(Error::Protocol("missing returnable debit inventory"));
    }
    if no_entries && (!page.data.is_empty() || next.is_some()) {
        return Err(Error::Protocol("conflicting returnable debit inventory"));
    }
    for segment in page.data {
        let row: Hidsb1 = segment.decode_as().map_err(Error::Decode)?;
        if row.kontoverbindung_international_kunde.iban.as_ref() != Some(iban) {
            return Err(Error::Protocol(
                "returnable debit belongs to another account",
            ));
        }
        output.entries.push(row.into());
    }
    output.feedback.extend(page.codes);
    output.feedback.extend(feedback);
    Ok(next)
}

impl<T: Transport> Client<T> {
    /// Lists returnable direct debits and their revocation state across all pages.
    pub fn direct_debit_objections(
        &mut self,
        account: &AccountId,
        bic: &Bic,
        query: DebitObjectionQuery,
    ) -> Operation<impl Future<Output = Result<DebitObjections, Error>>> {
        self.steps.clone().run(async move {
            self.capabilities()
                .negotiate(account, "HKDSB", "HIDSBS", &[1])?;
            query.validate(&self.debit_parameter::<Hidsbs1>()?)?;
            let mut pages = Pages::default();
            let mut cursor = None;
            let mut output = DebitObjections {
                entries: Vec::new(),
                feedback: Vec::new(),
            };
            loop {
                let debtor = self.debit_account(account, bic)?;
                let iban = debtor
                    .iban
                    .clone()
                    .ok_or(Error::Protocol("missing debit account IBAN"))?;
                let reply = self
                    .exchange(Hkdsb1 {
                        kontoverbindung_international_kunde: debtor,
                        von_datum: query.from,
                        bis_datum: query.through,
                        maximale_anzahl_eintraege: query.page_size.map(u64::from),
                        aufsetzpunkt: cursor,
                    })
                    .await?;
                cursor = append_page(&mut output, &mut pages, reply, &iban)?;
                if cursor.is_none() {
                    return Ok(output);
                }
            }
        })
    }

    /// Objects to a direct debit by bank reference or by booking details per BPD.
    ///
    /// A return may incur a charge. An indeterminate reply must not be retried
    /// automatically.
    pub fn object_to_direct_debit(
        &mut self,
        account: &AccountId,
        booking: DebitBooking,
        reason: Option<DirectDebitReturnReason>,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.capabilities()
                .negotiate(account, "HKDSW", "HIDSWS", &[1])?;
            let expected = self
                .capabilities()
                .account(account)?
                .iban
                .as_ref()
                .ok_or(Error::Protocol("missing debit account IBAN"))?;
            if booking.debtor.iban.as_ref() != Some(expected) {
                return Err(Error::Protocol(
                    "objection debtor does not match selected account",
                ));
            }
            let params = self
                .debit_parameter::<Hidsws1>()?
                .parameter_sepalastschriftwiderspruch;
            let request =
                booking.objection(params.senden_der_auftragsdaten_erforderlich, reason)?;
            let reply = self.exchange(request).await?;
            require_acceptance(&reply)?;
            if !reply.data.is_empty() {
                return Err(Error::Protocol(
                    "unexpected debit objection data; do not resubmit",
                ));
            }
            Ok(reply.codes)
        })
    }
}

/// Optional filters for an inventory of returnable direct debits.
#[derive(Clone, Copy, Debug, Default)]
pub struct DebitObjectionQuery {
    /// First booking date to include.
    pub from: Option<Date>,
    /// Last booking date to include.
    pub through: Option<Date>,
    /// Requested maximum entries per page, when the bank permits it.
    pub page_size: Option<u16>,
}

impl DebitObjectionQuery {
    /// Enforces the advertised query options before requesting any page.
    fn validate(self, params: &Hidsbs1) -> Result<(), Error> {
        if (self.from.is_some() || self.through.is_some()) && !params.0.group.permits_date_range {
            return Err(Error::Unsupported("HKDSB date range"));
        }
        if self.page_size.is_some() && !params.0.group.permits_entry_limit {
            return Err(Error::Unsupported("HKDSB entry count"));
        }
        if self
            .from
            .zip(self.through)
            .is_some_and(|(start, end)| start > end)
            || self
                .page_size
                .is_some_and(|size| !(1..=9999).contains(&size))
        {
            return Err(Error::Protocol(
                "invalid debit objection inventory range or page size",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_message, segments::SegmentPayload, wire::writer::MessageWriter};

    /// A reported debit with optional references, purpose, ID and revocation state.
    const ROW: &[u8] = b"HIDSB:4:1:3+DE01:BIC1+20250304:093000+12,3:EUR+DE02:BIC2+Creditor+code+e2e+mandate+creditor-id+invoice+ref+20250305+N'";

    /// Reads one checked payload from a synthetic bank segment.
    fn decode<P: SegmentPayload>(wire: &[u8]) -> P {
        parse_message(wire).expect("wire fixture")[0]
            .decode_as()
            .expect("typed payload")
    }

    /// Exercises the inventory-to-objection mapping in both BPD modes.
    #[test]
    fn selects_original_booking_fields_or_id_without_inventing_a_reason() {
        for (required, expected) in [
            (
                true,
                "HKDSW:3:1+DE01:BIC1+20250304:093000+12,3:EUR+DE02:BIC2+Creditor+code+e2e+mandate+creditor-id++invoice+ref'",
            ),
            (false, "HKDSW:3:1++++++++++++ref'"),
        ] {
            let item = ReturnableDebit::from(decode::<Hidsb1>(ROW));
            assert_eq!(
                item.value_date.expect("value date").to_string(),
                "2025-03-05"
            );
            assert!(!item.revoked);
            let order = item
                .booking
                .objection(required, None)
                .expect("valid booking");
            let mut wire = Vec::new();
            MessageWriter::new(&mut wire)
                .write_payload(3, None, &order)
                .expect("valid objection");
            assert_eq!(wire, expected.as_bytes());
        }
        let mut booking = ReturnableDebit::from(decode::<Hidsb1>(ROW)).booking;
        booking.order_id = None;
        assert!(
            booking
                .objection(false, Some(DirectDebitReturnReason::NoMandate))
                .is_err()
        );
    }

    /// Verifies BPD filter restrictions and that the legacy inventory notice
    /// cannot be mistaken for an instruction to fetch another page.
    #[test]
    fn checks_query_and_keeps_legacy_notice_separate_from_cursor() {
        let params: Hidsbs1 = decode(b"HIDSBS:1:1:1+1+1+0+N:N:60'");
        assert!(
            DebitObjectionQuery {
                page_size: Some(1),
                ..Default::default()
            }
            .validate(&params)
            .is_err()
        );
        let mut page = ResponseSegments::new();
        page.data = parse_message(ROW).expect("wire fixture");
        page.codes
            .push(ResponseCode::new("3041".into(), "HKLWB".into()));
        let mut output = DebitObjections {
            entries: Vec::new(),
            feedback: Vec::new(),
        };
        let iban = "DE01".parse().expect("account");
        assert_eq!(
            append_page(&mut output, &mut Pages::default(), page, &iban).expect("inventory"),
            None
        );
        assert_eq!(output.entries.len(), 1);
        assert_eq!(output.feedback[0].message.code(), "3041");
        let mut wrong = ResponseSegments::new();
        wrong.data = parse_message(ROW).expect("wire fixture");
        assert!(
            append_page(
                &mut output,
                &mut Pages::default(),
                wrong,
                &"XX".parse().expect("different account")
            )
            .is_err()
        );
    }

    /// Scripted peer for a two-page inventory followed by an ID-based objection.
    #[derive(Default)]
    struct Peer(std::sync::atomic::AtomicUsize);

    impl Transport for Peer {
        type Error = std::convert::Infallible;

        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            let response = match n {
                1 => concat!(
                    "HIRMG:2:2+0010::OK'",
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIDSBS:4:1:4+1+1+0+J:J:60'",
                    "HIDSWS:5:1:4+1+1+0+N'",
                    "HIPINS:6:1:4+1+1+0+:::::HKDSB:N:HKDSW:N'",
                    "HIUPA:7:4:4+12345+4+0'",
                    "HIUPD:8:6:4+123::280:10020030+DE01+12345+1+EUR+Holder++Giro++HKDSB:1+HKDSW:1'"
                )
                .into(),
                2 => format!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:cursor'{}",
                    std::str::from_utf8(ROW).expect("ASCII fixture")
                ),
                3 => "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3010::No entries'".into(),
                4 => "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted'".into(),
                _ => panic!("unexpected request"),
            };
            if n > 1 {
                let expected = match n {
                    2 => "HKDSB:3:1+DE01:BIC1+++5'",
                    3 => "HKDSB:3:1+DE01:BIC1+++5+cursor'",
                    _ => "HKDSW:3:1++++++++++MD06++ref'",
                };
                assert!(
                    bytes
                        .windows(expected.len())
                        .any(|w| w == expected.as_bytes()),
                    "unexpected request {n}"
                );
            }
            let trailer = response.matches('\'').count() + 2;
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20250304:093000+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{response}'HNHBS:{trailer}:1+{n}'",
                response.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Exercises the signed requests, including reusing the correlated cursor.
    #[tokio::test]
    async fn objects_to_a_booking_from_the_paged_inventory() {
        let mut client = Client::new(
            Peer::default(),
            crate::dialog::DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: sec::Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("synthetic login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client.accounts().next().expect("fixture account").0;
        let inventory = client
            .direct_debit_objections(
                &id,
                &"BIC1".parse().expect("BIC"),
                DebitObjectionQuery {
                    page_size: Some(5),
                    ..Default::default()
                },
            )
            .await
            .expect("both pages");
        let [entry] = inventory
            .entries
            .try_into()
            .unwrap_or_else(|_: Vec<_>| panic!("expected one booking"));
        let feedback = client
            .object_to_direct_debit(
                &id,
                entry.booking,
                Some(DirectDebitReturnReason::DisputedAuthorizedDebit),
            )
            .await
            .expect("objection receipt");
        assert_eq!(feedback[0].message.code(), "0010");
    }
}
