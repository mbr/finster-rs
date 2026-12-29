//! Account-scoped inventory and order status reads.

use super::{
    AccountId, AngabenZuEmpfaengerkontenV1, Client, Duration, Error, Instant, InstantStatus,
    PainFormats, PreparedTransfer, RecallDetails, ReportFormats, ResponseSegments, ScheduledBatch,
    ScheduledDetails, ScheduledTransfer, SegmentPayload, Transport, account_matches, check_delay,
    check_descriptor, has_code, hi, hk, kti, rows,
};
use crate::client::{operation::Operation, payments::reports};

/// Sets the complete set of negotiated payment descriptors on every page.
fn pain(formats: &[String]) -> PainFormats {
    PainFormats {
        sepa_descriptor: formats.to_vec(),
    }
}

/// Validates a bank's optional document against the negotiated return formats.
fn optional_file(
    formats: &[String],
    descriptor: Option<&str>,
    file: Option<&[u8]>,
) -> Result<(), Error> {
    if let Some(descriptor) = descriptor {
        check_descriptor(formats, descriptor)?;
    }
    require_descriptor(descriptor, file)
}

/// Rejects an unlabeled file without interpreting its contents.
fn require_descriptor(descriptor: Option<&str>, file: Option<&[u8]>) -> Result<(), Error> {
    if file.is_some() && descriptor.is_none() {
        return Err(Error::Protocol("payment file without descriptor"));
    }
    Ok(())
}

/// Distinguishes empty or pending status from a missing response.
fn status<R: SegmentPayload>(
    response: ResponseSegments,
    pending: &[&str],
) -> Result<InstantStatus<R>, Error> {
    let mut items = rows(&response)?;
    if ["3040", "3000", "3001"]
        .iter()
        .any(|code| has_code(&response, code))
        || items.len() > 1
        || items.is_empty() && !pending.iter().any(|c| has_code(&response, c))
    {
        return Err(Error::Protocol("invalid instant status cardinality"));
    }
    Ok(InstantStatus {
        details: items.pop(),
        feedback: response.codes,
    })
}

/// Interprets 3010 on a batch as absence of the report, not necessarily absence of order metadata.
fn batch_status(response: ResponseSegments) -> Result<InstantStatus<hi::Hiiss1>, Error> {
    let no_report = has_code(&response, "3010");
    let result = status::<hi::Hiiss1>(response, &["3010", "3047", "3048", "3070"])?;
    if no_report
        && result
            .details
            .as_ref()
            .is_some_and(|r| r.payment_status_report.is_some())
    {
        return Err(Error::Protocol("contradictory batch status report"));
    }
    Ok(result)
}

