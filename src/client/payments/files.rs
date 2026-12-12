//! Inventory and lifecycle of payment files submitted for release (GV C.10.6).

use jiff::civil::Date;

use super::{Pages, verification};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        business::{
            baz::{Direction, Format, Signed},
            sal::Account,
        },
        schema::layouts::{
            DateiinformationV3, KontoverbindungInternationalV1 as Kti, ZeitstempelV1,
        },
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// One bank-reported file awaiting signatures in the current account snapshot.
pub struct PendingPaymentFile {
    /// Account snapshot in which this file was reported.
    account: AccountId,
    /// Immutable original used for all plausibility checks.
    report: hi::Hibaz1,
}

impl PendingPaymentFile {
    /// Returns the original metadata and present and outstanding signatures.
    pub fn details(&self) -> &hi::Hibaz1 {
        &self.report
    }
}

/// Retains every international and domestic identifier returned for this file.
fn address(account: &Account) -> Kti {
    let n = account.national();
    let i = account.international();
    Kti {
        iban: i.map(|a| a.iban.clone()),
        bic: i.map(|a| a.bic.clone()),
        konto_depotnummer: n.map(|a| a.number.clone()),
        unterkontomerkmal: n.and_then(|a| a.subaccount.clone()),
        kreditinstitutskennung: n.map(|a| a.bank.clone()),
    }
}

/// Copies an account group into a subsequent page request.
fn copy_address(a: &Kti) -> Kti {
    Kti {
        iban: a.iban.clone(),
        bic: a.bic.clone(),
        konto_depotnummer: a.konto_depotnummer.clone(),
        unterkontomerkmal: a.unterkontomerkmal.clone(),
        kreditinstitutskennung: a.kreditinstitutskennung.clone(),
    }
}

/// Checks all comparable identifiers, requiring at least one match.
fn same_account(a: &Kti, b: &Kti) -> bool {
    let iban = a.iban.as_ref().zip(b.iban.as_ref()).map(|(x, y)| x == y);
    let national = a
        .konto_depotnummer
        .as_ref()
        .zip(b.konto_depotnummer.as_ref())
        .map(|(x, y)| {
            x == y
                && a.unterkontomerkmal == b.unterkontomerkmal
                && a.kreditinstitutskennung == b.kreditinstitutskennung
        });
    (iban == Some(true) || national == Some(true))
        && iban != Some(false)
        && national != Some(false)
        && a.bic
            .as_ref()
            .zip(b.bic.as_ref())
            .is_none_or(|(x, y)| x == y)
}

/// Copies the bank's plausibility fields; only the new execution date varies.
fn metadata(report: &hi::Hibaz1, new_execution: Option<Date>) -> DateiinformationV3 {
    let f = &report.file;
    DateiinformationV3 {
        kennzeichen_dateiformat: match f.format {
            Format::Sepa => "2",
            Format::Dtazv => "1",
        }
        .into(),
        betragssumme: f.total,
        kennzeichen_gutschrift_lastschrift: match f.direction {
            Direction::Credit => "G",
            Direction::Debit => "L",
        }
        .into(),
        anzahl_zahlungssaetze: f.payment_count.map(u64::from),
        ausfuehrungsdatum: f.execution,
        einreichername: f.submitter.clone(),
        erstellungsdatum_datei: f.created.as_ref().map(|t| ZeitstempelV1 {
            datum: t.date,
            uhrzeit: t.time,
        }),
        dateiid: f.file_id.clone(),
        hashwert: f.hash.clone(),
        ausfuehrungsdatum_neu: new_execution,
        zusatzinformationen: f.additional.clone(),
    }
}

/// Rejects a release, or a potentially releasing amendment, after deletion.
fn releasable(report: &hi::Hibaz1) -> Result<(), Error> {
    if report
        .present
        .iter()
        .flatten()
        .any(|s| s.action == Signed::Delete)
    {
        return Err(Error::Unsupported("file already has a deletion signature"));
    }
    Ok(())
}

