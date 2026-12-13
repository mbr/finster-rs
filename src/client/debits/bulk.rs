//! Scheduled SEPA batch collection, inventory and cancellation.

use buchfink::pain008::Sequence;
use jiff::civil::Date;

use super::{Pages, receipt};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        debits::document::{Instrument, Pain008},
        operation::Operation,
        payments::transfers::deletion_disposition,
    },
    dialog::request::ResponseCode,
    field::{Amount, Bic, schema::layouts::KontoverbindungInternationalV1},
    segments::{hi, hk},
    transport::Transport,
};

/// Selects the inventory containing a batch. CORE and COR1 share an inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebitBatchInventory {
    /// Personal SEPA collections (CORE and historical COR1).
    Core,
    /// SEPA business-to-business collections.
    Business,
}

/// Identifies a pending collective order, not its individual mandates.
pub struct ScheduledDebitBatch {
    /// Snapshot and account from which this row was obtained.
    source: AccountId,
    /// Only a completed client inventory can authorize cancellation.
    retrieved_at: Option<u32>,
    /// Inventory in which the bank returned the order.
    inventory: DebitBatchInventory,
    /// Identifier assigned by the bank.
    order_id: String,
    /// Creditor account as reported by the bank.
    account: KontoverbindungInternationalV1,
    /// Bank's date of receipt.
    submitted: Date,
    /// Requested collection date.
    execution: Date,
    /// Number of individual debits in the collective order.
    count: u64,
    /// Total value of the debits.
    total: Amount,
}

impl ScheduledDebitBatch {
    /// Returns the bank-assigned batch identifier.
    pub fn order_id(&self) -> &str {
        &self.order_id
    }
    /// Returns the account handle bound to this inventory row.
    pub fn account(&self) -> AccountId {
        self.source
    }
    /// Returns the inventory family in which the batch was found.
    pub fn inventory(&self) -> DebitBatchInventory {
        self.inventory
    }
    /// Returns the date of receipt.
    pub fn submitted(&self) -> Date {
        self.submitted
    }
    /// Returns the collection date.
    pub fn execution(&self) -> Date {
        self.execution
    }
    /// Returns the number of debits.
    pub fn count(&self) -> u64 {
        self.count
    }
    /// Returns the total collection amount.
    pub fn total(&self) -> &Amount {
        &self.total
    }
}

/// Checks transaction purpose codes against a job-specific allowlist.
pub(super) fn check_purposes(document: &Pain008, allowed: Option<&str>) -> Result<(), Error> {
    if allowed.is_some_and(|codes| {
        document
            .purpose_codes()
            .iter()
            .any(|p| !codes.split(';').any(|code| code == p))
    }) {
        return Err(Error::Unsupported("batch transaction purpose code"));
    }
    Ok(())
}

/// Maps identical inventory rows without mixing their cancellation workflows.
macro_rules! inventory_row {
    ($row:ty, $inventory:ident) => {
        impl From<(AccountId, $row)> for ScheduledDebitBatch {
            fn from((source, row): (AccountId, $row)) -> Self {
                Self {
                    source,
                    retrieved_at: None,
                    inventory: DebitBatchInventory::$inventory,
                    order_id: row.auftragsidentifikation,
                    account: row.kontoverbindung_international,
                    submitted: row.einreichungsdatum,
                    execution: row.ausfuehrungsdatum,
                    count: row.anzahl_der_auftraege,
                    total: row.summe_der_betraege,
                }
            }
        }
    };
}
inventory_row!(hi::Hidmb1, Core);
inventory_row!(hi::Hibmb1, Business);

