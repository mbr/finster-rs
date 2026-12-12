//! Funds prepaid mobile numbers and manages bank-held recurring top-ups.

use std::collections::HashSet;

use jiff::civil::Date;

use super::{check_accepted, next_page, optional_record, records};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::{
        Amount,
        schema::{
            VirtualDate,
            codes::ScheduleUnit,
            layouts::{
                DauerauftragdetailsV3, KontoverbindungInternationalV1,
                ParameterDauerauftragPrepaidkarteLadenEinrichtenV1, ProvidermerkmaleV1,
            },
        },
    },
    segments::{
        SegmentPayload,
        hi::{Hippb1, Hippbs1, Hippds1, Hippds2, Hippe1, Hippes1, Hippls1, Hiupd6},
        hk::{Hkppb1, Hkppd1, Hkppd2, Hkppe1, Hkppl1},
    },
    transport::Transport,
};

/// Fetches the negotiated parameter body without accepting an alternate version.
fn parameters<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported(P::TYPE))?
        .decode_as()
        .map_err(Error::Decode)
}

/// An acknowledgement does not necessarily mean that the bank executed the order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TopUpStatus {
    /// Bank queued the instruction for execution.
    Queued,
    /// Bank reported execution.
    Executed,
}

/// Distinguishes the two documented confirmations from an uncertain debit.
fn confirmation(reply: &ResponseSegments) -> Result<TopUpStatus, Error> {
    check_accepted(reply)?;
    let has = |code| reply.codes.iter().any(|entry| entry.message.code() == code);
    match (has("0010"), has("0020")) {
        (true, false) => Ok(TopUpStatus::Queued),
        (false, true) => Ok(TopUpStatus::Executed),
        _ => Err(Error::Protocol(
            "unconfirmed prepaid order; verify before retrying",
        )),
    }
}

/// Checks the known UPD ceiling. Remaining periodic credit is decided online.
fn within_limit(account: &Hiupd6, job: &str, amount: Amount) -> bool {
    account
        .limit
        .iter()
        .chain(
            account
                .permissions
                .iter()
                .filter(|p| p.transaction == job)
                .filter_map(|p| p.limit.as_ref()),
        )
        .all(|limit| {
            limit.amount.is_some_and(|max| {
                max.currency == amount.currency
                    && amount.value.scale() == 0
                    && amount.value.coefficient()
                        <= max.value.coefficient() / 10u64.pow(max.value.scale().into())
            })
        })
}

/// Returns a fresh wire account for each page.
fn address(a: &KontoverbindungInternationalV1) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: a.iban.clone(),
        bic: a.bic.clone(),
        konto_depotnummer: a.konto_depotnummer.clone(),
        unterkontomerkmal: a.unterkontomerkmal.clone(),
        kreditinstitutskennung: a.kreditinstitutskennung.clone(),
    }
}

/// Checks that the returned order belongs to the account specified in the request.
fn same_account(a: &KontoverbindungInternationalV1, b: &KontoverbindungInternationalV1) -> bool {
    if a.iban.is_some() && (a.iban != b.iban || a.bic != b.bic) {
        return false;
    }
    if a.konto_depotnummer.is_some()
        && (a.konto_depotnummer != b.konto_depotnummer
            || a.kreditinstitutskennung != b.kreditinstitutskennung
            || a.unterkontomerkmal != b.unterkontomerkmal)
    {
        return false;
    }
    a.iban.is_some() || a.konto_depotnummer.is_some()
}