/// Applies the BPD calendar-day limit using the German banking date.
fn lead(date: Date, max: u64) -> Result<(), Error> {
    let today = crate::client::banking_now()?.date();
    let days = today.duration_until(date).as_hours() / 24;
    if u64::try_from(days).map_or(true, |days| days > max) {
        return Err(Error::Unsupported("payment file date outside lead time"));
    }
    Ok(())
}

/// Requires an explicit correlated acceptance or completion, preserving feedback.
fn acknowledged(r: ResponseSegments) -> Result<Vec<ResponseCode>, Error> {
    if !r.data.is_empty()
        || r.codes.is_empty()
        || r.codes
            .iter()
            .any(|c| !matches!(c.message.code(), "0010" | "0020"))
    {
        return Err(Error::Protocol(
            "unconfirmed payment file order; check inventory before retrying",
        ));
    }
    Ok(r.codes)
}

impl<T: Transport> Client<T> {
    /// Lists pending payment files for one account, following bank continuations.
    pub fn list_payment_files(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<PendingPaymentFile>, Error>>> {
        self.steps.clone().run(async move {
            self.file_parameters::<hi::Hibazs1>(id, "HKBAZ")?;
            let upd = self.capabilities().account(id)?;
            let account = if let Some(n) = &upd.account {
                address(&Account::National(n.clone()))
            } else {
                self.payment_account(id).await?
            };
            let mut expected = copy_address(&account);
            if expected.iban.is_none() {
                expected.iban = self.capabilities().account(id)?.iban.clone();
            }
            let mut result = Vec::new();
            let mut pages = Pages::default();
            let mut cursor = None;
            loop {
                let response = self
                    .exchange(hk::Hkbaz1 {
                        kontoverbindung_international: copy_address(&account),
                        alle_konten: None,
                        von_datum: None,
                        bis_datum: None,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: cursor,
                    })
                    .await?;
                cursor = pages.next(&response)?;
                let empty = response.codes.iter().any(|c| c.message.code() == "3010");
                if response.data.is_empty() != empty || (empty && cursor.is_some()) {
                    return Err(Error::Protocol(
                        "missing or contradictory payment file inventory",
                    ));
                }
                for seg in response.data {
                    let report = seg.decode_as::<hi::Hibaz1>().map_err(Error::Decode)?;
                    if !same_account(&expected, &address(&report.account)) {
                        return Err(Error::Protocol(
                            "file reported for a different or unverifiable account",
                        ));
                    }
                    result.push(PendingPaymentFile {
                        account: *id,
                        report,
                    });
                }
                if cursor.is_none() {
                    return Ok(result);
                }
            }
        })
    }

    /// Deletes the identified file without authorizing or resubmitting it.
    pub fn delete_payment_file(
        &mut self,
        file: &PendingPaymentFile,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.check_payment_file(file, "HKZDL")?;
            self.file_parameters::<hi::Hizdls1>(&file.account, "HKZDL")?;
            let r = &file.report;
            acknowledged(
                self.exchange(hk::Hkzdl1 {
                    kontoverbindung_international: address(&r.account),
                    auftragsidentifikation: r.order_id.clone(),
                    dateiinformation: metadata(r, None),
                })
                .await?,
            )
        })
    }

    /// Releases the identified file unless its signature state or VOP forbids it.
    pub fn release_payment_file(
        &mut self,
        file: &PendingPaymentFile,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.check_payment_file(file, "HKZDF")?;
            let params = self.file_parameters::<hi::Hizdfs1>(&file.account, "HKZDF")?;
            verification::guard(self, "HKZDF")?;
            let r = &file.report;
            releasable(r)?;
            if let Some(d) = r.file.new_execution.or(r.file.execution) {
                lead(
                    d,
                    params
                        .parameter_zahlungsverkehrsdatei_freigeben
                        .maximale_vorlaufzeit,
                )?;
            }
            acknowledged(
                self.exchange(hk::Hkzdf1 {
                    kontoverbindung_international: address(&r.account),
                    auftragsidentifikation: r.order_id.clone(),
                    dateiinformation: metadata(r, r.file.new_execution),
                })
                .await?,
            )
        })
    }

    /// Reschedules the identified file where no paired SRZ verification is needed.
    pub fn reschedule_payment_file(
        &mut self,
        file: &PendingPaymentFile,
        date: Date,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.check_payment_file(file, "HKZDA")?;
            let params = self.file_parameters::<hi::Hizdas1>(&file.account, "HKZDA")?;
            verification::guard(self, "HKZDA")?;
            let r = &file.report;
            releasable(r)?;
            lead(
                date,
                params
                    .parameter_aendern_ausfuehrungsdatum_zahlungsverkehrsdatei
                    .maximale_vorlaufzeit,
            )?;
            acknowledged(
                self.exchange(hk::Hkzda1 {
                    kontoverbindung_international: address(&r.account),
                    auftragsidentifikation: r.order_id.clone(),
                    dateiinformation: metadata(r, Some(date)),
                })
                .await?,
            )
        })
    }

    /// Rejects non-credit files and releases with unevaluated UPD limits.
    fn check_payment_file(&self, file: &PendingPaymentFile, job: &str) -> Result<(), Error> {
        if file.report.file.format != Format::Sepa
            || file.report.file.direction != Direction::Credit
        {
            return Err(Error::Unsupported("not a SEPA credit transfer file"));
        }
        let row = self.capabilities().account(&file.account)?;
        if job != "HKZDL"
            && (row.limit.is_some()
                || row
                    .permissions
                    .iter()
                    .any(|p| p.transaction == job && p.limit.is_some()))
        {
            return Err(Error::Unsupported(
                "payment file release subject to a UPD limit",
            ));
        }
        Ok(())
    }

    /// Checks account permission, signature requirements, and the complete BPD.
    fn file_parameters<P: SegmentPayload>(&self, id: &AccountId, job: &str) -> Result<P, Error> {
        let caps = self.capabilities();
        caps.negotiate(id, job, P::TYPE, &[P::VERSION])?;
        caps.parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported("missing payment file parameters"))?
            .decode_as()
            .map_err(Error::Decode)
    }
}

