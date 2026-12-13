//! Scheduled individual SEPA direct debits (GV C.10.2.5 and C.10.2.6).

use buchfink::pain008::Sequence;

use super::{
    Pages,
    bulk::{check_purposes, lead_days as advertised_days},
    document::{Instrument, Pain008, SCC, SUPPORTED_DESCRIPTORS},
    require_acceptance,
};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        Bic,
        business::{
            sal::{Account, International},
            transactions::{ChangedOrder, OrderReceipt},
        },
        catalog::sepa::Order,
        schema::{
            codes::SepaCancellation,
            layouts::{KontoverbindungInternationalV1, UnterstuetzteSepaPainMessagesV1},
        },
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// Acknowledged order identifiers and the bank's referenced feedback.
/// Acceptance does not establish settlement or an unchanged execution date.
pub struct SingleDebitReceipt<R> {
    /// Bank acknowledgement for the specific order.
    pub acknowledgement: R,
    /// Original feedback, including corrections and warnings.
    pub codes: Vec<ResponseCode>,
}

/// The two distinct scheduled direct-debit inventories.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebitInventory {
    /// Consumer collections, including COR1 orders.
    Consumer,
    /// Corporate B2B collections.
    Corporate,
}

/// A bank-reported order. Mutation methods use its original ID and document.
pub struct ScheduledDebit {
    /// User parameter snapshot and exact point of the last inventory exchange.
    source: (AccountId, u32),
    /// Inventory in which the bank returned the order.
    inventory: DebitInventory,
    /// Account to which the inventory belongs.
    account: International,
    /// Original descriptor in the inventory response.
    descriptor: String,
    /// Checked inventory document, including the original bytes.
    document: Pain008,
    /// Identifier assigned by the bank, if supported.
    order_id: Option<String>,
    /// Whether amendment is possible, if reported.
    amendable: Option<bool>,
    /// Whether deletion is possible, if reported in version 1.
    deletable: Option<bool>,
    /// How execution may be prevented, if reported in version 2.
    cancellation: Option<SepaCancellation>,
    /// Bank-reported version 2 SEPA order status.
    status: Option<String>,
}

impl ScheduledDebit {
    /// Returns the bank-assigned identifier.
    pub fn order_id(&self) -> Option<&str> {
        self.order_id.as_deref()
    }
    /// Returns the unmodified inventory descriptor and direct-debit document.
    pub fn document(&self) -> &Pain008 {
        &self.document
    }
    /// Returns the bank's amendment flag.
    pub fn amendable(&self) -> Option<bool> {
        self.amendable
    }
    /// Returns the version 1 delete flag or its version 2 C-code equivalent.
    pub fn deletable(&self) -> Option<bool> {
        self.deletable.or(self
            .cancellation
            .as_ref()
            .map(|c| matches!(c, SepaCancellation::Delete)))
    }
    /// Returns the bank-reported C-code without treating a reversal as deletion.
    pub fn cancellation(&self) -> Option<&SepaCancellation> {
        self.cancellation.as_ref()
    }
    /// Returns the version 2 order status.
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }
    /// Requires the bank-assigned identifier for a mutation.
    fn mutation_id(&self) -> Result<String, Error> {
        self.order_id
            .clone()
            .ok_or(Error::Protocol("no scheduled debit ID"))
    }
}

