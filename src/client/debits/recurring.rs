//! Bank-managed recurring single SEPA collections.

use jiff::civil::Date;

use super::{
    Pages,
    document::{Instrument, Pain008},
    receipt,
};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        operation::Operation,
        payments::transfers::{checked_change, deletion_disposition},
    },
    field::{
        business::transactions::{ChangedOrder, OrderReceipt},
        schema::{
            codes::ScheduleUnit,
            layouts::{
                AussetzungV3, KontoverbindungInternationalV1,
                ParameterSepadauereinzellastschriftAendernV1,
                ParameterSepadauereinzellastschriftAussetzenV1,
                SepadauereinzellastschriftdetailsV1, UnterstuetzteSepaPainMessagesV1,
            },
        },
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// Bank confirmation together with the referenced status and corrections.
pub struct RecurringDebitReceipt<R> {
    /// Typed identification returned for the requested operation.
    pub confirmation: R,
    /// Original feedback including corrections to date or other fields.
    pub feedback: Vec<crate::dialog::request::ResponseCode>,
}

/// Distinguishes the next execution from later snapshots across all pages.
#[derive(Clone, Copy)]
enum Snapshot {
    /// Ordinary inventory does not report queued changes.
    Inventory,
    /// The first pending-query row describes the next execution.
    Next {
        /// Later changes or suspensions could restore the old payment details.
        has_pending: bool,
    },
    /// A later snapshot is not the basis for an immediate mutation.
    Future,
}

/// One inventory state, suitable for returning the original document unchanged.
pub struct RecurringDebit {
    /// Position in the complete inventory or pending-change response.
    snapshot: Snapshot,
    /// Account snapshot and dialog position after the complete retrieval.
    source: (AccountId, u32),
    /// Bank's creditor account.
    account: KontoverbindungInternationalV1,
    /// Verified single collection, retaining the exact original bytes.
    document: Pain008,
    /// Bank's order identifier, if issued.
    order_id: Option<String>,
    /// Dates and execution rhythm at this point in the inventory.
    schedule: SepadauereinzellastschriftdetailsV1,
    /// Suspension applicable to this state.
    suspension: Option<AussetzungV3>,
}

impl RecurringDebit {
    /// Returns the creditor account carried by the inventory segment.
    pub fn account(&self) -> &KontoverbindungInternationalV1 {
        &self.account
    }
    /// Returns the verified mandate document with the original bytes.
    pub fn document(&self) -> &Pain008 {
        &self.document
    }
    /// Returns the bank-assigned identifier when present.
    pub fn order_id(&self) -> Option<&str> {
        self.order_id.as_deref()
    }
    /// Returns the schedule for this inventory state.
    pub fn schedule(&self) -> &SepadauereinzellastschriftdetailsV1 {
        &self.schedule
    }
    /// Returns the suspension, if present.
    pub fn suspension(&self) -> Option<&AussetzungV3> {
        self.suspension.as_ref()
    }
}

/// Requires a single collection on the outer FinTS creditor account.
fn validate_collection(
    account: &KontoverbindungInternationalV1,
    doc: &Pain008,
) -> Result<(), Error> {
    let m = doc.metadata();
    if m.instrument == Instrument::Card
        || m.count != 1
        || account.iban.as_ref() != Some(&m.creditor.iban)
        || account.bic.as_ref() != Some(&m.creditor.bic)
    {
        return Err(Error::Protocol(
            "recurring debit requires a single matching creditor collection",
        ));
    }
    Ok(())
}

/// Compares the complete collections after removing only permitted differences.
fn editable_changes(
    original: &Pain008,
    replacement: &Pain008,
    p: &ParameterSepadauereinzellastschriftAendernV1,
) -> bool {
    if original.xml() == replacement.xml() {
        return true;
    }
    let (Ok((mut header, mut group)), Ok((new_header, new_group))) =
        (original.group(), replacement.group())
    else {
        return false;
    };
    let ([tx], [new_tx]) = (
        group.transactions.as_mut_slice(),
        new_group.transactions.as_slice(),
    ) else {
        return false;
    };
    if p.betrag_aenderbar {
        // Both totals already reconcile with the sole transaction.
        header.control_sum = new_header.control_sum;
        group.control_sum = new_group.control_sum;
        tx.amount = new_tx.amount;
    }
    if p.name_zahlungspflichtiger_aenderbar
        && let (Some(debtor), Some(new)) = (&mut tx.debtor, &new_tx.debtor)
    {
        debtor.name.clone_from(&new.name);
    }
    if p.kontoverbindung_zahlungspflichtiger_aenderbar {
        if let (Some(account), Some(new)) = (&mut tx.debtor_account, &new_tx.debtor_account) {
            account.id.clone_from(&new.id);
        }
        if let (Some(agent), Some(new)) = (&mut tx.debtor_agent, &new_tx.debtor_agent) {
            agent.institution.bic.clone_from(&new.institution.bic);
        }
    }
    if p.verwendungszweck_aenderbar {
        tx.remittance.clone_from(&new_tx.remittance);
    }
    header == new_header && group == new_group
}

/// Converts an inventory state while binding it to the dialog which returned it.
trait InventoryRecord: SegmentPayload {
    /// Validates the collection document and retains the bank's identification.
    fn into_entry(self, source: (AccountId, u32)) -> Result<RecurringDebit, Error>;
}

/// Projects the common data carried by inventory and pending-change replies.
macro_rules! recurring_row {
    ($row:ty) => {
        impl InventoryRecord for $row {
            fn into_entry(self, source: (AccountId, u32)) -> Result<RecurringDebit, Error> {
                let row = self;
                let document = Pain008::parse(row.sepa_pain_message, row.sepa_descriptor)
                    .map_err(|_| Error::Protocol("invalid recurring collection document"))?;
                validate_collection(&row.kontoverbindung_international, &document)?;
                Ok(RecurringDebit {
                    snapshot: Snapshot::Inventory,
                    source,
                    account: row.kontoverbindung_international,
                    document,
                    order_id: row.auftragsidentifikation,
                    schedule: row.sepadauereinzellastschriftdetails,
                    suspension: row.aussetzung,
                })
            }
        }
    };
}
recurring_row!(hi::Hiddb1);
recurring_row!(hi::Hidda1);

/// Checks encoded fixed-width BPD choices, where zero allows all choices.
fn contains_choice(choices: &str, width: usize, n: u64) -> bool {
    let choices = choices.as_bytes();
    let wanted = format!("{n:0width$}");
    choices.len().is_multiple_of(width)
        && choices.iter().all(u8::is_ascii_digit)
        && ((choices.len() == width && choices.iter().all(|b| *b == b'0'))
            || choices.chunks_exact(width).any(|s| s == wanted.as_bytes()))
}

/// Checks the schedule against the rhythms offered for this operation.
fn supports_schedule(
    s: &SepadauereinzellastschriftdetailsV1,
    months: &str,
    month_days: &str,
    weeks: Option<&str>,
    weekdays: Option<&str>,
) -> bool {
    match s.zeiteinheit {
        ScheduleUnit::Month => {
            (1..=12).contains(&s.turnus)
                && matches!(s.ausfuehrungstag, 1..=30 | 97..=99)
                && contains_choice(months, 2, s.turnus)
                && contains_choice(month_days, 2, s.ausfuehrungstag)
        }
        ScheduleUnit::Week => {
            (1..=52).contains(&s.turnus)
                && (1..=7).contains(&s.ausfuehrungstag)
                && weeks.is_some_and(|w| contains_choice(w, 2, s.turnus))
                && weekdays.is_some_and(|w| contains_choice(w, 1, s.ausfuehrungstag))
        }
    }
}

/// Copies the international-only account selector onto the next inventory page.
fn self_contained_kti(a: &KontoverbindungInternationalV1) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: a.iban.clone(),
        bic: a.bic.clone(),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    }
}