#[cfg(test)]
mod tests {
    use super::{acknowledged, address, metadata, releasable, same_account};
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        field::business::encode,
        parse_message,
        segments::{hi::Hibaz1, hk::Hkzdl1},
    };

    /// Partial execution or contradictory feedback requires reconciliation.
    #[test]
    fn mixed_mutation_feedback_is_not_success() {
        for extra in ["3000", "3001", "9010"] {
            let codes = ["0020", extra].map(|s| ResponseCode::new(s.into(), "fixture".into()));
            assert!(
                acknowledged(ResponseSegments {
                    codes: codes.into(),
                    data: vec![]
                })
                .is_err()
            );
        }
    }

    /// A matching IBAN cannot override conflicting domestic account details.
    #[test]
    fn conflicting_file_account() {
        let wire = b"HIBAZ:7:1:4+IBAN:BIC:0123::056:+file+2:1,:EUR:G'";
        let report = parse_message(wire).expect("fixture")[0]
            .decode_as::<Hibaz1>()
            .expect("inventory");
        let actual = address(&report.account);
        let mut requested = address(&report.account);
        assert!(same_account(&requested, &actual));
        requested.konto_depotnummer = Some("0456".into());
        assert!(!same_account(&requested, &actual));
    }

    /// Deletion preserves the inventory data, not a reschedule or signature.
    #[test]
    fn deletion_from_signed_inventory() {
        let report=parse_message(b"HIBAZ:7:1:4+IBAN:BIC+A?+B+2:12,34:EUR:G:2:20240229:Org:20240201:101112:file:@2@AF:20240301:info+056::u::2:20240202:101112'").expect("fixture")[0].decode_as::<Hibaz1>().expect("inventory");
        assert!(releasable(&report).is_err());
        let delete = Hkzdl1 {
            kontoverbindung_international: address(&report.account),
            auftragsidentifikation: report.order_id.clone(),
            dateiinformation: metadata(&report, None),
        };
        assert_eq!(encode(&delete,3,None).expect("delete request"), b"HKZDL:3:1+IBAN:BIC+A?+B+2:12,34:EUR:G:2:20240229:Org:20240201:101112:file:@2@AF::info'");
    }
}