impl<T: Transport> Client<T> {
    /// Lists prepared single payments with their original bank-issued skeletons.
    pub fn prepared_transfers(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<PreparedTransfer>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.inventory_account(id, "HKCVB", "HICVBS", &[1]).await?;
            self.inventory_parameter::<hi::Hicvbs1>()?;
            let formats = self.inventory_formats(Vec::new(), &["pain.001."])?;
            let rows: Vec<hi::Hicvb1> = self
                .inventory_pages(
                    |token| hk::Hkcvb1 {
                        kontoverbindung_international: kti(&account),
                        unterstuetzte_sepa_pain_messages: pain(&formats),
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    },
                    false,
                    |r: &hi::Hicvb1| {
                        account_matches(&r.kontoverbindung_international, &account)?;
                        check_descriptor(&formats, &r.sepa_descriptor)
                    },
                )
                .await?;
            Ok(rows
                .into_iter()
                .map(|r| PreparedTransfer(r, self.inventory_source(*id)))
                .collect())
        })
    }

    /// Lists scheduled single payments with their original order data and permissions.
    pub fn scheduled_transfers(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<ScheduledTransfer>, Error>>> {
        self.steps.clone().run(async move {
            let (account, version) = self
                .inventory_account(id, "HKCSB", "HICSBS", &[1, 2])
                .await?;
            let local = if version == 2 {
                self.inventory_parameter::<hi::Hicsbs2>()?
                    .parameter_bestand_terminierter_sepaueberweisungen
                    .unterstuetzte_sepadatenformate
            } else {
                self.inventory_parameter::<hi::Hicsbs1>()?;
                Vec::new()
            };
            let formats = self.inventory_formats(local, &["pain.001."])?;
            macro_rules! read {
                ($request:ident,$answer:ident,$variant:ident) => {{
                    let rows: Vec<hi::$answer> = self
                        .inventory_pages(
                            |token| hk::$request {
                                kontoverbindung_international: kti(&account),
                                unterstuetzte_sepa_pain_messages: pain(&formats),
                                von_datum: None,
                                bis_datum: None,
                                maximale_anzahl_eintraege: None,
                                aufsetzpunkt: token,
                            },
                            false,
                            |r: &hi::$answer| {
                                account_matches(&r.kontoverbindung_international, &account)?;
                                check_descriptor(&formats, &r.sepa_descriptor)
                            },
                        )
                        .await?;
                    Ok(rows
                        .into_iter()
                        .map(|r| {
                            ScheduledTransfer(
                                ScheduledDetails::$variant(r),
                                self.inventory_source(*id),
                            )
                        })
                        .collect())
                }};
            }
            if version == 2 {
                read!(Hkcsb2, Hicsb2, Status)
            } else {
                read!(Hkcsb1, Hicsb1, Flags)
            }
        })
    }

    /// Lists scheduled batch summaries; individual transfers are not part of this inventory.
    pub fn scheduled_transfer_batches(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<ScheduledBatch>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.inventory_account(id, "HKCMB", "HICMBS", &[1]).await?;
            self.inventory_parameter::<hi::Hicmbs1>()?;
            let rows: Vec<hi::Hicmb1> = self
                .inventory_pages(
                    |token| hk::Hkcmb1 {
                        kontoverbindung_international: kti(&account),
                        von_datum: None,
                        bis_datum: None,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    },
                    false,
                    |r: &hi::Hicmb1| account_matches(&r.kontoverbindung_international, &account),
                )
                .await?;
            Ok(rows
                .into_iter()
                .map(|r| ScheduledBatch(r, self.inventory_source(*id)))
                .collect())
        })
    }

    /// Lists the bank's permitted recipient accounts for this ordering account.
    pub fn transfer_recipients(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<AngabenZuEmpfaengerkontenV1>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.inventory_account(id, "HKCUB", "HICUBS", &[1]).await?;
            self.inventory_parameter::<hi::Hicubs1>()?;
            let rows: Vec<hi::Hicub1> = self
                .inventory_pages(
                    |token| hk::Hkcub1 {
                        kontoverbindung_international: kti(&account),
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    },
                    true,
                    |r: &hi::Hicub1| account_matches(&r.kontoverbindung_international, &account),
                )
                .await?;
            Ok(rows
                .into_iter()
                .flat_map(|r| r.angaben_zu_empfaengerkonten)
                .collect())
        })
    }

    /// Retrieves original batch data and cancellation references without initiating a recall.
    pub fn recall_details(
        &mut self,
        id: &AccountId,
        order_id: &str,
    ) -> Operation<impl Future<Output = Result<RecallDetails, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.inventory_account(id, "HKCTD", "HICTDS", &[1]).await?;
            let formats = self.inventory_formats(
                self.inventory_parameter::<hi::Hictds1>()?
                    .parameter_auftragsdetails_fuer_ctransaktionen
                    .unterstuetzte_sepadatenformate,
                &["pain.001.", "pain.008."],
            )?;
            let pages: Vec<hi::Hictd1> = self
                .inventory_pages(
                    |token| hk::Hkctd1 {
                        auftragsidentifikation: order_id.to_owned(),
                        kontoverbindung_international: kti(&account),
                        unterstuetzte_sepa_pain_messages: pain(&formats),
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    },
                    true,
                    |r: &hi::Hictd1| {
                        account_matches(&r.kontoverbindung_international, &account)?;
                        check_descriptor(&formats, &r.sepa_descriptor)?;
                        if r.auftragsidentifikation != order_id {
                            return Err(Error::Protocol("batch detail order ID mismatch"));
                        }
                        Ok(())
                    },
                )
                .await?;
            if pages.is_empty() {
                return Err(Error::Protocol("no recallable order details"));
            }
            Ok(RecallDetails {
                id: *id,
                iban: account.iban,
                order_id: order_id.to_owned(),
                pages,
            })
        })
    }

    /// Returns the bank's minimum wait after a submission or prior status inquiry
    /// before calling [`Self::instant_transfer_status`].
    pub fn instant_transfer_status_delay(&self) -> Result<Duration, Error> {
        let params = self
            .inventory_parameter::<hi::Hiipss1>()?
            .parameter_sepainstant_payment_status;
        Ok(Duration::from_secs(params.mindestwartezeit))
    }

    /// Queries one instant transfer after the required wait.
    ///
    /// Measure `since` from submission or the preceding inquiry.
    /// The bank may return a different order ID in the status details.
    /// Any attached payment file is returned unchanged. Check its descriptor
    /// before parsing it: the bank may use a format not listed in the inquiry.
    pub fn instant_transfer_status(
        &mut self,
        id: &AccountId,
        order_id: &str,
        since: Instant,
    ) -> Operation<impl Future<Output = Result<InstantStatus<hi::Hiips1>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.inventory_account(id, "HKIPS", "HIIPSS", &[1]).await?;
            let p = self
                .inventory_parameter::<hi::Hiipss1>()?
                .parameter_sepainstant_payment_status;
            check_delay(since, Duration::from_secs(p.mindestwartezeit))?;
            let formats =
                self.inventory_formats(p.unterstuetzte_sepadatenformate, &["pain.001."])?;
            let response = self
                .exchange(hk::Hkips1 {
                    kontoverbindung_international: kti(&account),
                    unterstuetzte_sepa_pain_messages: pain(&formats),
                    auftragsidentifikation: order_id.to_owned(),
                })
                .await?;
            if has_code(&response, "3010") && !response.data.is_empty() {
                return Err(Error::Protocol("contradictory instant status"));
            }
            let result = status::<hi::Hiips1>(response, &["3010", "3045", "3070"])?;
            if let Some(r) = &result.details {
                // Deutsche Bank can return a different order ID in `HIIPS`.
                // Correlate the single result by its `HKIPS` segment reference
                // and account, and preserve the ID the bank supplied.
                account_matches(&r.kontoverbindung_international, &account)?;
                // Deutsche Bank can return an unrequested descriptor. The
                // status is a separate `HIIPS` field, not part of the XML.
                require_descriptor(r.sepa_descriptor.as_deref(), r.sepa_pain_message.as_deref())?;
            }
            Ok(result)
        })
    }

    /// Queries one instant batch, observing the wait since submission or the preceding inquiry.
    /// For a future-dated batch the caller must also observe the execution date in bank feedback.
    pub fn instant_batch_status(
        &mut self,
        id: &AccountId,
        order_id: &str,
        since: Instant,
    ) -> Operation<impl Future<Output = Result<InstantStatus<hi::Hiiss1>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.inventory_account(id, "HKISS", "HIISSS", &[1]).await?;
            let p = self
                .inventory_parameter::<hi::Hiisss1>()?
                .parameter_sepainstant_payment_sammelzahlung_status;
            check_delay(
                since,
                Duration::from_secs(60 * p.mindestwartezeit_sammelzahlung),
            )?;
            let formats =
                self.inventory_formats(p.unterstuetzte_sepadatenformate, &["pain.001."])?;
            let reports = select_reports(&p.unterstuetze_payment_status_report_datenformate)?;
            let response = self
                .exchange(hk::Hkiss1 {
                    kontoverbindung_international: kti(&account),
                    unterstuetze_payment_status_reports: ReportFormats {
                        payment_status_report_descriptor: reports.clone(),
                    },
                    unterstuetzte_sepa_pain_messages: pain(&formats),
                    auftragsidentifikation: order_id.to_owned(),
                })
                .await?;
            let result = batch_status(response)?;
            if let Some(r) = &result.details {
                account_matches(&r.kontoverbindung_international, &account)?;
                if r.auftragsidentifikation != order_id {
                    return Err(Error::Protocol("instant batch ID mismatch"));
                }
                optional_file(
                    &formats,
                    r.sepa_descriptor.as_deref(),
                    r.sepa_pain_message.as_deref(),
                )?;
                validate_report(
                    &reports,
                    r.payment_status_report_descriptor.as_deref(),
                    r.payment_status_report.as_deref(),
                )?;
            }
            Ok(result)
        })
    }
}