impl<T: Transport> Client<T> {
    /// Funds a mobile number once. Verify an uncertain result before submitting again.
    pub fn top_up(
        &mut self,
        account: &AccountId,
        top_up: PrepaidTopUp,
    ) -> Operation<impl Future<Output = Result<TopUpStatus, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let versions: &[u16] = if caps.account(account)?.account.is_some() {
                &[1, 2]
            } else {
                &[2]
            };
            let version = caps.negotiate(account, "HKPPD", "HIPPDS", versions)?;
            let policy = match version {
                1 => parameters::<Hippds1>(caps)?.parameter_prepaidkarte_laden,
                2 => parameters::<Hippds2>(caps)?.parameter_prepaidkarte_laden,
                _ => return Err(Error::Unsupported("HKPPD version")),
            };
            if !offered(&top_up, &policy.providermerkmale)
                || !within_limit(caps.account(account)?, "HKPPD", top_up.amount)
            {
                return Err(Error::Unsupported("invalid or unadvertised top-up"));
            }
            let reply = if version == 1 {
                let national = caps
                    .account(account)?
                    .account
                    .clone()
                    .ok_or(Error::Unsupported("missing national debit account"))?;
                self.exchange(Hkppd1 {
                    kontoverbindung_auftraggeber: national,
                    mobilfunkprovider: top_up.provider,
                    mobilfunknummer: top_up.number,
                    ladebetrag_prepaid: top_up.amount,
                })
                .await?
            } else {
                let kti = self.account_identifiers(account).await?;
                self.exchange(Hkppd2 {
                    kontoverbindung_international: kti,
                    mobilfunkprovider: top_up.provider,
                    mobilfunknummer: top_up.number,
                    ladebetrag_prepaid: top_up.amount,
                })
                .await?
            };
            confirmation(&reply)
        })
    }

    /// Creates a bank-managed recurring top-up, retaining the bank's optional ID.
    pub fn schedule_top_up(
        &mut self,
        account: &AccountId,
        top_up: PrepaidTopUp,
        schedule: DauerauftragdetailsV3,
    ) -> Operation<impl Future<Output = Result<(TopUpStatus, Option<String>), Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(account, "HKPPE", "HIPPES", &[1])?;
            let policy =
                parameters::<Hippes1>(caps)?.parameter_dauerauftrag_prepaidkarte_laden_einrichten;
            if !offered(&top_up, &policy.providermerkmale)
                || !within_limit(caps.account(account)?, "HKPPE", top_up.amount)
                || !schedule_allowed(&schedule, &policy, crate::client::banking_now()?.date())
            {
                return Err(Error::Unsupported(
                    "invalid or unadvertised recurring top-up",
                ));
            }
            let kti = self.account_identifiers(account).await?;
            let reply = self
                .exchange(Hkppe1 {
                    kontoverbindung_international: kti,
                    mobilfunkprovider: top_up.provider,
                    mobilfunknummer: top_up.number,
                    ladebetrag_prepaid: top_up.amount,
                    dauerauftragdetails: schedule,
                })
                .await?;
            Ok((
                confirmation(&reply)?,
                optional_record::<Hippe1>(&reply)?.and_then(|r| r.0.order_id),
            ))
        })
    }

    /// Retrieves every page of recurring top-ups, optionally selecting a bank order ID.
    pub fn scheduled_top_ups(
        &mut self,
        account: &AccountId,
        order_id: Option<&str>,
    ) -> Operation<impl Future<Output = Result<Vec<Hippb1>, Error>>> {
        self.steps
            .clone()
            .run(async move { Ok(self.prepaid_inventory(account, order_id).await?.1) })
    }

    /// Preserves the verified debit account alongside the refreshed inventory.
    async fn prepaid_inventory(
        &mut self,
        account: &AccountId,
        order_id: Option<&str>,
    ) -> Result<(KontoverbindungInternationalV1, Vec<Hippb1>), Error> {
        let caps = self.capabilities();
        caps.negotiate(account, "HKPPB", "HIPPBS", &[1])?;
        parameters::<Hippbs1>(caps)?;
        if order_id.is_some_and(str::is_empty) {
            return Err(Error::Protocol("empty prepaid order selector"));
        }
        let kti = self.account_identifiers(account).await?;
        let mut seen = HashSet::new();
        let mut ids = HashSet::new();
        let mut cursor = None;
        let mut orders = Vec::new();
        loop {
            let reply = self
                .exchange(Hkppb1 {
                    kontoverbindung_international: address(&kti),
                    auftragsidentifikation: order_id.map(str::to_owned),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: cursor,
                })
                .await?;
            if reply.codes.iter().any(|entry| {
                entry.is_error()
                    || (entry.message.code().starts_with('3')
                        && !matches!(entry.message.code(), "3040" | "3010"))
            }) {
                return Err(Error::Protocol("prepaid inventory not confirmed"));
            }
            let page = records::<Hippb1>(&reply)?;
            cursor = next_page(&reply, &mut seen)?;
            if cursor.as_ref().is_some_and(|s| s.chars().count() > 35) {
                return Err(Error::Protocol("overlong prepaid inventory cursor"));
            }
            let empty = reply.codes.iter().any(|code| code.message.code() == "3010");
            if page.is_empty() != empty || empty && (cursor.is_some() || !orders.is_empty()) {
                return Err(Error::Protocol(
                    "missing or contradictory prepaid inventory",
                ));
            }
            for row in page {
                if !same_account(&kti, &row.kontoverbindung_international)
                    || order_id.is_some_and(|id| id != row.auftragsidentifikation)
                    || !ids.insert(row.auftragsidentifikation.clone())
                {
                    return Err(Error::Protocol("unexpected or duplicate prepaid order"));
                }
                orders.push(row);
            }
            if cursor.is_none() {
                return Ok((kti, orders));
            }
        }
    }

    /// Refreshes the selected order, then cancels it immediately or on a due date.
    pub fn cancel_scheduled_top_up(
        &mut self,
        account: &AccountId,
        order_id: &str,
        execution: Option<Date>,
    ) -> Operation<impl Future<Output = Result<TopUpStatus, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(account, "HKPPL", "HIPPLS", &[1])?;
            let policy = parameters::<Hippls1>(caps)?.0.group;
            if let Some(date) = execution
                && (!policy.permits_scheduled_deletion
                    || !timely(
                        crate::client::banking_now()?.date(),
                        date,
                        policy.lead_time.minimum_days.into(),
                        policy.lead_time.maximum_days.into(),
                    ))
            {
                return Err(Error::Unsupported("scheduled prepaid cancellation date"));
            }
            let (kti, mut matches) = self.prepaid_inventory(account, Some(order_id)).await?;
            let order = matches
                .pop()
                .ok_or(Error::Unsupported("prepaid order not found"))?;
            if order.auftrag_loeschbar == Some(false)
                || execution.is_some_and(|date| !occurrence(&order.dauerauftragdetails, date))
            {
                return Err(Error::Unsupported(
                    "prepaid order is not cancellable as requested",
                ));
            }
            let reply = self
                .exchange(Hkppl1 {
                    kontoverbindung_international: kti,
                    ausfuehrungsdatum: execution,
                    auftragsidentifikation: Some(order.auftragsidentifikation),
                })
                .await?;
            confirmation(&reply)
        })
    }
}

