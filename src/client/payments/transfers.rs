//! SEPA credit transfers with bank-specific limits and authorization.

use self::{document::TransferDocument, policy::Policy, single::Single};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        operation::Operation,
        payments::{inventory::ScheduledDetails, verification},
    },
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        Amount, Decimal,
        administration::parameters::{Limit, LimitKind},
        business::{
            sal::{Account, International},
            transactions::ChangedOrder,
        },
        catalog::sepa::Order,
        schema::{codes::SepaCancellation, layouts::KontoverbindungInternationalV1 as Kti},
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

pub mod document;
pub mod euro;
mod policy;
pub(super) mod single;
#[cfg(test)]
mod tests;

/// The bank's response to submission, not proof of settlement.
pub struct TransferReceipt {
    /// Bank-specific feedback including reference numbers and follow-up advice.
    pub feedback: Vec<ResponseCode>,
    /// Identifiers and status supplied for the order.
    pub orders: Vec<TransferReference>,
}

/// Bank-issued transfer reference and associated follow-up information.
#[derive(Default)]
pub struct TransferReference {
    /// Current order ID, when returned.
    pub order_id: Option<String>,
    /// Replaced ID after amendment.
    pub previous_order_id: Option<String>,
    /// Cancellation procedure applicable to the order.
    pub cancellation: Option<SepaCancellation>,
    /// Processing status of an instant single transfer.
    pub status: Option<String>,
}

/// Builds the layout used by ordinary single transfers.
fn order(k: Kti, doc: TransferDocument<'_>) -> Result<Order, Error> {
    Ok(Order {
        account: Account::International(International {
            iban: k.iban.ok_or(Error::Protocol("missing debtor IBAN"))?,
            bic: k.bic.ok_or(Error::Protocol("missing debtor BIC"))?,
        }),
        descriptor: doc.descriptor().to_owned(),
        document: doc.bytes().to_vec(),
    })
}

/// Enforces an exact per-order limit; cumulative usage is not locally knowable.
fn check_limit(limit: &Limit, cents: u64) -> Result<(), Error> {
    let amount = limit
        .amount
        .as_ref()
        .filter(|a| matches!(limit.kind, LimitKind::SingleOrder) && a.currency.as_str() == "EUR")
        .ok_or(Error::Unsupported(
            "cannot evaluate account or transaction limit",
        ))?;
    if u128::from(cents) * 10u128.pow(amount.value.scale().into())
        > u128::from(amount.value.coefficient()) * 100
    {
        return Err(Error::Unsupported("transfer exceeds order limit"));
    }
    Ok(())
}

/// Preserves only the feedback codes for reconciliation after submission.
fn unconfirmed(codes: &[ResponseCode]) -> Error {
    Error::Unconfirmed {
        codes: codes.iter().map(|c| c.message.code().to_owned()).collect(),
    }
}

/// Returns the sole disposition, if present, separately from job-specific advice.
fn disposition(r: &ResponseSegments, notice: impl Fn(&str) -> bool) -> Result<Option<bool>, Error> {
    let mut executed = None;
    for entry in &r.codes {
        match entry.message.code() {
            code @ ("0010" | "0020") => {
                if executed.replace(code == "0020").is_some() {
                    return Err(unconfirmed(&r.codes));
                }
            }
            code if notice(code) => (),
            _ => return Err(unconfirmed(&r.codes)),
        }
    }
    Ok(executed)
}

/// Requires one explicit acceptance and distinguishes execution from receipt.
pub(in crate::client) fn accepted(r: &ResponseSegments, notices: &[&str]) -> Result<bool, Error> {
    disposition(r, |code| notices.contains(&code))?.ok_or_else(|| unconfirmed(&r.codes))
}

/// Requires the entire data reply to be one confirmation of the expected layout.
pub(in crate::client) fn single_confirmation<P: SegmentPayload>(
    r: &ResponseSegments,
) -> Result<P, Error> {
    let [segment] = r.data.as_slice() else {
        return Err(unconfirmed(&r.codes));
    };
    segment.decode_as().map_err(|_| unconfirmed(&r.codes))
}

/// A deletion returns only feedback, never business data.
pub(in crate::client) fn deletion_disposition(
    r: &ResponseSegments,
    notices: &[&str],
) -> Result<bool, Error> {
    if !r.data.is_empty() {
        return Err(unconfirmed(&r.codes));
    }
    accepted(r, notices)
}