/// Resolves an unambiguous lead time for the document's payment type.
pub(super) fn lead_days(
    table: &str,
    instrument: &Instrument,
    sequence: &Sequence,
    minimum: bool,
) -> Option<u64> {
    let business = matches!(instrument, Instrument::B2b);
    let width = 2 + usize::from(!business) + usize::from(minimum);
    let cells: Vec<_> = table.split(';').collect();
    let mut matched = None;
    for row in cells.chunks(width) {
        if row.len() != width {
            return None;
        }
        let selector_ok = business
            || match row[0] {
                "0" => matches!(instrument, Instrument::Core),
                "1" => matches!(instrument, Instrument::Cor1),
                "2" => true,
                _ => return None,
            };
        let offset = usize::from(!business);
        let sequence_ok = match row[offset] {
            "0" => true,
            "1" => matches!(sequence, Sequence::Final | Sequence::Recurring),
            "2" => matches!(sequence, Sequence::First | Sequence::OneOff),
            _ => return None,
        };
        let days = row[offset + 1];
        if days.is_empty() || days.len() > 4 || !days.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if minimum {
            let time = row[offset + 2];
            if time.len() != 6
                || !time.bytes().all(|b| b.is_ascii_digit())
                || &time[..2] > "23"
                || &time[2..4] > "59"
                || &time[4..] > "59"
            {
                return None;
            }
        }
        if selector_ok && sequence_ok {
            let value = days.parse().ok()?;
            if matched.replace(value).is_some_and(|prior| prior != value) {
                return None;
            }
        }
    }
    matched
}

/// Limits an inventory request to execution dates or a maximum page size.
#[derive(Clone, Copy, Debug, Default)]
pub struct DebitBatchFilter {
    /// Inclusive lower collection-date bound.
    pub from: Option<Date>,
    /// Inclusive upper collection-date bound.
    pub until: Option<Date>,
    /// Maximum number of entries per response.
    pub page_size: Option<u16>,
}

impl DebitBatchFilter {
    /// Checks optional fields against the selected inventory's bank parameters.
    fn validate(self, dates: bool, count: bool) -> Result<(), Error> {
        if (self.from.is_some() || self.until.is_some()) && !dates {
            return Err(Error::Unsupported("batch inventory date range"));
        }
        if self.from.zip(self.until).is_some_and(|(a, b)| a > b) {
            return Err(Error::Protocol("reversed batch inventory range"));
        }
        if self.page_size.is_some() && !count {
            return Err(Error::Unsupported("batch inventory page size"));
        }
        if matches!(self.page_size, Some(0 | 10_000..)) {
            return Err(Error::Protocol(
                "batch inventory page size outside 1..=9999",
            ));
        }
        Ok(())
    }
}

/// Returns the bank's confirmation, including date changes and other warnings.
#[derive(Clone)]
pub struct DebitBatchConfirmation {
    /// Optional identifier for the scheduled order.
    pub order_id: Option<String>,
    /// Correlated feedback about the submission.
    pub feedback: Vec<ResponseCode>,
}

/// Selects the collection service explicitly; the dedicated COR1 order is not
/// interchangeable with the general version-two order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebitBatchService {
    /// General SEPA consumer service, using a BPD-permitted instrument.
    Consumer,
    /// Corporate B2B service.
    Business,
    /// Dedicated historical COR1 service.
    Cor1,
}

/// Builds the inventory page using only BPD-permitted options.
macro_rules! query {
    ($request:ident,$account:expr,$filter:expr,$token:expr) => {
        hk::$request {
            kontoverbindung_international: $account,
            von_datum: $filter.from,
            bis_datum: $filter.until,
            maximale_anzahl_eintraege: $filter.page_size.map(u64::from),
            aufsetzpunkt: $token,
        }
    };
}

/// Binds the FinTS total to the checked binary document when required.
macro_rules! submission {
    ($req:ident,$account:expr,$sum:expr,$booking:expr,$document:expr) => {{
        let metadata = $document.metadata();
        hk::$req {
            kontoverbindung_international: $account,
            summenfeld: $sum.then(|| metadata.total.clone()),
            einzelbuchung_gewuenscht: $booking,
            sepa_descriptor: metadata.descriptor.clone(),
            sepa_pain_message: $document.xml().to_vec(),
        }
    }};
}

/// Replays all six mandatory plausibility fields from an inventory entry.
macro_rules! cancellation {
    ($request:ident, $batch:expr) => {
        hk::$request {
            auftragsidentifikation: $batch.order_id,
            kontoverbindung_international: $batch.account,
            einreichungsdatum: $batch.submitted,
            ausfuehrungsdatum: $batch.execution,
            anzahl_der_auftraege: $batch.count,
            summe_der_betraege: $batch.total,
        }
    };
}

