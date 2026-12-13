//! One-shot standing order mutations and their acknowledgments.

use std::num::NonZeroU8;

use jiff::civil::{Date, date};

use super::{
    StandingOrder,
    schedule::{Schedule, virtual_date},
};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        operation::Operation,
        payments::{
            transfers::{
                accepted, checked_change, deletion_disposition, document::TransferDocument,
                single_confirmation,
            },
            verification::guard,
        },
    },
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        business::transactions::ChangedOrder,
        schema::{
            VirtualDate,
            codes::ScheduleUnit,
            layouts::{AussetzungV3, DauerauftragdetailsV3},
        },
    },
    segments::{hi, hk},
    transport::Transport,
};

/// Builds an immediate cancellation from one fresh, identified inventory item.
fn deletion(order: StandingOrder, requires_data: bool) -> Result<hk::Hkcdl1, Error> {
    if order.cancellable != Some(true) || order.id.is_none() {
        return Err(Error::Unsupported("standing order cannot be cancelled"));
    }
    Ok(hk::Hkcdl1 {
        kontoverbindung_international: order.debtor,
        sepa_descriptor: requires_data.then_some(order.descriptor),
        sepa_pain_message: requires_data.then_some(order.payment),
        ausfuehrungsdatum: None,
        auftragsidentifikation: order.id,
        dauerauftragdetails: order.schedule,
    })
}

#[cfg(test)]
mod tests;

/// The referenced bank disposition, not a guarantee of later execution.
pub struct Confirmation {
    /// Whether the bank reported execution rather than acceptance for processing.
    pub executed: bool,
    /// Identifier valid after the request, if assigned.
    pub order_id: Option<String>,
    /// Original feedback, including any bank corrections to the schedule.
    pub feedback: Vec<ResponseCode>,
}

/// Correlates the bank's new standing order identity with the original.
fn changed(r: &ResponseSegments, order: ChangedOrder, id: &str) -> Result<Confirmation, Error> {
    Ok(Confirmation {
        executed: accepted(r, &[])?,
        order_id: Some(checked_change(order, Some(id), &r.codes)?.order_id),
        feedback: r.codes.clone(),
    })
}

/// Compares bank dates without normalizing virtual month ends.
fn date_key(d: &VirtualDate) -> (u16, u8, u8) {
    (d.year, d.month, d.day)
}

/// Refuses to overwrite a changed snapshot or silently precede a queued change.
fn check_pending(order: &StandingOrder, states: &[StandingOrder]) -> Result<(), Error> {
    let [current] = states else {
        return Err(Error::Unsupported(
            "review pending standing order changes before amendment",
        ));
    };
    let a = &order.schedule;
    let b = &current.schedule;
    if current.suspension.is_some()
        || current.debtor.iban != order.debtor.iban
        || current.debtor.bic != order.debtor.bic
        || current.descriptor != order.descriptor
        || current.payment != order.payment
        || date_key(&a.erstmals_ausfuehren_am) != date_key(&b.erstmals_ausfuehren_am)
        || a.letztmals_ausfuehren_am.as_ref().map(date_key)
            != b.letztmals_ausfuehren_am.as_ref().map(date_key)
        || a.zeiteinheit != b.zeiteinheit
        || a.turnus != b.turnus
        || a.ausfuehrungstag != b.ausfuehrungstag
    {
        return Err(Error::Protocol(
            "standing order changed during inventory retrieval",
        ));
    }
    Ok(())
}