/// Builds the KTI and ties its IBAN to the account-specific UPD.
fn creditor(
    account: &crate::field::business::sal::International,
) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: Some(account.iban.clone()),
        bic: Some(account.bic.clone()),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    }
}

impl<T: Transport> Client<T> {
    /// Rejects foreign inventory handles and negotiates the job before exchange.
    fn recurring_parameter<P: SegmentPayload>(
        &self,
        id: &AccountId,
        account: &KontoverbindungInternationalV1,
        job: &'static str,
    ) -> Result<P, Error> {
        let caps = self.capabilities();
        caps.negotiate(id, job, P::TYPE, &[1])?;
        if account.iban.is_none() || caps.account(id)?.iban != account.iban {
            return Err(Error::Protocol("recurring debit account mismatch"));
        }
        self.debit_parameter::<P>()
    }

    /// Retrieves the bank's next execution state for all or one recurring debit.
    pub fn recurring_debits(
        &mut self,
        id: &AccountId,
        account: &crate::field::business::sal::International,
        order: Option<&str>,
    ) -> Operation<impl Future<Output = Result<Vec<RecurringDebit>, Error>>> {
        self.steps.clone().run(async move {
            let account = creditor(account);
            let p: hi::Hiddbs1 = self.recurring_parameter(id, &account, "HKDDB")?;
            let formats = self.recurring_formats(
                p.parameter_sepadauereinzellastschriftbestand
                    .unterstuetzte_sepadatenformate,
            )?;
            self.recurring_pages::<_, hi::Hiddb1, _>(*id, &account, &formats, order, |cursor| {
                hk::Hkddb1 {
                    kontoverbindung_international: self_contained_kti(&account),
                    unterstuetzte_sepa_pain_messages: UnterstuetzteSepaPainMessagesV1 {
                        sepa_descriptor: formats.sepa_descriptor.clone(),
                    },
                    auftragsidentifikation: order.map(str::to_owned),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: cursor,
                }
            })
            .await
        })
    }

    /// Retrieves the next state followed by each pending amendment or suspension.
    pub fn recurring_debit_pending_changes(
        &mut self,
        id: &AccountId,
        account: &crate::field::business::sal::International,
        order: &str,
    ) -> Operation<impl Future<Output = Result<Vec<RecurringDebit>, Error>>> {
        self.steps.clone().run(async move {
            let account = creditor(account);
            let p: hi::Hiddas1 = self.recurring_parameter(id, &account, "HKDDA")?;
            let formats = self.recurring_formats(
                p.parameter_sepadauereinzellastschriftaenderungsvormerkungen
                    .unterstuetzte_sepadatenformate,
            )?;
            self.recurring_pages::<_, hi::Hidda1, _>(
                *id,
                &account,
                &formats,
                Some(order),
                |cursor| hk::Hkdda1 {
                    kontoverbindung_international: self_contained_kti(&account),
                    unterstuetzte_sepa_pain_messages: UnterstuetzteSepaPainMessagesV1 {
                        sepa_descriptor: formats.sepa_descriptor.clone(),
                    },
                    auftragsidentifikation: order.into(),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: cursor,
                },
            )
            .await
        })
    }