/// A reassignment must include the old ID; otherwise the current ID must match.
pub(in crate::client) fn checked_change(
    order: ChangedOrder,
    requested: Option<&str>,
    codes: &[ResponseCode],
) -> Result<ChangedOrder, Error> {
    let original = order
        .previous_order_id
        .as_deref()
        .unwrap_or(&order.order_id);
    if Some(original) != requested {
        return Err(unconfirmed(codes));
    }
    Ok(order)
}

/// Requires an explicit correlated acceptance or follow-up instruction.
fn receipt(
    job: &str,
    v: u16,
    amend: Option<&str>,
    r: ResponseSegments,
) -> Result<TransferReceipt, Error> {
    let follow_up = |code: &str| {
        matches!(
            (job, code),
            ("HKIPZ", "3045" | "3046") | ("HKIPM" | "HKIPE", "3046" | "3047") | ("HKIPE", "3048")
        )
    };
    let inquiry = job == "HKIPZ" && r.codes.iter().any(|c| c.message.code() == "3045");
    if inquiry && (r.data.len() != 1 || r.codes.iter().any(|c| c.message.code() == "3046")) {
        return Err(Error::Protocol(
            "missing or ambiguous instant status reference; do not resubmit",
        ));
    }
    let outcome = disposition(&r, |code| {
        code == "3070"
            || follow_up(code)
            || inquiry && code == "3982"
            || code == "3030" && matches!(job, "HKCSE" | "HKCME")
    })?;
    if outcome.is_none() && !r.codes.iter().any(|c| follow_up(c.message.code())) {
        return Err(unconfirmed(&r.codes));
    }
    let mut orders = Vec::new();
    if matches!(job, "HKCVE" | "HKCSE" | "HKCSA" | "HKCME") && r.data.len() != 1 {
        return Err(unconfirmed(&r.codes));
    }
    for seg in r.data {
        macro_rules! read {
            ($ty:ty) => {
                seg.decode_as::<$ty>().map_err(Error::Decode)?
            };
        }
        macro_rules! batch {
            ($ty:ty) => {{
                let row = read!($ty);
                TransferReference {
                    order_id: Some(row.auftragsidentifikation),
                    cancellation: row.sepaccode,
                    ..Default::default()
                }
            }};
        }
        macro_rules! single {
            ($ty:ty) => {{
                let row = read!($ty);
                TransferReference {
                    order_id: Some(row.auftragsidentifikation),
                    cancellation: row.sepaccode,
                    status: row.status_sepaauftrag,
                    ..Default::default()
                }
            }};
        }
        let reference = match (job, v) {
            ("HKIPZ", 1) => single!(hi::Hiipz1),
            ("HKIPZ", 2) => single!(hi::Hiipz2),
            ("HKIPM", 1) => batch!(hi::Hiipm1),
            ("HKIPM", 2) => batch!(hi::Hiipm2),
            ("HKIPE", 1) => batch!(hi::Hiipe1),
            ("HKIPE", 2) => batch!(hi::Hiipe2),
            ("HKCSE", 1) => TransferReference {
                order_id: read!(hi::Hicse1).0.order_id,
                ..Default::default()
            },
            ("HKCVE", 1) => TransferReference {
                order_id: read!(hi::Hicve1).0.order_id,
                ..Default::default()
            },
            ("HKCME", 1) => TransferReference {
                order_id: read!(hi::Hicme1).0.order_id,
                ..Default::default()
            },
            ("HKCSA", 1) => {
                let r = checked_change(read!(hi::Hicsa1).0, amend, &r.codes)?;
                TransferReference {
                    order_id: Some(r.order_id),
                    previous_order_id: r.previous_order_id,
                    ..Default::default()
                }
            }
            _ => {
                return Err(Error::Protocol(
                    "unexpected transfer confirmation; do not resubmit",
                ));
            }
        };
        orders.push(reference);
    }
    if orders.is_empty()
        && r.codes
            .iter()
            .any(|c| matches!(c.message.code(), "3047" | "3048"))
    {
        return Err(Error::Protocol(
            "instant status requested without order ID; do not resubmit",
        ));
    }
    if inquiry && r.codes.iter().any(|c| c.message.code() == "3982") {
        tracing::warn!(
            job,
            code = "3982",
            "Bank supplied additional status notices with 3045; instant payment outcome pending"
        );
    }
    Ok(TransferReceipt {
        feedback: r.codes,
        orders,
    })
}