/// Verifies an end date on an ordinary weekly or monthly recurrence.
fn execution_date(s: &DauerauftragdetailsV3, end: Date) -> bool {
    let v = &s.erstmals_ausfuehren_am;
    let Ok(start) = Date::new(v.year as i16, v.month as i8, v.day as i8) else {
        return false;
    };
    if start > end || s.turnus == 0 {
        return false;
    }
    match s.zeiteinheit {
        ScheduleUnit::Month => {
            let months = (i32::from(end.year()) - i32::from(start.year())) * 12
                + i32::from(end.month())
                - i32::from(start.month());
            (1..=28).contains(&s.ausfuehrungstag)
                && start.day() == end.day()
                && end.day() as u64 == s.ausfuehrungstag
                && (months as u64).is_multiple_of(s.turnus)
        }
        ScheduleUnit::Week => {
            start.weekday().to_monday_one_offset() as u64 == s.ausfuehrungstag
                && start
                    .until(end)
                    .is_ok_and(|d| (d.get_days() as u64).is_multiple_of(7 * s.turnus))
        }
    }
}

impl<T: Transport> Client<T> {
    /// Rejects limits that cannot be evaluated against all outstanding executions.
    fn standing_mutation_guard(&self, account: &AccountId, job: &'static str) -> Result<(), Error> {
        let row = self.capabilities().account(account)?;
        if row.limit.is_some()
            || row
                .permissions
                .iter()
                .any(|p| p.transaction == job && p.limit.is_some())
        {
            return Err(Error::Unsupported("standing order UPD limit"));
        }
        guard(self, job)
    }
    /// Creates a single standing transfer with a bank-supported recurrence.
    /// Reconcile the inventory before retrying after an uncertain result.
    pub fn create_standing_order(
        &mut self,
        account: &AccountId,
        document: TransferDocument<'_>,
        schedule: &Schedule,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.steps.clone().run(async move {
            let p = self
                .standing_parameters::<hi::Hicdes1>(account, "HKCDE")?
                .parameter_sepadauerauftrag_einrichten;
            self.standing_mutation_guard(account, "HKCDE")?;
            if !self
                .pain_formats()?
                .iter()
                .any(|d| d == document.descriptor())
            {
                return Err(Error::Unsupported("standing transfer format"));
            }
            let first = schedule.first;
            let schedule = schedule.checked(&p, crate::client::banking_now()?.date())?;
            let debtor = self.payment_account(account).await?;
            let terms = super::terms::read(document, &debtor)?;
            if terms.document_date != date(1999, 1, 1) && terms.document_date != first {
                return Err(Error::Protocol(
                    "payment date conflicts with standing order schedule",
                ));
            }
            let lines: usize = terms
                .remittance
                .iter()
                .flat_map(|s| s.lines())
                .map(|s| s.chars().count().div_ceil(27).max(1))
                .sum();
            if terms.structured_remittance
                || lines as u64 > p.maximale_anzahl_verwendungszweckzeilen
            {
                return Err(Error::Unsupported("standing order remittance"));
            }
            let r = self
                .exchange(hk::Hkcde1 {
                    kontoverbindung_international: debtor,
                    sepa_descriptor: document.descriptor().to_owned(),
                    sepa_pain_message: document.bytes().to_owned(),
                    dauerauftragdetails: schedule,
                })
                .await?;
            Ok(Confirmation {
                executed: self.confirm_mutation(accepted(&r, &["3030"]))?,
                order_id: self
                    .confirm_mutation(single_confirmation::<hi::Hicde1>(&r))?
                    .auftragsidentifikation,
                feedback: r.codes,
            })
        })
    }