/// Identifies the provider, national mobile number and amount to fund.
pub struct PrepaidTopUp {
    /// Bank-advertised mobile provider code.
    pub provider: u64,
    /// National digits including the leading zero.
    pub number: String,
    /// Positive, whole euro amount.
    pub amount: Amount,
}

/// Checks the number and the provider-specific amount policy in the selected BPD.
fn offered(top_up: &PrepaidTopUp, providers: &[ProvidermerkmaleV1]) -> bool {
    let euros = top_up.amount.value.coefficient();
    if !(1..=35).contains(&top_up.number.len())
        || !top_up.number.bytes().all(|b| b.is_ascii_digit())
        || !top_up.number.starts_with('0')
        || top_up.number.starts_with("00")
        || euros == 0
        || top_up.amount.value.scale() != 0
        || top_up.amount.currency.as_str() != "EUR"
    {
        return false;
    }
    providers.iter().any(|p| {
        if p.mobilfunkprovider != top_up.provider {
            return false;
        }
        if p.freie_betragswahl_erlaubt {
            p.minimaler_ladebetrag_prepaid
                .zip(p.maximaler_ladebetrag_prepaid)
                .is_some_and(|(lo, hi)| (lo..=hi).contains(&euros))
        } else {
            p.moegliche_ladebetraege
                .as_deref()
                .is_some_and(|s| s.split(';').any(|entry| entry.parse::<u64>() == Ok(euros)))
        }
    })
}