/// Reads all rows of one page, checking both the outer and XML accounts.
fn inventory_page(
    response: &ResponseSegments,
    source: (AccountId, u32),
    account: &International,
    inventory: DebitInventory,
    version: u16,
    formats: &[String],
) -> Result<Vec<ScheduledDebit>, Error> {
    response
        .data
        .iter()
        .map(|s| {
            macro_rules! fields {
                ($p:expr, $del:expr, $cancel:expr, $status:expr) => {{
                    let p = $p;
                    (
                        p.kontoverbindung_international,
                        p.sepa_descriptor,
                        p.sepa_pain_message,
                        p.auftragsidentifikation,
                        p.auftrag_aenderbar,
                        $del,
                        $cancel,
                        $status,
                    )
                }};
            }
            macro_rules! v1 {
                ($ty:ty) => {{
                    let row = s.decode_as::<$ty>().map_err(Error::Decode)?;
                    let del = row.auftrag_loeschbar;
                    fields!(row, del, None, None)
                }};
            }
            macro_rules! v2 {
                ($ty:ty) => {{
                    let mut row = s.decode_as::<$ty>().map_err(Error::Decode)?;
                    let cancel = row.sepaccode;
                    let status = row.status_sepaauftrag.take();
                    fields!(row, None, cancel, status)
                }};
            }
            let (outer, descriptor, bytes, order_id, amendable, deletable, cancellation, status) =
                match (inventory, version) {
                    (DebitInventory::Consumer, 1) => v1!(hi::Hidbs1),
                    (DebitInventory::Consumer, 2) => v2!(hi::Hidbs2),
                    (DebitInventory::Corporate, 1) => v1!(hi::Hibbs1),
                    (DebitInventory::Corporate, 2) => v2!(hi::Hibbs2),
                    _ => return Err(Error::Unsupported("debit inventory version")),
                };
            if outer.iban.as_ref() != Some(&account.iban)
                || outer.bic.as_ref() != Some(&account.bic)
                || !formats.contains(&descriptor)
            {
                return Err(Error::Protocol(
                    "unexpected inventory account or descriptor",
                ));
            }
            let document = Pain008::parse(bytes, descriptor.clone())
                .map_err(|_| Error::Protocol("invalid inventory pain.008"))?;
            if document.metadata().creditor != *account || family(&document)? != inventory {
                return Err(Error::Protocol("unexpected inventory document"));
            }
            Ok(ScheduledDebit {
                source,
                inventory,
                account: account.clone(),
                descriptor,
                document,
                order_id,
                amendable,
                deletable,
                cancellation,
                status,
            })
        })
        .collect()
}

/// Enforces the sequence-specific calendar maximum and a necessary lower bound.
/// The exact minimum uses the bank's business calendar. GV C.10.2.5.4.4
/// exempts a COR1 amendment from the minimum amendment lead time.
macro_rules! check_window {
    ($p:ident,$meta:expr,$days:expr,$amend:expr) => {{
        let m = $meta;
        let (min, max) = match m.sequence {
            Some(Sequence::Recurring | Sequence::Final) => (
                $p.minimale_vorlaufzeit_fnal_rcur,
                $p.maximale_vorlaufzeit_fnal_rcur,
            ),
            Some(Sequence::First | Sequence::OneOff) => (
                $p.minimale_vorlaufzeit_frst_ooff,
                $p.maximale_vorlaufzeit_frst_ooff,
            ),
            Some(Sequence::Representment) => return Err(Error::Unsupported("second presentment")),
            None => return Err(Error::Unsupported("missing collection sequence")),
        };
        if $days > max || ($days < min && !($amend && m.instrument == Instrument::Cor1)) {
            Err(Error::Unsupported(
                "collection date outside single debit window",
            ))
        } else {
            Ok::<(), Error>(())
        }
    }};
}

/// Returns the positive calendar distance from the German submission date.
fn lead_days(document: &Pain008) -> Result<u64, Error> {
    let today = crate::client::banking_now()?.date();
    let days = today
        .duration_until(document.metadata().collection_date)
        .as_secs()
        / 86400;
    if days <= 0 {
        return Err(Error::Protocol(
            "scheduled collection date must be in the future",
        ));
    }
    Ok(days as u64)
}

impl<T: Transport> Client<T> {
    /// Prevents reuse of rows from another account, dialog or older query.
    fn check_debit_source(&self, id: &AccountId, order: &ScheduledDebit) -> Result<(), Error> {
        if order.source != (*id, self.dialog.message_number()) {
            return Err(Error::Protocol(
                "refresh scheduled debit inventory before mutation",
            ));
        }
        Ok(())
    }