    /// Changes only the final execution date, preserving the retrieved payment.
    /// Pass `None` to remove the end date. Queued changes require separate
    /// review and prevent submission. Do not retry an uncertain change.
    pub fn amend_standing_order_end(
        &mut self,
        account: &AccountId,
        id: &str,
        end: Option<Date>,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.steps.clone().run(async move {
            let p = self
                .standing_parameters::<hi::Hicdns1>(account, "HKCDN")?
                .parameter_sepadauerauftrag_aendern;
            self.standing_mutation_guard(account, "HKCDN")?;
            if !p.letztes_ausfuehrungsdatum_aenderbar {
                return Err(Error::Unsupported("standing order end date change"));
            }
            let mut order = self.current_standing_order(account, id).await?;
            if order.amendable != Some(true) || order.suspension.is_some() {
                return Err(Error::Unsupported("standing order cannot be amended"));
            }
            let now = crate::client::banking_now()?.date();
            if end.is_some_and(|end| end < now || !execution_date(&order.schedule, end)) {
                return Err(Error::Protocol("end date outside supported recurrence"));
            }
            let revised = end.map(virtual_date).transpose()?;
            if revised.as_ref().map(date_key)
                == order
                    .schedule
                    .letztmals_ausfuehren_am
                    .as_ref()
                    .map(date_key)
            {
                return Err(Error::Protocol("standing order end date unchanged"));
            }
            if p.anzahl_terminierter_aenderungen > 0
                || self.capabilities().parameters("HICDAS").next().is_some()
            {
                let states = self.standing_inventory(account, Some(id), true).await?;
                check_pending(&order, &states)?;
            }
            order.schedule.letztmals_ausfuehren_am = revised;
            let r = self
                .exchange(hk::Hkcdn1 {
                    kontoverbindung_international: order.debtor,
                    sepa_descriptor: order.descriptor,
                    sepa_pain_message: order.payment,
                    ausfuehrungsdatum: None,
                    auftragsidentifikation: order.id,
                    dauerauftragdetails: Some(order.schedule),
                })
                .await?;
            self.confirm_mutation(
                single_confirmation::<hi::Hicdn1>(&r).and_then(|row| changed(&r, row.0, id)),
            )
        })
    }

    /// Skips a fixed number of executions starting with the next one.
    /// Reconcile the order before retrying after an uncertain response.
    pub fn suspend_standing_order(
        &mut self,
        account: &AccountId,
        id: &str,
        count: NonZeroU8,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.steps.clone().run(async move {
            let p = self
                .standing_parameters::<hi::Hicdus1>(account, "HKCDU")?
                .parameter_sepadauerauftrag_aussetzen;
            self.standing_mutation_guard(account, "HKCDU")?;
            if count.get() > 99 || !matches!(p.aussetzungseingabe.as_str(), "2" | "3") {
                return Err(Error::Unsupported("standing order suspension by count"));
            }
            let order = self.current_standing_order(account, id).await?;
            if order.suspendable != Some(true) || order.suspension.is_some() {
                return Err(Error::Unsupported("standing order cannot be suspended"));
            }
            let r = self
                .exchange(hk::Hkcdu1 {
                    kontoverbindung_international: order.debtor,
                    sepa_descriptor: order.descriptor,
                    sepa_pain_message: order.payment,
                    ausfuehrungsdatum: None,
                    auftragsidentifikation: order.id,
                    dauerauftragdetails: order.schedule,
                    aussetzung: AussetzungV3 {
                        aussetzung_jaehrlich_wiederkehrend: false,
                        aussetzen_von: None,
                        aussetzen_bis: None,
                        anzahl_aussetzungen: Some(count.get().into()),
                        abweichender_betrag: None,
                    },
                })
                .await?;
            self.confirm_mutation(
                single_confirmation::<hi::Hicdu1>(&r).and_then(|row| changed(&r, row.0, id)),
            )
        })
    }

    /// Cancels an identified standing order immediately using its current bank data.
    /// Reconcile the inventory before retrying after an uncertain response.
    pub fn cancel_standing_order(
        &mut self,
        account: &AccountId,
        id: &str,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.steps.clone().run(async move {
            let p = self
                .standing_parameters::<hi::Hicdls1>(account, "HKCDL")?
                .0
                .group;
            self.standing_mutation_guard(account, "HKCDL")?;
            let order = self.current_standing_order(account, id).await?;
            let r = self
                .exchange(deletion(order, p.requires_order_data)?)
                .await?;
            Ok(Confirmation {
                executed: self.confirm_mutation(deletion_disposition(&r, &[]))?,
                order_id: Some(id.to_owned()),
                feedback: r.codes,
            })
        })
    }
}