/// Defines a flat operation with a fixed request identity and no raw job selector.
macro_rules! transfer {
    ($(#[$attr:meta])* $name:ident,$job:literal,$param:literal $(,$id:ident)?)=>{
        $(#[$attr])* pub fn $name(&mut self,account:&AccountId,$($id:&str,)? document:TransferDocument<'_>)->Operation<impl Future<Output=Result<TransferReceipt,Error>>>{
            self.steps.clone().run(self.submit_credit(account,$job,$param,document,transfer!(@id $($id)?)))
        }
    };
    (@id)=>{None}; (@id $id:ident)=>{Some($id)};
}

impl<T: Transport> Client<T> {
    transfer!(/// Submits one immediate SEPA credit transfer.
        send_transfer,"HKCCS","HICCSS");
    transfer!(/// Submits a batch without requesting individual bookings.
        send_transfer_batch,"HKCCM","HICCMS");
    transfer!(/// Transfers to an eligible recipient checked against the bank's current list.
        send_transfer_to_recipient,"HKCUM","HICUMS");
    transfer!(/// Submits one DFU urgent credit transfer.
        send_urgent_transfer,"HKCSU","HICSUS");
    transfer!(/// Submits a batch of urgent transfers.
        send_urgent_transfer_batch,"HKCMU","HICMUS");
    transfer!(/// Submits one instant transfer without consenting to conversion.
        send_instant_transfer,"HKIPZ","HIIPZS");
    transfer!(/// Submits an instant batch without consenting to conversion.
        send_instant_transfer_batch,"HKIPM","HIIPMS");
    transfer!(/// Schedules an instant batch without consenting to conversion.
        schedule_instant_transfer_batch,"HKIPE","HIIPES");
    transfer!(/// Schedules a single transfer using the supplied execution date.
        schedule_transfer,"HKCSE","HICSES");
    transfer!(/// Schedules a batch with a common execution date.
        schedule_transfer_batch,"HKCME","HICMES");
    transfer!(/// Replaces a scheduled transfer identified by its bank-issued ID.
        amend_scheduled_transfer,"HKCSA","HICSAS",order_id);
    transfer!(/// Stores a supplied single transfer for later use without execution.
        prepare_transfer,"HKCVE","HICVES");
    transfer!(/// Replaces a stored transfer without executing it.
        amend_prepared_transfer,"HKCVA","HICVAS",order_id);

    /// Refreshes the inventory and binds a replacement to one changeable order.
    async fn check_transfer_amendment(
        &mut self,
        account: &AccountId,
        job: &str,
        id: &str,
        descriptor: &str,
    ) -> Result<(), Error> {
        let mut found = false;
        let mut check = |old_id: Option<&str>, fmt: &str, permitted: bool| -> Result<(), Error> {
            if old_id == Some(id) {
                if found || fmt != descriptor || !permitted {
                    return Err(Error::Unsupported(
                        "ambiguous, incompatible or non-changeable transfer",
                    ));
                }
                found = true;
            }
            Ok(())
        };
        if job == "HKCVA" {
            for item in self.prepared_transfers(account).await? {
                let d = item.details();
                check(Some(&d.auftragsidentifikation), &d.sepa_descriptor, true)?;
            }
        } else {
            for item in self.scheduled_transfers(account).await? {
                match item.details() {
                    ScheduledDetails::Flags(d) => check(
                        d.auftragsidentifikation.as_deref(),
                        &d.sepa_descriptor,
                        d.auftrag_aenderbar == Some(true),
                    )?,
                    ScheduledDetails::Status(d) => check(
                        d.auftragsidentifikation.as_deref(),
                        &d.sepa_descriptor,
                        d.auftrag_aenderbar == Some(true),
                    )?,
                }
            }
        }
        if found {
            Ok(())
        } else {
            Err(Error::Unsupported("order not found in current inventory"))
        }
    }

    /// Checks the selected document against the debtor, job and both UPD limits.
    fn validate_credit(
        &self,
        id: &AccountId,
        job: &str,
        policy: &Policy,
        k: &Kti,
        doc: TransferDocument<'_>,
    ) -> Result<document::Summary, Error> {
        let iban = k
            .iban
            .as_ref()
            .ok_or(Error::Protocol("missing debtor IBAN"))?;
        let summary = doc.inspect(iban.as_str(), k.bic.as_ref().map(|b| b.as_str()))?;
        policy.check(job, &summary)?;
        let row = self.capabilities().account(id)?;
        for limit in row.limit.iter().chain(
            row.permissions
                .iter()
                .filter(|p| p.transaction == job)
                .filter_map(|p| p.limit.as_ref()),
        ) {
            check_limit(limit, summary.cents)?;
        }
        Ok(summary)
    }

    /// Applies user and bank constraints before sending the one mutation.
    async fn submit_credit(
        &mut self,
        id: &AccountId,
        job: &'static str,
        param: &'static str,
        doc: TransferDocument<'_>,
        amend: Option<&str>,
    ) -> Result<TransferReceipt, Error> {
        let versions: &[u16] = if matches!(job, "HKIPE" | "HKIPZ" | "HKIPM") {
            &[1, 2]
        } else {
            &[1]
        };
        let caps = self.capabilities();
        let v = caps.negotiate(id, job, param, versions)?;
        let segment = caps
            .parameter(param, v)
            .ok_or(Error::Unsupported("missing transfer parameters"))?;
        let policy = Policy::decode(job, v, segment)?;
        verification::guard(self, job)?;
        let formats = if policy.formats.is_empty() {
            self.pain_formats()?
        } else {
            policy.formats.clone()
        };
        if !formats.iter().any(|s| s == doc.descriptor()) {
            return Err(Error::Unsupported("unadvertised transfer format"));
        }
        if let Some(order_id) = amend {
            self.check_transfer_amendment(id, job, order_id, doc.descriptor())
                .await?;
        }
        let k = self.payment_account(id).await?;
        let summary = self.validate_credit(id, job, &policy, &k, doc)?;
        if job == "HKCUM" {
            let (iban, bic) = doc.recipient()?;
            if !self.transfer_recipients(id).await?.iter().any(|r| {
                let a = &r.kontoverbindung_international_empfaenger;
                a.iban.as_ref().is_some_and(|v| v.as_str() == iban)
                    && a.bic.as_ref().is_some_and(|v| v.as_str() == bic)
            }) {
                return Err(Error::Unsupported("creditor is not a permitted recipient"));
            }
        }
        let total = if policy.total {
            Some(Amount {
                value: Decimal::from_parts(summary.cents, 2)
                    .map_err(|_| Error::Protocol("batch total exceeds wire limit"))?,
                currency: "EUR"
                    .parse()
                    .map_err(|_| Error::Protocol("invalid batch currency"))?,
            })
        } else {
            None
        };
        let descriptor = doc.descriptor().to_owned();
        macro_rules! send {
            ($p:expr) => {
                self.exchange($p).await?
            };
        }
        macro_rules! body {($ty:ident $(,$field:ident=$value:expr)*)=>{hk::$ty{kontoverbindung_international:k,sepa_descriptor:descriptor,sepa_pain_message:doc.bytes().to_vec(),$($field:$value,)*}}}
        macro_rules! batch {($ty:ident $(,$field:ident=$value:expr)*)=>{send!(body!($ty,summenfeld=total $(,$field=$value)*))}}
        let r = match (job, v) {
            ("HKCCS" | "HKIPZ", _) => {
                self.send_single(Single::new(job, v, k, doc, policy.conversion)?)
                    .await?
            }
            ("HKCSE", 1) => send!(hk::Hkcse1(order(k, doc)?)),
            ("HKCUM", 1) => send!(body!(Hkcum1)),
            ("HKCSU", 1) => send!(body!(Hkcsu1)),
            ("HKCSA", 1) => send!(body!(
                Hkcsa1,
                auftragsidentifikation = amend
                    .ok_or(Error::Protocol("missing amendment ID"))?
                    .to_owned()
            )),
            ("HKCVE", 1) => send!(hk::Hkcve1 {
                kontoverbindung_international: k,
                sepa_descriptor: descriptor,
                sepa_pain_message_skeleton: doc.bytes().to_vec()
            }),
            ("HKCVA", 1) => send!(hk::Hkcva1 {
                kontoverbindung_international: k,
                sepa_descriptor: descriptor,
                sepa_pain_message_skeleton: doc.bytes().to_vec(),
                auftragsidentifikation: amend
                    .ok_or(Error::Protocol("missing amendment ID"))?
                    .to_owned()
            }),
            ("HKCCM", 1) => batch!(Hkccm1, einzelbuchung_gewuenscht = None),
            ("HKCMU", 1) => batch!(Hkcmu1, einzelbuchung_gewuenscht = None),
            ("HKCME", 1) => batch!(Hkcme1, einzelbuchung_gewuenscht = None),
            ("HKIPM", 1) => batch!(Hkipm1),
            ("HKIPM", 2) => batch!(
                Hkipm2,
                umwandlung_nach_sepaueberweisung_zulaessig = policy.conversion.then_some(false)
            ),
            ("HKIPE", 1) => batch!(Hkipe1),
            ("HKIPE", 2) => batch!(
                Hkipe2,
                umwandlung_nach_sepaueberweisung_zulaessig = policy.conversion.then_some(false)
            ),
            _ => return Err(Error::Unsupported("unsupported transfer version")),
        };
        self.confirm_mutation(receipt(job, v, amend, r))
    }
}