/// Tests a dictionary list of fixed-width numbers or its all-zero wildcard.
fn listed(list: &str, width: usize, n: u64) -> bool {
    if !list.len().is_multiple_of(width) {
        return false;
    }
    let target = format!("{n:0width$}");
    list.as_bytes()
        .chunks_exact(width)
        .any(|s| s == target.as_bytes())
        || (list.len() == width && list.bytes().all(|b| b == b'0'))
}

/// Resolves a virtual date to its calendar month, clamping nonexistent days.
fn calendar(v: &VirtualDate) -> Option<Date> {
    let first = Date::new(v.year.try_into().ok()?, v.month.try_into().ok()?, 1).ok()?;
    if !(1..=31).contains(&v.day) {
        return None;
    }
    Date::new(
        first.year(),
        first.month(),
        (v.day as i8).min(first.days_in_month()),
    )
    .ok()
}

/// Tests for a scheduled occurrence, including the end-of-month day codes.
fn occurrence(s: &DauerauftragdetailsV3, date: Date) -> bool {
    let Some(start) = calendar(&s.erstmals_ausfuehren_am) else {
        return false;
    };
    if s.turnus == 0
        || date < start
        || s.letztmals_ausfuehren_am
            .as_ref()
            .is_some_and(|v| calendar(v).is_none_or(|end| date > end))
    {
        return false;
    }
    match s.zeiteinheit {
        ScheduleUnit::Week => {
            date.weekday().to_monday_one_offset() as u64 == s.ausfuehrungstag
                && (start.duration_until(date).as_secs() as u64 / 604800).is_multiple_of(s.turnus)
        }
        ScheduleUnit::Month => {
            let day = match s.ausfuehrungstag {
                1..=30 => s.ausfuehrungstag.min(date.days_in_month() as u64),
                97..=99 => date.days_in_month() as u64 - (99 - s.ausfuehrungstag),
                _ => return false,
            };
            let months = (i32::from(date.year()) - i32::from(start.year())) * 12
                + i32::from(date.month())
                - i32::from(start.month());
            date.day() as u64 == day && (months as u64).is_multiple_of(s.turnus)
        }
    }
}

/// Checks the bank's lead time in calendar days.
fn timely(today: Date, execution: Date, min: u64, max: u64) -> bool {
    u64::try_from(today.duration_until(execution).as_secs() / 86400)
        .is_ok_and(|days| (min..=max).contains(&days))
}