/// Validates the complete report without replacing the original reply bytes.
fn validate_report(
    formats: &[String],
    descriptor: Option<&str>,
    data: Option<&[u8]>,
) -> Result<(), Error> {
    optional_file(formats, descriptor, data)?;
    if let (Some(format), Some(data)) = (descriptor, data) {
        for group in reports::reader(format, data)?.records() {
            group.map_err(reports::invalid_report)?;
        }
    }
    Ok(())
}

/// Splits the BPD report list into supported namespaces for the request DEG.
fn select_reports(advertised: &str) -> Result<Vec<String>, Error> {
    let formats: Vec<_> = advertised
        .split(';')
        .filter(|s| reports::report_format(s))
        .map(str::to_owned)
        .collect();
    if formats.is_empty() {
        return Err(Error::Unsupported(
            "no supported payment status report format",
        ));
    }
    Ok(formats)
}

#[cfg(test)]
mod tests {
    use buchfink::pain002::Version;

    use super::{ResponseSegments, hi, select_reports, status, validate_report};
    use crate::{dialog::request::ResponseCode, parse_message};

    /// The status response may request another inquiry without returning payment data.
    #[test]
    fn pending_status_is_not_a_page_or_a_completed_payment() {
        let pending = || ResponseCode::new("3047".into(), "pending".into());
        let result = status::<hi::Hiiss1>(
            ResponseSegments {
                data: Vec::new(),
                codes: vec![pending()],
            },
            &["3047"],
        )
        .expect("follow-up instruction");
        assert!(result.details.is_none());
        assert_eq!(result.feedback[0].message.code(), "3047");
        let bad = ResponseSegments {
            data: Vec::new(),
            codes: vec![pending(), ResponseCode::new("3040".into(), String::new())],
        };
        assert!(status::<hi::Hiiss1>(bad, &["3047"]).is_err());
        let data = parse_message(b"HIISS:5:1:4+DE02120300000000202051:BYLADEM1001+++++order-7+4'")
            .expect("bank reply");
        assert!(
            super::batch_status(ResponseSegments {
                data,
                codes: vec![ResponseCode::new("3010".into(), String::new())]
            })
            .expect("batch metadata without report")
            .details
            .is_some()
        );
    }

    /// Batch status advertises individual report versions, not a joined string or a pain.001.
    #[test]
    fn report_format_list_is_separate_from_order_formats() {
        let old = Version::V03.namespace();
        let current = Version::V10.namespace();
        let formats = select_reports(&format!("{old};urn:iso:pain.001.001.03;{current}"))
            .expect("report versions");
        assert_eq!(formats, [old, current]);
        assert!(select_reports(&format!("{old}:garbage")).is_err());
        assert!(select_reports("urn:iso:std:iso:20022:tech:xsd:pain.002.001.99").is_err());
        let xml = format!(
            r#"<Document xmlns="{current}"><CstmrPmtStsRpt>
            <OrgnlGrpInfAndSts><OrgnlMsgId>M</OrgnlMsgId></OrgnlGrpInfAndSts>
            </CstmrPmtStsRpt></Document>"#
        );
        let data = Some(xml.as_bytes());
        validate_report(&formats, Some(current), data).expect("matching report");
        assert!(validate_report(&formats, Some(old), data).is_err());
        assert!(validate_report(&formats, None, data).is_err());
        assert!(validate_report(&formats, Some(current), Some((xml + "!").as_bytes())).is_err());
    }
}