impl<T: Transport> Client<T> {
    /// Lists the scheduled collective orders for one creditor, following every
    /// referenced continuation. Does not fetch individual debit documents.
    pub fn scheduled_debit_batches(
        &mut self,
        id: &AccountId,
        bic: &Bic,
        inventory: DebitBatchInventory,
        filter: DebitBatchFilter,
    ) -> Operation<impl Future<Output = Result<Vec<ScheduledDebitBatch>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let (job, bpd) = match inventory {
                DebitBatchInventory::Core => ("HKDMB", "HIDMBS"),
                DebitBatchInventory::Business => ("HKBMB", "HIBMBS"),
            };
            caps.negotiate(id, job, bpd, &[1])?;
            let account = self.debit_account(id, bic)?;
            let (dates, count) = match inventory {
                DebitBatchInventory::Core => {
                    let p = self.debit_parameter::<hi::Hidmbs1>()?;
                    (p.zeitraum_moeglich, p.eingabe_anzahl_eintraege_erlaubt)
                }
                DebitBatchInventory::Business => {
                    let p = self.debit_parameter::<hi::Hibmbs1>()?;
                    (p.zeitraum_moeglich, p.eingabe_anzahl_eintraege_erlaubt)
                }
            };
            filter.validate(dates, count)?;
            let mut pages = Pages::default();
            let mut token = None;
            let mut rows = Vec::new();
            loop {
                let response = match inventory {
                    DebitBatchInventory::Core => {
                        self.exchange(query!(Hkdmb1, self.debit_account(id, bic)?, filter, token))
                            .await?
                    }
                    DebitBatchInventory::Business => {
                        self.exchange(query!(Hkbmb1, self.debit_account(id, bic)?, filter, token))
                            .await?
                    }
                };
                for seg in &response.data {
                    let batch: ScheduledDebitBatch = match inventory {
                        DebitBatchInventory::Core => {
                            (*id, seg.decode_as::<hi::Hidmb1>().map_err(Error::Decode)?).into()
                        }
                        DebitBatchInventory::Business => {
                            (*id, seg.decode_as::<hi::Hibmb1>().map_err(Error::Decode)?).into()
                        }
                    };
                    if batch.account.iban != account.iban || batch.account.bic != account.bic {
                        return Err(Error::Protocol("unexpected batch inventory account"));
                    }
                    rows.push(batch);
                }
                token = pages.next(&response)?;
                if token.is_none() {
                    for row in &mut rows {
                        row.retrieved_at = Some(self.dialog.message_number());
                    }
                    return Ok(rows);
                }
            }
        })
    }

    /// Cancels a batch from the most recent [`Self::scheduled_debit_batches`]
    /// exchange, replaying the complete bank-supplied row.
    pub fn cancel_debit_batch(
        &mut self,
        batch: ScheduledDebitBatch,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            if batch.retrieved_at != Some(self.dialog.message_number()) {
                return Err(Error::Protocol(
                    "refresh debit batch inventory before cancellation",
                ));
            }
            let caps = self.capabilities();
            let (job, bpd) = match batch.inventory {
                DebitBatchInventory::Core => ("HKDML", "HIDMLS"),
                DebitBatchInventory::Business => ("HKBML", "HIBMLS"),
            };
            caps.negotiate(&batch.source, job, bpd, &[1])?;
            let response = match batch.inventory {
                DebitBatchInventory::Core => self.exchange(cancellation!(Hkdml1, batch)).await?,
                DebitBatchInventory::Business => {
                    self.exchange(cancellation!(Hkbml1, batch)).await?
                }
            };
            self.confirm_mutation(deletion_disposition(&response, &[]))?;
            Ok(response.codes)
        })
    }

    /// Submits a scheduled batch under the selected service, without retrying
    /// it under another version or workflow. The bank determines date cutoffs.
    pub fn submit_debit_batch(
        &mut self,
        id: &AccountId,
        service: DebitBatchService,
        document: &Pain008,
        individual_booking: Option<bool>,
    ) -> Operation<impl Future<Output = Result<DebitBatchConfirmation, Error>>> {
        self.steps.clone().run(async move {
            let m = document.metadata();
            let (job, bpd, versions): (_, _, &[u16]) = match (service, &m.instrument) {
                (DebitBatchService::Consumer, Instrument::Core) => ("HKDME", "HIDMES", &[1, 2]),
                (DebitBatchService::Consumer, Instrument::Cor1) => ("HKDME", "HIDMES", &[2]),
                (DebitBatchService::Business, Instrument::B2b) => ("HKBME", "HIBMES", &[1, 2]),
                (DebitBatchService::Cor1, Instrument::Cor1) => ("HKDMC", "HIDMCS", &[1]),
                _ => return Err(Error::Protocol("batch instrument does not match service")),
            };
            let caps = self.capabilities();
            let v = caps.negotiate(id, job, bpd, versions)?;
            if caps.account(id)?.iban.as_ref() != Some(&m.creditor.iban) {
                return Err(Error::Protocol("batch creditor does not match account"));
            }
            let today = crate::client::banking_now()?.date();
            if m.collection_date <= today {
                return Err(Error::Protocol(
                    "scheduled batch collection date must be in the future",
                ));
            }
            if !m.control_sum || m.count == 0 {
                return Err(Error::Protocol(
                    "batch requires a control sum and transactions",
                ));
            }
            let gap = today
                .duration_until(m.collection_date)
                .as_secs()
                .unsigned_abs()
                / 86400;
            let seq = m
                .sequence
                .as_ref()
                .ok_or(Error::Unsupported("missing batch sequence"))?;
            let check_window = |min: u64, max: u64| {
                if gap < min || gap > max {
                    Err(Error::Unsupported(
                        "collection date outside batch lead-time window",
                    ))
                } else {
                    Ok(())
                }
            };
            macro_rules! v1_window {
                ($p:ident) => {
                    match seq {
                        Sequence::Representment => {
                            return Err(Error::Unsupported("second presentment"))
                        }
                        Sequence::Final | Sequence::Recurring => check_window(
                            $p.minimale_vorlaufzeit_fnal_rcur,
                            $p.maximale_vorlaufzeit_fnal_rcur,
                        )?,
                        Sequence::First | Sequence::OneOff => check_window(
                            $p.minimale_vorlaufzeit_frst_ooff,
                            $p.maximale_vorlaufzeit_frst_ooff,
                        )?,
                    }
                };
            }
            macro_rules! limits {
                ($p:ident, $formats:expr) => {
                    (
                        $p.maximale_anzahl_directdebittransfer_transactioninformation,
                        $p.summenfeld_benoetigt,
                        $p.einzelbuchung_erlaubt,
                        $formats,
                    )
                };
            }
            macro_rules! v2 {
                ($p:ident,$min:ident,$max:ident) => {{
                    check_purposes(document, $p.zulaessige_purpose_codes.as_deref())?;
                    let unsupported =
                        || Error::Unsupported("batch instrument or sequence not advertised");
                    check_window(
                        lead_days(&$p.$min, &m.instrument, seq, true).ok_or_else(unsupported)?,
                        lead_days(&$p.$max, &m.instrument, seq, false).ok_or_else(unsupported)?,
                    )?;
                    limits!($p, $p.unterstuetzte_sepadatenformate)
                }};
            }
            let (count, sum, booking, formats) = match (service, v) {
                (DebitBatchService::Consumer, 1) => {
                    let p = self
                        .debit_parameter::<hi::Hidmes1>()?
                        .parameter_terminierte_sepasammellastschrift_einreichen;
                    v1_window!(p);
                    limits!(p, Vec::new())
                }
                (DebitBatchService::Consumer, 2) => {
                    let p = self
                        .debit_parameter::<hi::Hidmes2>()?
                        .parameter_terminierte_sepasammellastschrift_einreichen;
                    v2!(
                        p,
                        minimale_vorlaufzeit_sepalastschrift,
                        maximale_vorlaufzeit_sepalastschrift
                    )
                }
                (DebitBatchService::Business, 1) => {
                    let p = self
                        .debit_parameter::<hi::Hibmes1>()?
                        .parameter_terminierte_sepafirmensammellastschrift_einreichen;
                    v1_window!(p);
                    limits!(p, Vec::new())
                }
                (DebitBatchService::Business, 2) => {
                    let p = self
                        .debit_parameter::<hi::Hibmes2>()?
                        .parameter_terminierte_sepafirmensammellastschrift_einreichen;
                    v2!(
                        p,
                        minimale_vorlaufzeit_sepafirmenlastschrift,
                        maximale_vorlaufzeit_sepafirmenlastschrift
                    )
                }
                (DebitBatchService::Cor1, 1) => {
                    let p = self
                        .debit_parameter::<hi::Hidmcs1>()?
                        .parameter_terminierte_sepacor1sammellastschrift;
                    v1_window!(p);
                    check_purposes(document, p.zulaessige_purpose_codes.as_deref())?;
                    limits!(p, p.unterstuetzte_sepadatenformate)
                }
                _ => return Err(Error::Unsupported("batch version")),
            };
            if (count != 0 && u64::from(m.count) > count)
                || (!booking && individual_booking.is_some())
            {
                return Err(Error::Unsupported("batch count or individual booking"));
            }
            if !document.is_supported_by(&self.debit_formats(formats)?) {
                return Err(Error::Unsupported("batch document format"));
            }
            macro_rules! send {
                ($req:ident,$ack:ident) => {{
                    let response = self
                        .exchange(submission!(
                            $req,
                            self.debit_account(id, &m.creditor.bic)?,
                            sum,
                            individual_booking,
                            document
                        ))
                        .await?;
                    let order_id = self
                        .confirm_mutation(receipt::<hi::$ack>(&response))?
                        .0
                        .order_id;
                    Ok(DebitBatchConfirmation {
                        order_id,
                        feedback: response.codes,
                    })
                }};
            }
            match (service, v) {
                (DebitBatchService::Consumer, 1) => send!(Hkdme1, Hidme1),
                (DebitBatchService::Consumer, 2) => send!(Hkdme2, Hidme2),
                (DebitBatchService::Business, 1) => send!(Hkbme1, Hibme1),
                (DebitBatchService::Business, 2) => send!(Hkbme2, Hibme2),
                (DebitBatchService::Cor1, 1) => send!(Hkdmc1, Hidmc1),
                _ => Err(Error::Unsupported("batch version")),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{
        DebitBatchFilter, DebitBatchInventory, DebitBatchService, Instrument, ScheduledDebitBatch,
        Sequence, hi, hk, lead_days, receipt,
    };
    use crate::{
        client::{
            Client, Error,
            debits::document::{Pain008, SUPPORTED_DESCRIPTORS},
        },
        dialog::{
            DialogConfig,
            request::{ResponseCode, ResponseSegments},
        },
        transport::Transport,
        wire::{parse_message, writer::MessageWriter},
    };

    /// Scripted peer for a collection, inventory query and cancellation.
    struct BatchBank(AtomicUsize, DebitBatchService, u16);

    impl Transport for BatchBank {
        type Error = Infallible;
        async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
            let msg = parse_message(request).expect("wire");
            let signed =
                parse_message(msg[2].de(0, 0).expect("binary order")).expect("signed payload");
            let order = &signed[1];
            let desc = SUPPORTED_DESCRIPTORS[0].replace(':', "?:");
            let version = self.2;
            let (create, family, params) = match (self.1, version) {
                (DebitBatchService::Consumer, 2) => {
                    ("DME", "D", format!("0;0;1;120000:0;0;9999:0:J:N::{desc}"))
                }
                (DebitBatchService::Business, 2) => {
                    ("BME", "B", format!("0;1;120000:0;9999:0:J:N::{desc}"))
                }
                (DebitBatchService::Consumer, 1) => ("DME", "D", "1:9999:1:9999:0:J:N".into()),
                (DebitBatchService::Business, 1) => ("BME", "B", "1:9999:1:9999:0:J:N".into()),
                (DebitBatchService::Cor1, 1) => {
                    ("DMC", "D", format!("0:J:N:1:9999:1:9999::{desc}"))
                }
                _ => panic!("unsupported fixture"),
            };
            let body = match n {
                1 => {
                    assert_eq!(order.seg_type(), "HKIDN");
                    format!(
                        "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'HI{create}S:4:{version}:4+1+1+1+{params}'HI{family}MBS:5:1:4+1+1+1+N:N'HI{family}MLS:6:1:4+1+1+1'HIPINS:7:1:4+1+1+0+:::::HK{create}:N:HK{family}MB:N:HK{family}ML:N'HIUPA:8:4:4+12345+4+0'HIUPD:9:6:4+1234567::280:10020030+DE89370400440532013000+12345+1+EUR+Holder++Merchant++HK{create}:1+HK{family}MB:1+HK{family}ML:1'HISPAS:10:1:4+1+1+1+J:J:J:{desc}'"
                    )
                }
                2 => {
                    assert_eq!(order.seg_type(), format!("HK{create}"));
                    assert_eq!(order.version(), version);
                    assert_eq!(order.de(1, 0), Some(b"22,1".as_slice()));
                    assert!(order.is_binary(4, 0));
                    format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted'HI{create}:4:{version}:3+batch'"
                    )
                }
                3 | 4 => {
                    assert_eq!(order.seg_type(), format!("HK{family}MB"));
                    format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HI{family}MB:4:1:3+batch+DE89370400440532013000:TESTDEFF+20300501+20300510+2+22,1:EUR'"
                    )
                }
                5 => {
                    assert_eq!(order.seg_type(), format!("HK{family}ML"));
                    assert_eq!(order.de(0, 0), Some(b"batch".as_slice()));
                    assert_eq!(order.de(3, 0), Some(b"20300510".as_slice()));
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'".into()
                }
                _ => panic!("unexpected order"),
            };
            let trailer = body.matches('\'').count() + 2;
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
                body.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Drives one advertised service/version through all three operations.
    async fn batch_flow(service: DebitBatchService, version: u16) {
        let (instrument, family) = match service {
            DebitBatchService::Consumer => ("CORE", DebitBatchInventory::Core),
            DebitBatchService::Business => ("B2B", DebitBatchInventory::Business),
            DebitBatchService::Cor1 => ("COR1", DebitBatchInventory::Core),
        };
        let mut client = Client::new(
            BatchBank(AtomicUsize::new(0), service, version),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client.capabilities().accounts().next().expect("creditor").0;
        let descriptor = SUPPORTED_DESCRIPTORS[0];
        let tx = "<DrctDbtTxInf><InstdAmt Ccy='EUR'>11.05</InstdAmt><DrctDbtTx><MndtRltdInf><MndtId>A1</MndtId><DtOfSgntr>2024-01-01</DtOfSgntr></MndtRltdInf></DrctDbtTx><Dbtr><Nm>Example</Nm></Dbtr><DbtrAcct><Id><IBAN>DE12500105170648489890</IBAN></Id></DbtrAcct></DrctDbtTxInf>";
        let date = crate::client::banking_now()
            .expect("bank timezone")
            .date()
            .checked_add(jiff::Span::new().days(10))
            .expect("collection date");
        let xml = format!(
            "<Document xmlns='{descriptor}'><CstmrDrctDbtInitn><GrpHdr><NbOfTxs>2</NbOfTxs><CtrlSum>22.10</CtrlSum></GrpHdr><PmtInf><PmtMtd>DD</PmtMtd><PmtTpInf><LclInstrm><Cd>{instrument}</Cd></LclInstrm><SeqTp>RCUR</SeqTp></PmtTpInf><ReqdColltnDt>{date}</ReqdColltnDt><CdtrAcct><Id><IBAN>DE89370400440532013000</IBAN></Id></CdtrAcct><CdtrAgt><FinInstnId><BIC>TESTDEFF</BIC></FinInstnId></CdtrAgt>{tx}{tx}</PmtInf></CstmrDrctDbtInitn></Document>"
        );
        let local_sum = xml
            .replace("<CtrlSum>22.10</CtrlSum>", "")
            .replace("<PmtTpInf>", "<CtrlSum>22.10</CtrlSum><PmtTpInf>");
        let local_sum = Pain008::parse(local_sum.into_bytes(), descriptor.into())
            .expect("payment-level control sum");
        assert!(matches!(
            client
                .submit_debit_batch(&id, service, &local_sum, None)
                .await,
            Err(Error::Protocol(
                "batch requires a control sum and transactions"
            ))
        ));
        let document =
            Pain008::parse(xml.into_bytes(), descriptor.into()).expect("payment metadata");
        assert!(
            client
                .submit_debit_batch(&id, service, &document, Some(false))
                .await
                .is_err()
        );
        let confirmation = client
            .submit_debit_batch(&id, service, &document, None)
            .await
            .expect("batch accepted");
        assert_eq!(confirmation.order_id.as_deref(), Some("batch"));
        let mut inventory = client
            .scheduled_debit_batches(
                &id,
                &document.metadata().creditor.bic,
                family,
                DebitBatchFilter::default(),
            )
            .await
            .expect("inventory");
        let stale = inventory.pop().expect("pending batch");
        let batch = client
            .scheduled_debit_batches(
                &id,
                &document.metadata().creditor.bic,
                family,
                DebitBatchFilter::default(),
            )
            .await
            .expect("refreshed inventory")
            .remove(0);
        assert_eq!(batch.count, 2);
        assert!(client.cancel_debit_batch(stale).await.is_err());
        client
            .cancel_debit_batch(batch)
            .await
            .expect("batch cancelled");
    }

    #[tokio::test]
    async fn submit_list_and_cancel_each_batch_service() {
        for v in [1, 2] {
            batch_flow(DebitBatchService::Consumer, v).await;
            batch_flow(DebitBatchService::Business, v).await;
        }
        batch_flow(DebitBatchService::Cor1, 1).await;
    }

    #[test]
    fn inventory_replays_every_cancellation_field() {
        let caps = crate::client::capabilities::Capabilities::from_init(
            &parse_message(
                b"HIUPD:9:6:4+1234567::280:10020030+DE0987654321+12345+1+EUR+Holder++Merchant'",
            )
            .expect("account"),
        )
        .expect("UPD");
        let source = *caps.accounts().next().expect("inventory account").0;
        let fields = "+ORDER?+1+DE0987654321:TESTDEFF+20250115+20250128+17+123,45:EUR'";
        for (incoming, outgoing, family) in [
            ("HIDMB", "HKDML", DebitBatchInventory::Core),
            ("HIBMB", "HKBML", DebitBatchInventory::Business),
        ] {
            let wire = format!("{incoming}:6:1:3{fields}");
            let seg = parse_message(wire.as_bytes()).expect("inventory").remove(0);
            let batch: ScheduledDebitBatch = match family {
                DebitBatchInventory::Core => {
                    (source, seg.decode_as::<hi::Hidmb1>().expect("consumer")).into()
                }
                DebitBatchInventory::Business => {
                    (source, seg.decode_as::<hi::Hibmb1>().expect("business")).into()
                }
            };
            assert_eq!(batch.inventory, family);
            let mut out = Vec::new();
            let mut writer = MessageWriter::new(&mut out);
            match family {
                DebitBatchInventory::Core => {
                    writer.write_payload(3, None, &cancellation!(Hkdml1, batch))
                }
                DebitBatchInventory::Business => {
                    writer.write_payload(3, None, &cancellation!(Hkbml1, batch))
                }
            }
            .expect("cancellation");
            assert_eq!(out, format!("{outgoing}:3:1{fields}").as_bytes());
        }
    }

    #[test]
    fn bank_may_omit_id_but_not_acknowledgement() {
        let reply = ResponseSegments {
            data: parse_message(b"HIDME:4:2:3'").expect("empty ID"),
            codes: vec![ResponseCode::new("0010".into(), "OK".into())],
        };
        assert_eq!(
            receipt::<hi::Hidme2>(&reply)
                .expect("confirmation")
                .0
                .order_id,
            None
        );
        assert!(receipt::<hi::Hidme1>(&reply).is_err());
        assert!(receipt::<hi::Hidmc1>(&reply).is_err());
    }

    #[test]
    fn version_two_applies_instrument_and_sequence_selectors() {
        let table = "0;1;2;120000;1;2;1;103000";
        assert_eq!(
            lead_days(table, &Instrument::Cor1, &Sequence::OneOff, true),
            Some(1)
        );
        assert_eq!(
            lead_days(table, &Instrument::Core, &Sequence::OneOff, true),
            None
        );
        assert_eq!(
            lead_days("0;30", &Instrument::B2b, &Sequence::Recurring, false),
            Some(30)
        );
        assert_eq!(
            lead_days("0;30;", &Instrument::B2b, &Sequence::Recurring, false),
            None
        );
        assert!(
            DebitBatchFilter {
                page_size: Some(1),
                ..Default::default()
            }
            .validate(false, false)
            .is_err()
        );
    }
}