    /// Reads the complete scheduled inventory using only mutually supported formats.
    /// The caller supplies the creditor BIC because HIUPD does not contain it.
    pub fn list_scheduled_direct_debits(
        &mut self,
        id: &AccountId,
        bic: &Bic,
        inventory: DebitInventory,
    ) -> Operation<impl Future<Output = Result<Vec<ScheduledDebit>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let (job, bpd) = match inventory {
                DebitInventory::Consumer => ("HKDBS", "HIDBSS"),
                DebitInventory::Corporate => ("HKBBS", "HIBBSS"),
            };
            let version = caps.negotiate(id, job, bpd, &[1, 2])?;
            let account = International {
                iban: caps
                    .account(id)?
                    .iban
                    .clone()
                    .ok_or(Error::Unsupported("missing inventory IBAN"))?,
                bic: bic.clone(),
            };
            let local = match (inventory, version) {
                (DebitInventory::Consumer, 1) => {
                    self.debit_parameter::<hi::Hidbss1>()?;
                    vec![]
                }
                (DebitInventory::Corporate, 1) => {
                    self.debit_parameter::<hi::Hibbss1>()?;
                    vec![]
                }
                (DebitInventory::Consumer, 2) => {
                    self.debit_parameter::<hi::Hidbss2>()?
                        .parameter_bestand_terminierter_sepaeinzellastschriften
                        .unterstuetzte_sepadatenformate
                }
                (DebitInventory::Corporate, 2) => {
                    self.debit_parameter::<hi::Hibbss2>()?
                        .parameter_bestand_terminierter_sepafirmeneinzellastschriften
                        .unterstuetzte_sepadatenformate
                }
                _ => return Err(Error::Unsupported("single debit inventory version")),
            };
            let mut formats = self.debit_formats(local)?;
            formats.retain(|d| SUPPORTED_DESCRIPTORS.contains(&d.as_str()) && d != SCC);
            if formats.is_empty() {
                return Err(Error::Unsupported("no common inventory pain.008 format"));
            }
            let mut entries = vec![];
            let mut pages = Pages::default();
            let mut cursor = None;
            loop {
                macro_rules! query {
                    ($ty:ident) => {
                        self.exchange(hk::$ty {
                            kontoverbindung_international: kti(&account),
                            unterstuetzte_sepa_pain_messages: UnterstuetzteSepaPainMessagesV1 {
                                sepa_descriptor: formats.clone(),
                            },
                            von_datum: None,
                            bis_datum: None,
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: cursor,
                        })
                        .await?
                    };
                }
                let response = match (inventory, version) {
                    (DebitInventory::Consumer, 1) => query!(Hkdbs1),
                    (DebitInventory::Consumer, 2) => query!(Hkdbs2),
                    (DebitInventory::Corporate, 1) => query!(Hkbbs1),
                    (DebitInventory::Corporate, 2) => query!(Hkbbs2),
                    _ => return Err(Error::Unsupported("single debit inventory version")),
                };
                cursor = pages.next(&response)?;
                let page = inventory_page(
                    &response,
                    (*id, self.dialog.message_number()),
                    &account,
                    inventory,
                    version,
                    &formats,
                )?;
                if page.is_empty()
                    && cursor.is_none()
                    && !response.codes.iter().any(|c| c.message.code() == "3010")
                {
                    return Err(Error::Protocol("missing scheduled debit inventory"));
                }
                entries.extend(page);
                if cursor.is_none() {
                    for entry in &mut entries {
                        entry.source.1 = self.dialog.message_number();
                    }
                    return Ok(entries);
                }
            }
        })
    }

    /// Submits one checked CORE, B2B or dedicated COR1 order. Never retries.
    pub fn submit_scheduled_direct_debit(
        &mut self,
        id: &AccountId,
        document: &Pain008,
    ) -> Operation<impl Future<Output = Result<SingleDebitReceipt<OrderReceipt>, Error>>> {
        self.steps.clone().run(async move {
            family(document)?;
            let days = lead_days(document)?;
            let m = document.metadata();
            if self.capabilities().account(id)?.iban.as_ref() != Some(&m.creditor.iban) {
                return Err(Error::Protocol("wrong debit creditor"));
            }
            let (job, bpd, versions): (_, _, &[u16]) = match m.instrument {
                Instrument::Core => ("HKDSE", "HIDSES", &[1, 2]),
                Instrument::B2b => ("HKBSE", "HIBSES", &[1, 2]),
                Instrument::Cor1 if self.capabilities().parameter("HIDSCS", 1).is_some() => {
                    ("HKDSC", "HIDSCS", &[1])
                }
                Instrument::Cor1 => ("HKDSE", "HIDSES", &[2]),
                _ => return Err(Error::Unsupported("single debit instrument")),
            };
            let version = self.capabilities().negotiate(id, job, bpd, versions)?;
            let local = match (job, version) {
                ("HKDSC", 1) => {
                    let p = self
                        .debit_parameter::<hi::Hidscs1>()?
                        .parameter_terminierte_sepacor1einzellastschrift;
                    check_window!(p, m, days, false)?;
                    check_purposes(document, p.zulaessige_purpose_codes.as_deref())?;
                    p.unterstuetzte_sepadatenformate
                }
                ("HKDSE", 1) => {
                    let p = self
                        .debit_parameter::<hi::Hidses1>()?
                        .parameter_terminierte_sepaeinzellastschrift_einreichen;
                    check_window!(p, m, days, false)?;
                    vec![]
                }
                ("HKBSE", 1) => {
                    let p = self
                        .debit_parameter::<hi::Hibses1>()?
                        .parameter_terminierte_sepafirmeneinzellastschrift_einreichen;
                    check_window!(p, m, days, false)?;
                    vec![]
                }
                ("HKDSE", 2) => {
                    let p = self
                        .debit_parameter::<hi::Hidses2>()?
                        .parameter_terminierte_sepaeinzellastschrift_einreichen;
                    check_selectors(
                        document,
                        days,
                        &p.minimale_vorlaufzeit_sepalastschrift,
                        &p.maximale_vorlaufzeit_sepalastschrift,
                        p.zulaessige_purpose_codes.as_deref(),
                    )?;
                    p.unterstuetzte_sepadatenformate
                }
                ("HKBSE", 2) => {
                    let p = self
                        .debit_parameter::<hi::Hibses2>()?
                        .parameter_terminierte_sepafirmeneinzellastschrift_einreichen;
                    check_selectors(
                        document,
                        days,
                        &p.minimale_vorlaufzeit_sepafirmenlastschrift,
                        &p.maximale_vorlaufzeit_sepafirmenlastschrift,
                        p.zulaessige_purpose_codes.as_deref(),
                    )?;
                    p.unterstuetzte_sepadatenformate
                }
                _ => return Err(Error::Unsupported("single debit version")),
            };
            if !document.is_supported_by(&self.debit_formats(local)?) {
                return Err(Error::Unsupported("debit document not advertised"));
            }
            let order = Order {
                account: Account::International(m.creditor.clone()),
                descriptor: m.descriptor.clone(),
                document: document.xml().to_vec(),
            };
            macro_rules! submit {
                ($req:ident,$resp:ident) => {{
                    let response = self.exchange(hk::$req(order)).await?;
                    Ok(SingleDebitReceipt {
                        acknowledgement: receipt::<hi::$resp>(&response)?.0,
                        codes: response.codes,
                    })
                }};
            }
            match (job, version) {
                ("HKDSC", 1) => submit!(Hkdsc1, Hidsc1),
                ("HKDSE", 1) => submit!(Hkdse1, Hidse1),
                ("HKDSE", 2) => submit!(Hkdse2, Hidse2),
                ("HKBSE", 1) => submit!(Hkbse1, Hibse1),
                ("HKBSE", 2) => submit!(Hkbse2, Hibse2),
                _ => Err(Error::Unsupported("single debit version")),
            }
        })
    }

    /// Replaces all debit details using a freshly retrieved inventory entry.
    /// Retrieve the current inventory immediately before each amendment.
    pub fn amend_scheduled_direct_debit(
        &mut self,
        id: &AccountId,
        original: &ScheduledDebit,
        replacement: &Pain008,
    ) -> Operation<impl Future<Output = Result<SingleDebitReceipt<ChangedOrder>, Error>>> {
        self.steps.clone().run(async move {
            self.check_debit_source(id, original)?;
            check_replacement(original, replacement)?;
            let days = lead_days(replacement)?;
            let (job, bpd) = match original.inventory {
                DebitInventory::Consumer => ("HKDSA", "HIDSAS"),
                DebitInventory::Corporate => ("HKBSA", "HIBSAS"),
            };
            self.capabilities().negotiate(id, job, bpd, &[1])?;
            if self.capabilities().account(id)?.iban.as_ref() != Some(&original.account.iban) {
                return Err(Error::Protocol("wrong debit creditor"));
            }
            if !replacement.is_supported_by(&self.debit_formats(vec![])?) {
                return Err(Error::Unsupported("replacement format not advertised"));
            }
            macro_rules! amend {
                ($req:ident,$resp:ident,$params:ident,$group:ident) => {{
                    let p = self.debit_parameter::<hi::$params>()?.$group;
                    check_window!(p, replacement.metadata(), days, true)?;
                    let r = self
                        .exchange(hk::$req {
                            kontoverbindung_international: kti(&original.account),
                            sepa_descriptor: original.descriptor.clone(),
                            sepa_pain_message: replacement.xml().to_vec(),
                            auftragsidentifikation: original.mutation_id()?,
                        })
                        .await?;
                    let changed = receipt::<hi::$resp>(&r)?.0;
                    if changed
                        .previous_order_id
                        .as_ref()
                        .is_some_and(|s| Some(s) != original.order_id.as_ref())
                    {
                        return Err(Error::Protocol("unexpected prior debit ID"));
                    }
                    Ok(SingleDebitReceipt {
                        acknowledgement: changed,
                        codes: r.codes,
                    })
                }};
            }
            match original.inventory {
                DebitInventory::Consumer => amend!(
                    Hkdsa1,
                    Hidsa1,
                    Hidsas1,
                    parameter_terminierte_sepaeinzellastschrift_aendern
                ),
                DebitInventory::Corporate => amend!(
                    Hkbsa1,
                    Hibsa1,
                    Hibsas1,
                    parameter_terminierte_sepafirmeneinzellastschrift_aendern
                ),
            }
        })
    }

    /// Deletes the identified order, echoing the original XML only when required.
    pub fn cancel_scheduled_direct_debit(
        &mut self,
        id: &AccountId,
        original: &ScheduledDebit,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.check_debit_source(id, original)?;
            if original.deletable() == Some(false) {
                return Err(Error::Unsupported("debit is not deletable"));
            }
            let (job, bpd) = match original.inventory {
                DebitInventory::Consumer => ("HKDSL", "HIDSLS"),
                DebitInventory::Corporate => ("HKBSL", "HIBSLS"),
            };
            self.capabilities().negotiate(id, job, bpd, &[1])?;
            if self.capabilities().account(id)?.iban.as_ref() != Some(&original.account.iban) {
                return Err(Error::Protocol("wrong debit creditor"));
            }
            let details = match original.inventory {
                DebitInventory::Consumer => {
                    self.debit_parameter::<hi::Hidsls1>()?
                        .senden_der_auftragsdaten_erforderlich
                }
                DebitInventory::Corporate => {
                    self.debit_parameter::<hi::Hibsls1>()?
                        .parameter_loeschung_terminierter_sepafirmeneinzellastschriften
                        .senden_der_auftragsdaten_erforderlich
                }
            };
            macro_rules! delete {
                ($req:ident) => {
                    self.exchange(hk::$req {
                        kontoverbindung_international: kti(&original.account),
                        sepa_descriptor: details.then(|| original.descriptor.clone()),
                        sepa_pain_message: details.then(|| original.document.xml().to_vec()),
                        auftragsidentifikation: original.mutation_id()?,
                    })
                    .await?
                };
            }
            let response = match original.inventory {
                DebitInventory::Consumer => delete!(Hkdsl1),
                DebitInventory::Corporate => delete!(Hkbsl1),
            };
            require_acceptance(&response)?;
            if !response.data.is_empty() {
                return Err(Error::Protocol("unexpected deletion data; do not resubmit"));
            }
            Ok(response.codes)
        })
    }
}