/// Checks advertised cycles, dates, and lead times before creating an order.
fn schedule_allowed(
    s: &DauerauftragdetailsV3,
    bpd: &ParameterDauerauftragPrepaidkarteLadenEinrichtenV1,
    today: Date,
) -> bool {
    let Some(first) = calendar(&s.erstmals_ausfuehren_am) else {
        return false;
    };
    if !occurrence(s, first)
        || !timely(
            today,
            first,
            bpd.minimale_vorlaufzeit,
            bpd.maximale_vorlaufzeit,
        )
        || s.letztmals_ausfuehren_am
            .as_ref()
            .is_some_and(|v| calendar(v).is_none_or(|end| !occurrence(s, end)))
    {
        return false;
    }
    match s.zeiteinheit {
        ScheduleUnit::Month => {
            (1..=12).contains(&s.turnus)
                && listed(&bpd.turnus_in_monaten, 2, s.turnus)
                && listed(&bpd.ausfuehrungstage_pro_monat, 2, s.ausfuehrungstag)
        }
        ScheduleUnit::Week => {
            (1..=52).contains(&s.turnus)
                && bpd
                    .turnus_in_wochen
                    .as_ref()
                    .is_some_and(|v| listed(v, 2, s.turnus))
                && bpd
                    .ausfuehrungstage_pro_woche
                    .as_ref()
                    .is_some_and(|v| listed(v, 1, s.ausfuehrungstag))
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::{
        PrepaidTopUp, TopUpStatus, confirmation, occurrence, offered, schedule_allowed,
        within_limit,
    };
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        parse_message,
        segments::hi::{Hippb1, Hippds2, Hippes1, Hiupd6},
    };

    /// Checks both amount policies against actual bank parameter bodies.
    #[test]
    fn provider_and_schedule_must_match_the_selected_parameters() {
        let fixture = parse_message(
            b"HIPPDS:4:2:3+1+1+1+3:Mobile:Card:N:::10;20'\
            HIPPES:5:1:3+1+1+1+2:90:0103:0199:::3:Mobile:Card:J:5:50::4:Other:Card:N:::10;20'\
            HIPPB:6:1:3+DE123:BIC+01701234567+10,:EUR+id+20260430:M:1:99+J+3:Mobile:Card:N:::10;20'\
            HIUPD:7:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKPPD:1:E:12,5:EUR'",
        )
        .expect("bank fixture");
        let fixed = fixture[0]
            .decode_as::<Hippds2>()
            .expect("fixed amounts")
            .parameter_prepaidkarte_laden;
        let scheduled = fixture[1]
            .decode_as::<Hippes1>()
            .expect("schedule policy")
            .parameter_dauerauftrag_prepaidkarte_laden_einrichten;
        let order = fixture[2].decode_as::<Hippb1>().expect("inventory");
        let mut top_up = PrepaidTopUp {
            provider: 3,
            number: order.mobilfunknummer,
            amount: order.ladebetrag_prepaid,
        };
        let account = fixture[3].decode_as::<Hiupd6>().expect("user limit");
        assert!(offered(&top_up, &fixed.providermerkmale));
        assert!(within_limit(&account, "HKPPD", top_up.amount));
        top_up.amount.value = "15,".parse().expect("whole euros");
        assert!(!within_limit(&account, "HKPPD", top_up.amount));
        assert!(within_limit(&account, "HKPPE", top_up.amount));
        assert!(!offered(&top_up, &fixed.providermerkmale));
        assert!(offered(&top_up, &scheduled.providermerkmale));
        top_up.amount.value = "10,5".parse().expect("fraction");
        assert!(!offered(&top_up, &scheduled.providermerkmale));
        assert!(schedule_allowed(
            &order.dauerauftragdetails,
            &scheduled,
            date(2026, 4, 1)
        ));
        assert!(!schedule_allowed(
            &order.dauerauftragdetails,
            &scheduled,
            date(2026, 4, 29)
        ));
        assert!(occurrence(&order.dauerauftragdetails, date(2026, 5, 31)));
        assert!(!occurrence(&order.dauerauftragdetails, date(2026, 5, 30)));
    }

    /// Distinguishes affirmative queued/executed feedback from ambiguous delivery.
    #[test]
    fn uncertain_execution_is_not_a_success() {
        let mut reply = ResponseSegments {
            data: vec![],
            codes: vec![ResponseCode::new("0010".into(), "queued".into())],
        };
        assert_eq!(
            confirmation(&reply).expect("queue confirmation"),
            TopUpStatus::Queued
        );
        reply
            .codes
            .push(ResponseCode::new("3010".into(), "uncertain".into()));
        assert!(confirmation(&reply).is_err());
        reply.codes.clear();
        assert!(confirmation(&reply).is_err());
    }
}