    /// Intersects the advertised inventory formats with the local XML decoder.
    fn recurring_formats(
        &self,
        local: Vec<String>,
    ) -> Result<UnterstuetzteSepaPainMessagesV1, Error> {
        let formats: Vec<_> = self
            .debit_formats(local)?
            .into_iter()
            .filter(|s| super::document::SUPPORTED_DESCRIPTORS.contains(&s.as_str()))
            .collect();
        if formats.is_empty() {
            return Err(Error::Unsupported("no supported recurring debit schema"));
        }
        Ok(UnterstuetzteSepaPainMessagesV1 {
            sepa_descriptor: formats,
        })
    }

    /// Decodes referenced inventory rows in bank order across continuation pages.
    async fn recurring_pages<Q: SegmentPayload, R: InventoryRecord, F: Fn(Option<String>) -> Q>(
        &mut self,
        id: AccountId,
        account: &KontoverbindungInternationalV1,
        formats: &UnterstuetzteSepaPainMessagesV1,
        order: Option<&str>,
        request: F,
    ) -> Result<Vec<RecurringDebit>, Error> {
        let mut pages = Pages::default();
        let mut cursor = None;
        let mut rows = Vec::new();
        loop {
            let response = self.exchange(request(cursor)).await?;
            for seg in &response.data {
                let row = seg
                    .decode_as::<R>()
                    .map_err(Error::Decode)?
                    .into_entry((id, self.dialog.message_number()))?;
                if row.account.iban != account.iban
                    || row.account.bic != account.bic
                    || !row.document.is_supported_by(&formats.sepa_descriptor)
                    || matches!((order,row.order_id()),(Some(a),Some(b)) if a!=b)
                {
                    return Err(Error::Protocol(
                        "unexpected recurring debit inventory entry",
                    ));
                }
                rows.push(row);
            }
            cursor = pages.next(&response)?;
            if cursor.is_none() {
                let has_pending = rows.len() > 1;
                for (index, row) in rows.iter_mut().enumerate() {
                    row.source.1 = self.dialog.message_number();
                    if R::TYPE == hi::Hidda1::TYPE {
                        row.snapshot = if index == 0 {
                            Snapshot::Next { has_pending }
                        } else {
                            Snapshot::Future
                        };
                    }
                }
                return Ok(rows);
            }
        }
    }

    /// Creates a bank-managed recurring collection, returning its identifier if issued.
    pub fn create_recurring_debit(
        &mut self,
        id: &AccountId,
        document: &Pain008,
        schedule: SepadauereinzellastschriftdetailsV1,
    ) -> Operation<impl Future<Output = Result<RecurringDebitReceipt<OrderReceipt>, Error>>> {
        self.steps.clone().run(async move {
            let m = document.metadata();
            let account = creditor(&m.creditor);
            validate_collection(&account, document)?;
            let p = self
                .recurring_parameter::<hi::Hiddes1>(id, &account, "HKDDE")?
                .parameter_sepadauereinzellastschrift_einrichten;
            check_window(
                check_dates(&schedule)?,
                p.minimale_vorlaufzeit,
                p.maximale_vorlaufzeit,
            )?;
            let instrument = match m.instrument {
                Instrument::Core => "CORE",
                Instrument::Cor1 => "COR1",
                Instrument::B2b => "B2B",
                Instrument::Card => return Err(Error::Unsupported("card recurring debit")),
            };
            if !p
                .unterstuetzte_sepalastschriftarten
                .split(';')
                .any(|s| s == instrument)
                || !purposes_allowed(document, p.zulaessige_purpose_codes.as_deref())
                || !document.is_supported_by(&self.debit_formats(p.unterstuetzte_sepadatenformate)?)
                || !supports_schedule(
                    &schedule,
                    &p.turnus_in_monaten,
                    &p.ausfuehrungstage_pro_monat,
                    p.turnus_in_wochen.as_deref(),
                    p.ausfuehrungstage_pro_woche.as_deref(),
                )
            {
                return Err(Error::Unsupported(
                    "unsupported recurring collection parameters",
                ));
            }
            let r = self
                .exchange(hk::Hkdde1 {
                    kontoverbindung_international: account,
                    sepa_descriptor: m.descriptor.clone(),
                    sepa_pain_message: document.xml().to_vec(),
                    sepadauereinzellastschriftdetails: schedule,
                })
                .await?;
            Ok(RecurringDebitReceipt {
                confirmation: self.confirm_mutation(receipt::<hi::Hidde1>(&r))?.0,
                feedback: r.codes,
            })
        })
    }

    /// Rejects stale handles and future snapshots used for immediate changes.
    fn require_current_debit(
        &self,
        id: &AccountId,
        row: &RecurringDebit,
        effective: Option<Date>,
    ) -> Result<(), Error> {
        if effective.is_none() && matches!(row.snapshot, Snapshot::Future) {
            return Err(Error::Unsupported(
                "future debit state cannot identify the next execution",
            ));
        }
        if row.source != (*id, self.dialog.message_number())
            || self.capabilities().account(id).is_err()
        {
            return Err(Error::Protocol(
                "refresh recurring debit inventory before mutation",
            ));
        }
        Ok(())
    }