/// Validates the local instrument, sequence and purpose against version 2 BPD.
fn check_selectors(
    document: &Pain008,
    days: u64,
    min: &str,
    max: &str,
    purposes: Option<&str>,
) -> Result<(), Error> {
    let m = document.metadata();
    let sequence = m
        .sequence
        .as_ref()
        .ok_or(Error::Unsupported("missing single debit sequence"))?;
    if !advertised_days(min, &m.instrument, sequence, true).is_some_and(|minimum| days >= minimum)
        || !advertised_days(max, &m.instrument, sequence, false)
            .is_some_and(|maximum| days <= maximum)
    {
        return Err(Error::Unsupported(
            "single debit instrument or sequence not advertised",
        ));
    }
    check_purposes(document, purposes)
}

/// Constructs the creditor's international account group.
fn kti(account: &International) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: Some(account.iban.clone()),
        bic: Some(account.bic.clone()),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    }
}

/// Requires exactly one referenced order acknowledgement.
fn receipt<P: SegmentPayload>(response: &ResponseSegments) -> Result<P, Error> {
    require_acceptance(response)?;
    let mut matching = response.data.iter().filter(|s| s.seg_type() == P::TYPE);
    let segment = matching
        .next()
        .ok_or(Error::Protocol("missing scheduled debit acknowledgement"))?;
    if matching.next().is_some() {
        return Err(Error::Protocol("duplicate scheduled debit acknowledgement"));
    }
    segment.decode_as().map_err(Error::Decode)
}

/// Selects the documented inventory family for a collection instrument.
fn family(document: &Pain008) -> Result<DebitInventory, Error> {
    if document.metadata().sequence.is_none() {
        return Err(Error::Unsupported("single debit requires a sequence type"));
    }
    if document.metadata().descriptor == SCC {
        return Err(Error::Unsupported("SCC is not an individual direct debit"));
    }
    if document.metadata().count != 1 {
        return Err(Error::Protocol("single debit requires one transaction"));
    }
    match document.metadata().instrument {
        Instrument::Core | Instrument::Cor1 => Ok(DebitInventory::Consumer),
        Instrument::B2b => Ok(DebitInventory::Corporate),
        _ => Err(Error::Unsupported("unsupported single debit instrument")),
    }
}

/// Prevents changing the creditor account or the bank's inventory schema.
fn check_replacement(original: &ScheduledDebit, document: &Pain008) -> Result<(), Error> {
    if original.amendable == Some(false) {
        return Err(Error::Unsupported("scheduled debit not amendable"));
    }
    if family(document)? != original.inventory
        || original.descriptor != document.metadata().descriptor
        || original.account != document.metadata().creditor
        || document.metadata().instrument != original.document.metadata().instrument
    {
        return Err(Error::Protocol(
            "replacement does not match scheduled debit",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{Client, DebitInventory, Pain008, inventory_page};
    use crate::{
        client::capabilities::Capabilities,
        dialog::{DialogConfig, request::ResponseSegments},
        parse_message,
        transport::Transport,
    };

    /// Canonical schema supported by the fixture bank.
    const FORMAT: &str = "urn:iso:std:iso:20022:tech:xsd:pain.008.001.02";
    /// Synthetic international creditor account.
    const IBAN: &str = "DE89370400440532013000";
    /// Builds a single collection with a mandate and known creditor.
    fn xml(instrument: &str) -> String {
        let date = crate::client::banking_now()
            .expect("bank timezone")
            .date()
            .checked_add(jiff::Span::new().days(30))
            .expect("collection date");
        format!(
            r#"<Document xmlns="{FORMAT}"><CstmrDrctDbtInitn><GrpHdr><NbOfTxs>1</NbOfTxs></GrpHdr><PmtInf><PmtMtd>DD</PmtMtd><PmtTpInf><LclInstrm><Cd>{instrument}</Cd></LclInstrm><SeqTp>OOFF</SeqTp></PmtTpInf><ReqdColltnDt>{date}</ReqdColltnDt><CdtrAcct><Id><IBAN>{IBAN}</IBAN></Id></CdtrAcct><CdtrAgt><FinInstnId><BIC>COBADEFFXXX</BIC></FinInstnId></CdtrAgt><DrctDbtTxInf><InstdAmt Ccy="EUR">12.34</InstdAmt><DrctDbtTx><MndtRltdInf><MndtId>mandate</MndtId><DtOfSgntr>2020-12-01</DtOfSgntr></MndtRltdInf></DrctDbtTx><Dbtr><Nm>Example</Nm></Dbtr><DbtrAcct><Id><IBAN>{IBAN}</IBAN></Id></DbtrAcct></DrctDbtTxInf></PmtInf></CstmrDrctDbtInitn></Document>"#
        )
    }

    /// A valid consumer row must not hide a second row from another job.
    #[test]
    fn mixed_inventory_families_fail_the_page() {
        let caps = Capabilities::from_init(&parse_message(
            b"HIUPD:9:6:4+1234567::280:10020030+DE89370400440532013000+12345+1+EUR+Holder++Merchant'",
        ).expect("account")).expect("UPD");
        let id = *caps.accounts().next().expect("inventory account").0;
        let xml = xml("CORE");
        let doc = Pain008::parse(xml.as_bytes().to_vec(), FORMAT.into()).expect("document");
        let row = format!(
            "+{IBAN}:COBADEFFXXX+{}+@{}@{xml}+id+J+J'",
            FORMAT.replace(':', "?:"),
            xml.len()
        );
        let mut r = ResponseSegments::new();
        r.data = parse_message(format!("HIDBS:4:1:3{row}HIBBS:5:1:3{row}").as_bytes())
            .expect("inventory");
        let read = |r: &ResponseSegments| {
            inventory_page(
                r,
                (id, 1),
                &doc.metadata().creditor,
                DebitInventory::Consumer,
                1,
                &[FORMAT.into()],
            )
        };
        assert!(read(&r).is_err());
        r.data.pop();
        assert_eq!(read(&r).expect("consumer page").len(), 1);
    }

    /// Peer returning one complete scheduled collection workflow.
    struct Peer {
        /// Message counter, detecting duplicate mutations.
        call: AtomicUsize,
        /// Collection instrument to advertise and verify.
        instrument: &'static str,
        /// Selected inventory and creation generation.
        version: u16,
        /// Payment bytes fixed before the first exchange.
        document: String,
    }
    impl Transport for Peer {
        type Error = Infallible;
        async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.call.fetch_add(1, Ordering::SeqCst) + 1;
            let family = if self.instrument == "B2B" { 'B' } else { 'D' };
            let version = self.version;
            let create = if self.instrument == "COR1" && version == 1 {
                "DSC".to_owned()
            } else {
                format!("{family}SE")
            };
            let doc = &self.document;
            let descriptor = FORMAT.replace(':', "?:");
            let selector = if self.instrument == "B2B" { "" } else { "2;" };
            let limits = match (version, self.instrument) {
                (1, "COR1") => format!("1:99:1:99::{descriptor}"),
                (1, _) => "1:99:1:99".into(),
                _ => format!("{selector}0;1;120000:{selector}0;99::{descriptor}"),
            };
            let inventory_formats = if version == 2 {
                format!(":{descriptor}")
            } else {
                String::new()
            };
            let flags = if version == 2 { "3+J+1" } else { "J+J" };
            let detail = if version == 2 { "J" } else { "N" };
            let (expected, body, count) = match n {
                1 => (
                    "HKIDN".to_owned(),
                    format!(
                        "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'HI{family}BSS:4:{version}:4+1+1+1+N:N{inventory_formats}'HI{family}SAS:5:1:4+1+1+1+1:99:1:99'HI{family}SLS:6:1:4+1+1+1+{detail}'HI{create}S:7:{version}:4+1+1+1+{limits}'HISPAS:8:1:4+1+1+1+J:J:J:{descriptor}'HIPINS:9:1:4+1+1+0+:::::HK{family}BS:N:HK{family}SA:N:HK{family}SL:N:HK{create}:N'HIUPA:10:4:4+12345+4+1'HIUPD:11:6:4+1234567::280:10020030+{IBAN}+12345+1+EUR+Holder++Giro++HK{family}BS:1+HK{family}SA:1+HK{family}SL:1+HK{create}:1'"
                    ),
                    10,
                ),
                2 => (
                    format!("HK{create}"),
                    format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::OK'HI{create}:4:{version}:3+id-one'"
                    ),
                    3,
                ),
                3 | 5 => (
                    format!("HK{family}BS"),
                    format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HI{family}BS:4:{version}:3+{IBAN}:COBADEFFXXX+{descriptor}+@{}@{doc}+id-one+{flags}'",
                        doc.len()
                    ),
                    3,
                ),
                4 => (
                    format!("HK{family}SA"),
                    format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::OK'HI{family}SA:4:1:3+id-one+id-one'"
                    ),
                    3,
                ),
                6 => (
                    format!("HK{family}SL"),
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'".into(),
                    2,
                ),
                _ => panic!("unexpected debit request"),
            };
            let outer = parse_message(request).expect("message");
            let inner = parse_message(outer[2].de(0, 0).expect("body")).expect("signed segments");
            let job = inner
                .iter()
                .find(|s| s.seg_type() == expected)
                .expect("expected debit workflow request");
            if matches!(n, 2 | 3 | 5) {
                assert_eq!(job.version(), version);
            }
            if matches!(n, 2 | 4) || (n == 6 && version == 2) {
                assert_eq!(job.de(2, 0), Some(doc.as_bytes()));
            }
            if matches!(n, 4 | 6) {
                assert_eq!(job.de(3, 0), Some(&b"id-one"[..]));
            }
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{}:1+{n}'",
                body.len(),
                count + 2
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    #[tokio::test]
    async fn single_debit_cycle_preserves_bank_document_and_receipts() {
        for (instrument, version) in [
            ("CORE", 1),
            ("CORE", 2),
            ("B2B", 1),
            ("B2B", 2),
            ("COR1", 1),
            ("COR1", 2),
        ] {
            let bytes = xml(instrument);
            let mut client = Client::new(
                Peer {
                    call: AtomicUsize::new(0),
                    instrument,
                    version,
                    document: bytes.clone(),
                },
                DialogConfig {
                    bank_code: "10020030".into(),
                    user_id: "12345".into(),
                    pin: Secret::new("fixture".into()),
                    system_id: Some("2".into()),
                },
            );
            assert!(matches!(
                client.login().await.expect("initialization"),
                crate::client::login::LoginStep::Ready
            ));
            let id = *client
                .capabilities()
                .accounts()
                .next()
                .expect("fixture account")
                .0;
            let doc = Pain008::parse(bytes.into_bytes(), FORMAT.into()).expect("document");
            assert_eq!(
                client
                    .submit_scheduled_direct_debit(&id, &doc)
                    .await
                    .expect("created")
                    .acknowledgement
                    .order_id
                    .as_deref(),
                Some("id-one")
            );
            let inventory = if instrument == "B2B" {
                DebitInventory::Corporate
            } else {
                DebitInventory::Consumer
            };
            let mut entries = client
                .list_scheduled_direct_debits(&id, &doc.metadata().creditor.bic, inventory)
                .await
                .expect("inventory");
            assert_eq!(entries.len(), 1);
            let entry = entries.pop().expect("inventory order");
            assert_eq!(entry.deletable(), Some(true));
            assert_eq!(entry.document().mandates()[0].id, "mandate");
            assert_eq!(
                client
                    .amend_scheduled_direct_debit(&id, &entry, &doc)
                    .await
                    .expect("amended")
                    .acknowledgement
                    .order_id,
                "id-one"
            );
            assert!(
                client
                    .cancel_scheduled_direct_debit(&id, &entry)
                    .await
                    .is_err()
            );
            let entry = client
                .list_scheduled_direct_debits(&id, &doc.metadata().creditor.bic, inventory)
                .await
                .expect("refresh inventory")
                .pop()
                .expect("current order");
            assert_eq!(
                client
                    .cancel_scheduled_direct_debit(&id, &entry)
                    .await
                    .expect("deleted")[0]
                    .message
                    .code(),
                "0020"
            );
        }
    }
}