    /// Suspends a freshly retrieved recurring debit without rebuilding its mandate.
    pub fn suspend_recurring_debit(
        &mut self,
        id: &AccountId,
        row: RecurringDebit,
        effective: Option<Date>,
        suspension: AussetzungV3,
    ) -> Operation<impl Future<Output = Result<RecurringDebitReceipt<ChangedOrder>, Error>>> {
        self.steps.clone().run(async move {
            self.require_current_debit(id, &row, effective)?;
            let p = self
                .recurring_parameter::<hi::Hiddus1>(id, &row.account, "HKDDU")?
                .parameter_sepadauereinzellastschrift_aussetzen;
            if let Some(day) = effective {
                check_window(day, p.minimale_vorlaufzeit, p.maximale_vorlaufzeit)?;
            }
            if row.order_id.is_none()
                || effective.is_some() && p.anzahl_terminierter_aussetzungen == 0
                || !supports_suspension(&p, &row.schedule, &suspension)
                || !row
                    .document
                    .is_supported_by(&self.debit_formats(p.unterstuetzte_sepadatenformate)?)
            {
                return Err(Error::Unsupported("unsupported recurring debit suspension"));
            }
            let r = self
                .exchange(hk::Hkddu1 {
                    kontoverbindung_international: row.account,
                    sepa_descriptor: row.document.metadata().descriptor.clone(),
                    sepa_pain_message: row.document.xml().to_vec(),
                    ausfuehrungsdatum: effective,
                    auftragsidentifikation: row.order_id.clone(),
                    sepadauereinzellastschriftdetails: row.schedule,
                    aussetzung: suspension,
                })
                .await?;
            Ok(RecurringDebitReceipt {
                confirmation: self
                    .confirm_mutation(receipt::<hi::Hiddu1>(&r).and_then(|ack| {
                        checked_change(ack.0, row.order_id.as_deref(), &r.codes)
                    }))?,
                feedback: r.codes,
            })
        })
    }

    /// Cancels an inventory state using the bank's identification policy.
    pub fn cancel_recurring_debit(
        &mut self,
        id: &AccountId,
        row: RecurringDebit,
        effective: Option<Date>,
    ) -> Operation<impl Future<Output = Result<RecurringDebitReceipt<()>, Error>>> {
        self.steps.clone().run(async move {
            self.require_current_debit(id, &row, effective)?;
            let p = self
                .recurring_parameter::<hi::Hiddls1>(id, &row.account, "HKDDL")?
                .parameter_sepadauereinzellastschrift_loeschen;
            if let Some(day) = effective {
                check_window(day, p.minimale_vorlaufzeit, p.maximale_vorlaufzeit)?;
                if !is_execution(&row.schedule, day) {
                    return Err(Error::Unsupported("deletion date not an execution day"));
                }
            }
            if effective.is_some() && !p.loeschung_terminierbar {
                return Err(Error::Unsupported("scheduled recurring debit deletion"));
            }
            let data = p.senden_der_auftragsdaten_erforderlich || row.order_id.is_none();
            if data
                && !row
                    .document
                    .is_supported_by(&self.debit_formats(p.unterstuetzte_sepadatenformate)?)
            {
                return Err(Error::Unsupported(
                    "bank does not accept inventory schema for deletion",
                ));
            }
            let r = self
                .exchange(hk::Hkddl1 {
                    kontoverbindung_international: row.account,
                    sepa_descriptor: data.then(|| row.document.metadata().descriptor.clone()),
                    sepa_pain_message: data.then(|| row.document.xml().to_vec()),
                    ausfuehrungsdatum: effective,
                    auftragsidentifikation: row.order_id.clone(),
                    sepadauereinzellastschriftdetails: row.schedule,
                })
                .await?;
            self.confirm_mutation(deletion_disposition(&r, &[]))?;
            Ok(RecurringDebitReceipt {
                confirmation: (),
                feedback: r.codes,
            })
        })
    }
}

/// Projects the virtual date into a comparable tuple without calendar normalization.
fn date_key(d: &crate::field::schema::VirtualDate) -> (u16, u8, u8) {
    (d.year, d.month, d.day)
}

impl<T: Transport> Client<T> {
    /// Replaces the collection and optionally changes its execution schedule.
    ///
    /// Only changes to the amount and its totals, debtor name, IBAN and BIC,
    /// and remittance are supported, each subject to the bank's permissions.
    /// Keep all other document fields, including mandate and message IDs, intact.
    ///
    /// When changes can be queued, supply the sole state returned by
    /// [`Self::recurring_debit_pending_changes`] for immediate amendment.
    /// Later snapshots require separate review and prevent immediate amendment.
    pub fn amend_recurring_debit(
        &mut self,
        id: &AccountId,
        row: RecurringDebit,
        replacement: Option<&Pain008>,
        schedule: Option<SepadauereinzellastschriftdetailsV1>,
        effective: Option<Date>,
    ) -> Operation<impl Future<Output = Result<RecurringDebitReceipt<ChangedOrder>, Error>>> {
        self.steps.clone().run(async move {
            self.require_current_debit(id, &row, effective)?;
            let p = self
                .recurring_parameter::<hi::Hiddns1>(id, &row.account, "HKDDN")?
                .parameter_sepadauereinzellastschrift_aendern;
            if effective.is_none() {
                match row.snapshot {
                    Snapshot::Inventory
                        if p.anzahl_terminierter_aenderungen > 0
                            || self.capabilities().parameters("HIDDAS").next().is_some() =>
                    {
                        return Err(Error::Unsupported(
                            "retrieve pending debit changes before amendment",
                        ));
                    }
                    Snapshot::Next { has_pending: true } => {
                        return Err(Error::Unsupported(
                            "review pending debit changes before amendment",
                        ));
                    }
                    _ => (),
                }
            }
            let replacement = replacement.unwrap_or(&row.document);
            if let Some(day) = effective {
                check_window(day, p.minimale_vorlaufzeit, p.maximale_vorlaufzeit)?;
            }
            if let Some(s) = &schedule {
                let first = check_dates(s)?;
                if date_key(&s.erstmals_ausfuehren_am)
                    != date_key(&row.schedule.erstmals_ausfuehren_am)
                {
                    check_window(first, p.minimale_vorlaufzeit, p.maximale_vorlaufzeit)?;
                }
            }
            validate_collection(&row.account, replacement)?;
            if !editable_changes(&row.document, replacement, &p) {
                return Err(Error::Unsupported("restricted changes to collection XML"));
            }
            if row.order_id.is_none()
                || effective.is_some() && p.anzahl_terminierter_aenderungen == 0
                || row.document.metadata().instrument != replacement.metadata().instrument
                || !purposes_allowed(replacement, p.zulaessige_purpose_codes.as_deref())
                || row.document.metadata().descriptor != replacement.metadata().descriptor
                || !replacement
                    .is_supported_by(&self.debit_formats(p.unterstuetzte_sepadatenformate)?)
            {
                return Err(Error::Unsupported(
                    "unsupported recurring amendment date, identifier or schema",
                ));
            }
            let original = &row.schedule;
            if let Some(s) = &schedule
                && ((!p.erstes_ausfuehrungsdatum_aenderbar
                    && date_key(&s.erstmals_ausfuehren_am)
                        != date_key(&original.erstmals_ausfuehren_am))
                    || (!p.letztes_ausfuehrungsdatum_aenderbar
                        && s.letztmals_ausfuehren_am.as_ref().map(date_key)
                            != original.letztmals_ausfuehren_am.as_ref().map(date_key))
                    || (!p.zeiteinheit_aenderbar && s.zeiteinheit != original.zeiteinheit)
                    || (!p.turnus_aenderbar && s.turnus != original.turnus)
                    || (!p.ausfuehrungstag_aenderbar
                        && s.ausfuehrungstag != original.ausfuehrungstag)
                    || !supports_schedule(
                        s,
                        &p.turnus_in_monaten,
                        &p.ausfuehrungstage_pro_monat,
                        p.turnus_in_wochen.as_deref(),
                        p.ausfuehrungstage_pro_woche.as_deref(),
                    ))
            {
                return Err(Error::Unsupported(
                    "unsupported recurring schedule amendment",
                ));
            }
            let mutable = p.erstes_ausfuehrungsdatum_aenderbar
                || p.letztes_ausfuehrungsdatum_aenderbar
                || p.zeiteinheit_aenderbar
                || p.turnus_aenderbar
                || p.ausfuehrungstag_aenderbar;
            let schedule = schedule.or_else(|| {
                (p.anzahl_terminierter_aenderungen <= 1 || !mutable).then_some(row.schedule)
            });
            let reply = self
                .exchange(hk::Hkddn1 {
                    kontoverbindung_international: row.account,
                    sepa_descriptor: replacement.metadata().descriptor.clone(),
                    sepa_pain_message: replacement.xml().to_vec(),
                    ausfuehrungsdatum: effective,
                    auftragsidentifikation: row.order_id.clone(),
                    sepadauereinzellastschriftdetails: schedule,
                })
                .await?;
            Ok(RecurringDebitReceipt {
                confirmation: self.confirm_mutation(receipt::<hi::Hiddn1>(&reply).and_then(
                    |ack| checked_change(ack.0, row.order_id.as_deref(), &reply.codes),
                ))?,
                feedback: reply.codes,
            })
        })
    }
}

/// Checks a real calendar date against the start, interval and terminal date.
fn is_execution(s: &SepadauereinzellastschriftdetailsV1, day: Date) -> bool {
    let Ok(start) = calendar(&s.erstmals_ausfuehren_am) else {
        return false;
    };
    if day < start
        || !(1..=52).contains(&s.turnus)
        || s.letztmals_ausfuehren_am
            .as_ref()
            .is_some_and(|last| !calendar(last).is_ok_and(|end| day <= end))
    {
        return false;
    }
    match s.zeiteinheit {
        ScheduleUnit::Week => {
            u64::try_from(day.weekday().to_monday_one_offset()) == Ok(s.ausfuehrungstag)
                && start
                    .until(day)
                    .is_ok_and(|span| (span.get_days() as u64).is_multiple_of(7 * s.turnus))
        }
        ScheduleUnit::Month => {
            let target = match s.ausfuehrungstag {
                d @ 1..=30 => d as i8,
                d @ 97..=99 => day.days_in_month() - (99 - d) as i8,
                _ => return false,
            };
            let months = (i32::from(day.year()) - i32::from(start.year())) * 12
                + i32::from(day.month())
                - i32::from(start.month());
            target == day.day() && (months as u64).is_multiple_of(s.turnus)
        }
    }
}

/// Restricts date computation to actual (not virtual) calendar days.
fn calendar(v: &crate::field::schema::VirtualDate) -> Result<Date, Error> {
    if v.year > 9999 || v.month > 12 || v.day > 31 {
        return Err(Error::Unsupported("invalid recurring date"));
    }
    Date::new(v.year as i16, v.month as i8, v.day as i8)
        .map_err(|_| Error::Unsupported("virtual recurring debit dates"))
}

/// Tests the BPD lead window in bank-local calendar days.
fn check_window(day: Date, min: u64, max: u64) -> Result<(), Error> {
    let today = crate::client::banking_now()?.date();
    if !today
        .until(day)
        .ok()
        .and_then(|s| u64::try_from(s.get_days()).ok())
        .is_some_and(|n| (min..=max).contains(&n))
    {
        return Err(Error::Unsupported(
            "recurring debit date outside bank lead window",
        ));
    }
    Ok(())
}

/// Validates the first and last execution dates in a proposed schedule.
fn check_dates(s: &SepadauereinzellastschriftdetailsV1) -> Result<Date, Error> {
    let start = calendar(&s.erstmals_ausfuehren_am)?;
    if !is_execution(s, start)
        || s.letztmals_ausfuehren_am
            .as_ref()
            .is_some_and(|last| !calendar(last).is_ok_and(|end| is_execution(s, end)))
    {
        return Err(Error::Unsupported("inconsistent recurring execution dates"));
    }
    Ok(start)
}

/// Checks all supplied ISO purpose codes against the job's optional allowlist.
fn purposes_allowed(document: &Pain008, allowed: Option<&str>) -> bool {
    allowed.is_none_or(|list| {
        document
            .purpose_codes()
            .iter()
            .all(|p| list.split(';').any(|entry| entry == p))
    })
}

/// Enforces the permitted suspension interval and alternative end conditions.
fn supports_suspension(
    p: &ParameterSepadauereinzellastschriftAussetzenV1,
    schedule: &SepadauereinzellastschriftdetailsV1,
    s: &AussetzungV3,
) -> bool {
    s.aussetzen_von
        .is_none_or(|start| p.anzahl_terminierter_aussetzungen > 0 && is_execution(schedule, start))
        && (!s.aussetzung_jaehrlich_wiederkehrend || p.aussetzung_jaehrlich_wiederkehrend_erlaubt)
        && (s.abweichender_betrag.is_none() || p.abweichender_betrag_erlaubt)
        && match (s.aussetzen_bis, s.anzahl_aussetzungen) {
            (Some(end), None) => {
                matches!(p.aussetzungseingabe.as_str(), "1" | "3")
                    && is_execution(schedule, end)
                    && s.aussetzen_von.is_none_or(|start| start <= end)
            }
            (None, Some(1..=99)) => matches!(p.aussetzungseingabe.as_str(), "2" | "3"),
            _ => false,
        }
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use jiff::civil::{Date, date};
    use sec::Secret;

    use super::{
        AccountId, AussetzungV3, Client, Error, Pain008, RecurringDebit, ScheduleUnit,
        SepadauereinzellastschriftdetailsV1, Transport,
    };
    use crate::{dialog::DialogConfig, field::schema::VirtualDate, wire::parse_message};

    /// Deterministic peer that records which business segments reach the wire.
    #[derive(Default)]
    struct Peer {
        /// Total exchanges including login.
        calls: AtomicUsize,
        /// Exact permitted sequence after login.
        jobs: &'static [&'static str],
        /// Override the mutation's confirmation data.
        reply: Option<&'static str>,
        /// Permit only an amount change and expect its exact original bytes.
        amount_only: bool,
        /// Send a future amount change on a continuation page.
        pending: bool,
        /// Allow scheduled suspensions by interval instead of immediate by count.
        scheduled: bool,
    }

    /// A synthetic mandate document in an advertised canonical profile.
    fn xml(ns: &str) -> String {
        let year = fixture_year();
        format!(
            r#"<Document xmlns="{ns}"><CstmrDrctDbtInitn><GrpHdr><NbOfTxs>1</NbOfTxs></GrpHdr><PmtInf><PmtMtd>DD</PmtMtd><PmtTpInf><LclInstrm><Cd>CORE</Cd></LclInstrm><SeqTp>RCUR</SeqTp></PmtTpInf><ReqdColltnDt>{year}-01-02</ReqdColltnDt><CdtrAcct><Id><IBAN>DE12500105170648489890</IBAN></Id></CdtrAcct><CdtrAgt><FinInstnId><BIC>INGDDEFFXXX</BIC></FinInstnId></CdtrAgt><DrctDbtTxInf><InstdAmt Ccy="EUR">11.05</InstdAmt><DrctDbtTx><MndtRltdInf><MndtId>A1</MndtId><DtOfSgntr>2024-01-01</DtOfSgntr></MndtRltdInf></DrctDbtTx><Dbtr><Nm>Example</Nm></Dbtr><DbtrAcct><Id><IBAN>DE89370400440532013000</IBAN></Id></DbtrAcct></DrctDbtTxInf></PmtInf></CstmrDrctDbtInitn></Document>"#
        )
    }

    /// Keeps the first collection inside the fixture's advertised lead window.
    fn fixture_year() -> u16 {
        (crate::client::banking_now().expect("bank timezone").year() + 1) as u16
    }

    impl Transport for Peer {
        type Error = Infallible;
        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
            let outer = parse_message(bytes).expect("wire request");
            let inner =
                parse_message(outer[2].de(0, 0).expect("signed container")).expect("signed jobs");
            let job = &inner[1];
            let year = fixture_year();
            let ns = super::super::document::SUPPORTED_DESCRIPTORS[0];
            let quoted = ns.replace(':', "?:");
            let xml = xml(ns);
            let mut body = String::from("HIRMG:2:2+0010::OK'");
            if n == 1 {
                assert_eq!(job.seg_type(), "HKIDN");
                body += &format!(
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'HIUPA:4:4:4+12345+4+1'HIUPD:5:6:4+1234567::280:10020030+DE12500105170648489890+12345+1+EUR+Holder++Giro'HIDDBS:6:1:4+1+1+1+N:{quoted}'HIDDAS:7:1:4+1+1+1+N:{quoted}'HIDDES:8:1:4+1+1+1+CORE:0:9999:00:00::::{quoted}'HIDDNS:9:1:4+1+1+1+1:0:9999:J:J:J:J:J:J:J:J:J:00:00::::{quoted}'HIDDUS:10:1:4+1+1+1+0:0:9999:2:N:N:{quoted}'HIDDLS:11:1:4+1+1+1+0:9999:N:N:{quoted}'HIPINS:12:1:4+1+1+0+:::::HKDDB:N:HKDDA:N:HKDDE:N:HKDDN:N:HKDDL:N:HKDDU:N'"
                );
                if self.amount_only {
                    body = body.replace("9999:J:J:J:J:J", "9999:N:N:J:N:J");
                }
                if self.scheduled {
                    body = body.replace("0:0:9999:2:N:N", "1:0:9999:3:N:N");
                }
            } else {
                assert_eq!(job.seg_type(), self.jobs[n - 2]);
                let more = self.pending && job.seg_type() == "HKDDA" && job.de(4, 0).is_none();
                if more {
                    body += "HIRMS:3:2:3+0020::OK+3040::more:cursor'";
                } else {
                    body += "HIRMS:3:2:3+0020::OK'";
                }
                match job.seg_type() {
                    "HKDDE" | "HKDDU" | "HKDDN" => {
                        let expected = if self.amount_only {
                            xml.replace("11.05", "12.34")
                        } else {
                            xml
                        };
                        assert_eq!(job.de(2, 0), Some(expected.as_bytes()));
                        let hi = match job.seg_type() {
                            "HKDDE" => "HIDDE",
                            "HKDDN" => "HIDDN",
                            _ => "HIDDU",
                        };
                        if let Some(reply) = self.reply {
                            body += reply;
                        } else {
                            body += &format!("{hi}:4:1:3+ord'");
                        }
                    }
                    "HKDDB" | "HKDDA" => {
                        let hi = if job.seg_type() == "HKDDB" {
                            "HIDDB"
                        } else {
                            assert_eq!(job.de(2, 0), Some(b"ord".as_slice()));
                            "HIDDA"
                        };
                        let xml = if hi == "HIDDA" && self.pending && !more {
                            assert_eq!(job.de(4, 0), Some(b"cursor".as_slice()));
                            xml.replace("11.05", "22.10")
                        } else {
                            xml
                        };
                        body += &format!(
                            "{hi}:4:1:3+DE12500105170648489890:INGDDEFFXXX+{quoted}+@{}@{xml}+ord+{year}0102:M:1:2'",
                            xml.len()
                        );
                    }
                    "HKDDL" => {
                        assert!(!job.is_binary(2, 0));
                        assert_eq!(job.de(4, 0), Some(b"ord".as_slice()));
                        body += self.reply.unwrap_or_default();
                    }
                    _ => unreachable!(),
                }
            }
            let trailer = parse_message(body.as_bytes())
                .expect("reply fixtures")
                .len()
                + 2;
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
                body.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Opens an independent dialog against the synthetic bank.
    async fn open(peer: Peer) -> (Client<Peer>, AccountId) {
        let mut client = Client::new(
            peer,
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("synthetic login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client.accounts().next().expect("account").0;
        (client, id)
    }

    /// Opens a dialog and obtains an identified row for mutation.
    async fn listed(peer: Peer) -> (Client<Peer>, AccountId, RecurringDebit) {
        let pending = peer.jobs.first() == Some(&"HKDDA");
        let (mut client, id) = open(peer).await;
        let doc = collection();
        let creditor = &doc.metadata().creditor;
        let row = if pending {
            client
                .recurring_debit_pending_changes(&id, creditor, "ord")
                .await
        } else {
            client.recurring_debits(&id, creditor, Some("ord")).await
        }
        .expect("inventory")
        .remove(0);
        (client, id, row)
    }

    /// Returns the bank's canonical synthetic collection.
    fn collection() -> Pain008 {
        let ns = super::super::document::SUPPORTED_DESCRIPTORS[0];
        Pain008::parse(xml(ns).into_bytes(), ns.into()).expect("fixture document")
    }

    /// An amount permission cannot change the debtor or mandate.
    #[tokio::test]
    async fn applies_individual_collection_permissions() {
        for change in [
            None,
            Some(("Example", "Other")),
            Some(("A1</MndtId>", "A2</MndtId>")),
        ] {
            let (mut client, id, row) = listed(Peer {
                jobs: if change.is_none() {
                    &["HKDDA", "HKDDN"]
                } else {
                    &["HKDDA"]
                },
                amount_only: true,
                ..Default::default()
            })
            .await;
            let ns = &row.document.metadata().descriptor;
            let mut amended = xml(ns).replace("11.05", "12.34");
            if let Some((from, to)) = change {
                amended = amended.replace(from, to);
            }
            let replacement =
                Pain008::parse(amended.into_bytes(), ns.clone()).expect("valid document");
            let result = client
                .amend_recurring_debit(&id, row, Some(&replacement), None, None)
                .await;
            if change.is_some() {
                assert!(matches!(
                    result,
                    Err(Error::Unsupported("restricted changes to collection XML"))
                ));
            } else {
                result.expect("amount-only amendment");
            }
        }
    }

    /// Rejects unreviewed and future states before any immediate amendment.
    #[tokio::test]
    async fn pending_changes_on_later_pages_block_immediate_amendments() {
        let (mut client, id, row) = listed(Peer {
            jobs: &["HKDDB", "HKDDA", "HKDDA"],
            pending: true,
            ..Default::default()
        })
        .await;
        let doc = collection();
        let creditor = &doc.metadata().creditor;
        assert!(matches!(
            client
                .amend_recurring_debit(&id, row, None, None, None)
                .await,
            Err(Error::Unsupported(_))
        ));
        let states = client
            .recurring_debit_pending_changes(&id, creditor, "ord")
            .await
            .expect("changes");
        assert_eq!(states.len(), 2);
        assert_ne!(states[0].document().xml(), states[1].document().xml());
        for state in states {
            assert!(matches!(
                client
                    .amend_recurring_debit(&id, state, None, None, None)
                    .await,
                Err(Error::Unsupported(_))
            ));
        }
        assert_eq!(client.transport.calls.load(Ordering::Relaxed), 4);
    }

    /// Builds a bounded interval or one skipped execution.
    fn suspension(start: Option<Date>, end: Option<Date>) -> AussetzungV3 {
        AussetzungV3 {
            aussetzung_jaehrlich_wiederkehrend: false,
            aussetzen_von: start,
            aussetzen_bis: end,
            anzahl_aussetzungen: end.is_none().then_some(1),
            abweichender_betrag: None,
        }
    }

    /// Both interval boundaries must be permitted execution dates.
    #[tokio::test]
    async fn invalid_suspensions_do_not_reach_the_bank() {
        let year = fixture_year() as i16;
        let start = date(year, 1, 2);
        let end = date(year, 3, 2);
        let other = date(year, 2, 3);
        for (scheduled, from, until) in [
            (false, start, None),
            (true, other, Some(end)),
            (true, start, Some(other)),
        ] {
            let (mut client, id, row) = listed(Peer {
                jobs: &["HKDDB"],
                scheduled,
                ..Default::default()
            })
            .await;
            let result = client
                .suspend_recurring_debit(&id, row, None, suspension(Some(from), until))
                .await;
            assert!(matches!(result, Err(Error::Unsupported(_))));
            assert_eq!(client.transport.calls.load(Ordering::Relaxed), 2);
        }
        let (mut client, id, row) = listed(Peer {
            jobs: &["HKDDB", "HKDDU"],
            scheduled: true,
            reply: Some("HIDDU:4:1:3+new+ord'"),
            ..Default::default()
        })
        .await;
        let result = client
            .suspend_recurring_debit(&id, row, None, suspension(Some(start), Some(end)))
            .await
            .expect("valid interval");
        assert_eq!(result.confirmation.order_id, "new");
    }

    /// A positive disposition alone cannot establish what the bank changed.
    #[tokio::test]
    async fn mismatched_confirmations_and_unexpected_deletion_data_block_replay() {
        for (job, reply) in [
            ("HKDDN", "HIDDN:4:1:3+new+other'"),
            ("HKDDU", "HIDDU:4:1:3+new'"),
            ("HKDDL", "HIDDE:4:1:3+ord'"),
        ] {
            let (mut client, id, row) = listed(Peer {
                jobs: match job {
                    "HKDDN" => &["HKDDA", "HKDDN"],
                    "HKDDU" => &["HKDDB", "HKDDU"],
                    _ => &["HKDDB", "HKDDL"],
                },
                reply: Some(reply),
                ..Default::default()
            })
            .await;
            let error = match job {
                "HKDDN" => client
                    .amend_recurring_debit(&id, row, None, None, None)
                    .await
                    .expect_err("wrong prior ID"),
                "HKDDU" => client
                    .suspend_recurring_debit(&id, row, None, suspension(None, None))
                    .await
                    .expect_err("missing prior ID"),
                _ => client
                    .cancel_recurring_debit(&id, row, None)
                    .await
                    .expect_err("extra data"),
            };
            assert!(matches!(error, Error::Unconfirmed { .. }));
            assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
            assert_eq!(client.transport.calls.load(Ordering::Relaxed), 3);
        }
    }

    /// The account nonce still matters when message numbers coincide.
    #[tokio::test]
    async fn rejects_another_logins_inventory() {
        let peer = || Peer {
            jobs: &["HKDDB"],
            ..Default::default()
        };
        let (_, _, row) = listed(peer()).await;
        let (mut second, second_id, _) = listed(peer()).await;
        assert!(
            second
                .cancel_recurring_debit(&second_id, row, None)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn manages_recurring_debit_using_inventory_schema_and_bank_policy() {
        let (mut client, id) = open(Peer {
            jobs: &[
                "HKDDE", "HKDDB", "HKDDA", "HKDDN", "HKDDB", "HKDDU", "HKDDB", "HKDDL",
            ],
            ..Default::default()
        })
        .await;
        let doc = collection();
        let schedule = SepadauereinzellastschriftdetailsV1 {
            erstmals_ausfuehren_am: VirtualDate {
                year: fixture_year(),
                month: 1,
                day: 2,
            },
            zeiteinheit: ScheduleUnit::Month,
            turnus: 1,
            ausfuehrungstag: 2,
            letztmals_ausfuehren_am: None,
        };
        assert_eq!(
            client
                .create_recurring_debit(&id, &doc, schedule)
                .await
                .expect("create")
                .confirmation
                .order_id
                .as_deref(),
            Some("ord")
        );
        let mut rows = client
            .recurring_debits(&id, &doc.metadata().creditor, None)
            .await
            .expect("inventory");
        let mut states = client
            .recurring_debit_pending_changes(&id, &doc.metadata().creditor, "ord")
            .await
            .expect("changes");
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].document().xml(), doc.xml());
        let updated_schedule = SepadauereinzellastschriftdetailsV1 {
            erstmals_ausfuehren_am: VirtualDate {
                year: fixture_year(),
                month: 1,
                day: 2,
            },
            zeiteinheit: ScheduleUnit::Month,
            turnus: 2,
            ausfuehrungstag: 2,
            letztmals_ausfuehren_am: None,
        };
        client
            .amend_recurring_debit(&id, states.remove(0), None, Some(updated_schedule), None)
            .await
            .expect("change");
        assert!(
            client
                .cancel_recurring_debit(&id, rows.remove(0), None)
                .await
                .is_err()
        );
        let mut rows = client
            .recurring_debits(&id, &doc.metadata().creditor, Some("ord"))
            .await
            .expect("refresh after amendment");
        client
            .suspend_recurring_debit(&id, rows.remove(0), None, suspension(None, None))
            .await
            .expect("suspend");
        let mut rows = client
            .recurring_debits(&id, &doc.metadata().creditor, Some("ord"))
            .await
            .expect("refresh after suspension");
        client
            .cancel_recurring_debit(&id, rows.remove(0), None)
            .await
            .expect("delete");
    }
}
