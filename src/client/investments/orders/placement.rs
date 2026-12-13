//! Single-submit securities and investment fund instructions.
//!
//! An indeterminate exchange must be reconciled via order status, never retried.

use super::{
    Notice, NoticeVersion, check_revisions,
    mt502::{self, Limit, Order, Price, Profile, Quantity, Side, TradingSession, Validity, Venue},
    order_context, params,
};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        investments::{order_reads::OrderState, records},
        operation::{Guard, Operation},
    },
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        Amount, NationalAccount,
        administration::parameters::LimitKind,
        schema::layouts::{
            KontoverbindungInternationalV1, ReferenzAufWichtigeInformationenV2, ZielmarktdatenV1,
        },
    },
    segments::{hi, hk},
    transport::Transport,
};

/// Master-data links and the corresponding version, offered before approval.
#[derive(Clone, Debug)]
pub struct Documents {
    /// Bank-supplied link field, including document type tags.
    pub links: String,
    /// Bank-supplied version of the link field.
    pub version: String,
}

/// Settlement instructions with national identifiers for the MT 502 CASH field.
#[derive(Clone, Debug)]
pub struct Settlement {
    /// Account shared between the outer segment and MT 502.
    pub account: NationalAccount,
    /// Whether this is the depot's designated cash account per master data.
    pub is_designated: bool,
}

/// Fields obtained from master data or explicitly chosen before submission.
#[derive(Default)]
pub struct Options {
    /// Settlement override or explicitly repeated designated account.
    pub settlement: Option<Settlement>,
    /// Fund reinvestment discount election, required only when offered.
    pub discount: Option<bool>,
    /// PRIIPs identifier returned by master-data lookup.
    pub priips: Option<String>,
    /// Complete link/version pair returned by master-data lookup.
    pub documents: Option<Documents>,
    /// Latest customer-acknowledged revisions for this bank.
    pub revisions: Vec<NoticeVersion>,
    /// Fund issuer code from master data, for issuer-restricted banks.
    pub issuer: Option<String>,
    /// Whether the exchange is domestic under the bank's EWWU region policy.
    pub domestic_exchange: Option<bool>,
    /// Maximum reply entries when the negotiated layout and BPD allow it.
    pub max_entries: Option<u16>,
}

/// Version-specific BPD restrictions for the immutable order.
struct Rules {
    /// Whether known disclosure references must be included.
    references: bool,
    /// Settlement field is mandatory.
    cash_required: bool,
    /// Side-dependent settlement permission code.
    deviation: String,
    /// Callback number is mandatory.
    phone_required: bool,
    /// Discount election is mandatory.
    discount: bool,
    /// Semicolon-delimited fund issuer codes.
    issuers: Option<String>,
    /// Semicolon-delimited permitted limit indicators.
    limits: Option<String>,
    /// Semicolon-delimited permitted order types.
    sessions: Option<String>,
    /// Semicolon-delimited permitted time limits.
    validity: Option<String>,
    /// Semicolon-delimited permitted MICs.
    venues: Option<String>,
    /// Region code for exchange orders.
    region: Option<String>,
    /// Maximum XETRA validity in calendar days.
    xetra_days: Option<u64>,
    /// Floor trading validity period code.
    floor_period: Option<String>,
    /// Maximum permitted order value.
    maximum: Option<Amount>,
    /// Whether this layout permits specifying a maximum reply size.
    entries_allowed: bool,
    /// Ex-ante document uses Base64 encoding.
    base64: bool,
}

impl Rules {
    /// Reads only the parameters of the negotiated profile and version.
    fn load(caps: &Capabilities, fund: bool, version: u16) -> Result<Self, Error> {
        let mut entries_allowed = false;
        macro_rules! securities {
            ($p:expr, $b64:expr) => {{
                let p = $p;
                Self {
                    references: p.wichtige_informationen_verpflichtend,
                    cash_required: p.verrechnungskonto_verpflichtend,
                    deviation: p.abweichendes_verrechnungskonto_erlaubt,
                    phone_required: p.telefonnummer_verpflichtend,
                    discount: false,
                    issuers: None,
                    limits: Some(p.zulaessige_limitarten),
                    sessions: p.zulaessige_orderarten,
                    validity: Some(p.zulaessige_zeitlimits),
                    venues: p.zulaessige_boersenplaetze,
                    region: Some(p.region),
                    entries_allowed,
                    xetra_days: p.gueltigkeitsdauer_xetra,
                    floor_period: p.gueltigkeitsdauer_parkett,
                    maximum: p.maximal_zulaessiger_auftragswert,
                    base64: $b64,
                }
            }};
        }
        macro_rules! funds {
            ($p:expr, $b64:expr) => {{
                let p = $p;
                Self {
                    references: p.wichtige_informationen_verpflichtend,
                    cash_required: p.verrechnungskonto_verpflichtend,
                    deviation: p.abweichendes_verrechnungskonto_erlaubt,
                    phone_required: p.telefonnummer_verpflichtend,
                    discount: p.wiederanlagerabatt_moeglich,
                    issuers: p.zulaessige_emittenten,
                    limits: p.zulaessige_limitarten,
                    sessions: None,
                    validity: None,
                    venues: None,
                    region: None,
                    entries_allowed,
                    xetra_days: None,
                    floor_period: None,
                    maximum: p.maximal_zulaessiger_auftragswert,
                    base64: $b64,
                }
            }};
        }
        Ok(match (fund, version) {
            (true, 2) => funds!(params::<hi::Hiwfos2>(caps)?.parameter_fondsorder, false),
            (true, 3) => {
                let p = params::<hi::Hiwfos3>(caps)?.parameter_fondsorder;
                let b64 = p.base64_kodiert;
                entries_allowed = p.eingabe_anzahl_eintraege_erlaubt;
                funds!(p, b64)
            }
            (false, 3) => securities!(
                params::<hi::Hiwpos3>(caps)?.parameter_wertpapierorder,
                false
            ),
            (false, 4) => securities!(
                params::<hi::Hiwpos4>(caps)?.parameter_wertpapierorder,
                false
            ),
            (false, 5) => {
                let p = params::<hi::Hiwpos5>(caps)?.parameter_wertpapierorder;
                let b64 = p.base64_kodiert;
                entries_allowed = p.eingabe_anzahl_eintraege_erlaubt;
                securities!(p, b64)
            }
            _ => return Err(Error::Unsupported("unknown order placement version")),
        })
    }

    /// Checks the chosen fields against this version's bank parameters.
    fn validate(
        &self,
        order: &Order,
        profile: &Profile,
        depot: &NationalAccount,
        options: &Options,
        user_caps: &[Amount],
    ) -> Result<(), Error> {
        let has = |list: Option<&str>, code: &str| {
            list.is_some_and(|s| s.split(';').any(|entry| entry == code))
        };
        let (side, bound) = match profile {
            Profile::Fund { side, limit } => {
                let code = if limit.is_some() { "LMTO" } else { "MAKT" };
                if !(has(self.limits.as_deref(), code)
                    || (self.limits.is_none() && limit.is_none()))
                    || !matches!(order.quantity, Quantity::Units(_))
                    || self
                        .issuers
                        .as_deref()
                        .is_some_and(|s| !options.issuer.as_ref().is_some_and(|i| has(Some(s), i)))
                {
                    return Err(Error::Unsupported(
                        "fund quantity, issuer or limit not permitted",
                    ));
                }
                (side, limit.as_ref())
            }
            Profile::Securities {
                side,
                venue,
                limit,
                validity,
            } => {
                if !has(self.limits.as_deref(), limit.code())
                    || validity
                        .as_ref()
                        .is_some_and(|v| !has(self.validity.as_deref(), v.code()))
                    || (matches!(order.session, TradingSession::Auction)
                        && !has(self.sessions.as_deref(), "NOHE")
                        && !has(self.sessions.as_deref(), "AUCT"))
                {
                    return Err(Error::Unsupported(
                        "order limit, duration or session not permitted",
                    ));
                }
                if let Some(validity) = validity {
                    let today = crate::client::banking_now()?.date();
                    check_horizon(
                        today,
                        *validity,
                        venue,
                        self.xetra_days,
                        self.floor_period.as_deref(),
                    )?;
                }
                if self
                    .venues
                    .as_deref()
                    .is_some_and(|s| !matches!(venue,Venue::Exchange(mic) if has(Some(s),mic)))
                    || (!matches!(venue, Venue::Otc)
                        && !matches!(
                            (self.region.as_deref(), options.domestic_exchange),
                            (Some("0"), _) | (Some("1"), Some(true)) | (Some("2"), Some(false))
                        ))
                {
                    return Err(Error::Unsupported("exchange or region not permitted"));
                }
                (
                    side,
                    match limit {
                        Limit::Limit(p) | Limit::StopLimit { limit: p, .. } => Some(p),
                        _ => None,
                    },
                )
            }
            _ => return Err(Error::Unsupported("not a placement order")),
        };
        if self.cash_required && options.settlement.is_none()
            || self.phone_required && order.phone.as_deref().is_none_or(str::is_empty)
            || self.discount != options.discount.is_some()
        {
            return Err(Error::Unsupported(
                "settlement, phone or discount inconsistent with bank parameters",
            ));
        }
        if let Some(cash) = &options.settlement
            && !cash.is_designated
        {
            let code = self
                .deviation
                .parse::<u8>()
                .ok()
                .filter(|v| *v <= 8)
                .ok_or(Error::Protocol("invalid settlement permission"))?;
            let allowed = if matches!(side, Side::Buy) {
                code / 3
            } else {
                code % 3
            };
            if allowed == 0 || allowed == 1 && cash.account.bank != depot.bank {
                return Err(Error::Unsupported("settlement override not permitted"));
            }
        }
        if options
            .max_entries
            .is_some_and(|n| !self.entries_allowed || !(1..=9999).contains(&n))
        {
            return Err(Error::Unsupported("maximum reply entries not permitted"));
        }
        let purchase_cap = self
            .maximum
            .filter(|cap| matches!(side, Side::Buy) && cap.value.coefficient() != 0);
        for cap in purchase_cap.iter().chain(user_caps) {
            if !matches!((side, &order.quantity, bound), (Side::Buy, Quantity::Units(q), Some(Price::Amount(p))) if within_cap(*q, *p, *cap))
            {
                return Err(Error::Unsupported(
                    "cannot establish order value within bank limit",
                ));
            }
        }
        check_revisions(&options.revisions)
    }
}

/// Checks explicit expiry against the bank's XETRA or floor trading calendar.
fn check_horizon(
    today: jiff::civil::Date,
    validity: Validity,
    venue: &Venue,
    days: Option<u64>,
    floor: Option<&str>,
) -> Result<(), Error> {
    let expiry = match validity {
        Validity::Day => Some(today),
        Validity::Month => Some(today.last_of_month()),
        Validity::Through(date) if date >= today => Some(date),
        Validity::Through(_) => return Err(Error::Protocol("order expiry in the past")),
        Validity::UntilCanceled => None,
    };
    let check = |end| {
        if expiry.is_some_and(|d| d <= end) {
            Ok(())
        } else {
            Err(Error::Unsupported("order expiry exceeds bank horizon"))
        }
    };
    let after = |days: i64| {
        today
            .checked_add(jiff::Span::new().days(days))
            .map_err(|_| Error::Protocol("invalid bank trading horizon"))
    };
    let xetra = matches!(venue, Venue::Exchange(mic) if mic=="XETR");
    if (xetra || matches!(venue, Venue::Free))
        && let Some(n) = days
    {
        check(after(
            i64::try_from(n).map_err(|_| Error::Protocol("invalid XETRA duration"))?,
        )?)?;
    }
    if !xetra
        && !matches!(venue, Venue::Otc)
        && let Some(period) = floor
    {
        let month = today.month();
        let end = match period {
            "1" => today.last_of_month(),
            "2" | "3" | "4" => {
                let size = match period {
                    "2" => 3,
                    "3" => 6,
                    _ => 12,
                };
                jiff::civil::Date::new(today.year(), ((month - 1) / size + 1) * size, 1)
                    .map_err(|_| Error::Protocol("invalid floor trading horizon"))?
                    .last_of_month()
            }
            "5" => after(365)?,
            _ => return Err(Error::Protocol("unknown floor trading horizon")),
        };
        check(end)?;
    }
    Ok(())
}

/// Compares an exact quantity times a price to a same-currency cap.
fn within_cap(q: crate::field::Decimal, price: Amount, cap: Amount) -> bool {
    if price.currency != cap.currency {
        return false;
    }
    let product = u128::from(q.coefficient()) * u128::from(price.value.coefficient());
    let scale = q.scale() + price.value.scale();
    let limit = u128::from(cap.value.coefficient());
    if scale >= cap.value.scale() {
        product.div_ceil(10_u128.pow(u32::from(scale - cap.value.scale()))) <= limit
    } else {
        product <= limit / 10_u128.pow(u32::from(cap.value.scale() - scale))
    }
}

/// Encodes the national component of a KTI from the same CASH account.
fn international(account: NationalAccount) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: None,
        bic: None,
        konto_depotnummer: Some(account.number),
        unterkontomerkmal: account.subaccount,
        kreditinstitutskennung: Some(account.bank),
    }
}

/// A correlated bank reply; acceptance does not mean execution.
#[derive(Default)]
pub struct Reply {
    /// Bank requests a new submission after customer review.
    pub resend: bool,
    /// Identifier of this instruction at the bank.
    pub instruction: Option<String>,
    /// Bank order number.
    pub number: Option<String>,
    /// Number of a split order.
    pub split_number: Option<String>,
    /// Order processing status.
    pub status: Option<OrderState>,
    /// Human-readable information for this instruction.
    pub information: Option<String>,
    /// Updated customer notices.
    pub notices: Vec<Notice>,
    /// Opaque MT 513 execution notice.
    pub execution: Option<Vec<u8>>,
    /// Opaque MT 515 settlement statement.
    pub settlement: Option<Vec<u8>>,
    /// Ex-ante disclosure in the encoding declared by BPD.
    pub disclosure: Option<Vec<u8>>,
    /// Target market assessment.
    pub target_market: Option<ZielmarktdatenV1>,
}

/// Bank feedback for one submission, including split orders.
pub struct Receipt {
    /// A continuation was reported. Reconcile status; do not replay this order.
    pub incomplete: bool,
    /// All correlated order replies.
    pub replies: Vec<Reply>,
    /// All correlated feedback codes, including status-check instructions.
    pub codes: Vec<ResponseCode>,
    /// Whether ex-ante documents are Base64-encoded.
    pub base64: bool,
}

/// Prepared fields preserved across a customer-approved confirmation.
struct Submission {
    /// Negotiated segment version.
    version: u16,
    /// Whether this is a dedicated fund order.
    fund: bool,
    /// Exact depot encoded in MT 502.
    depot: NationalAccount,
    /// Exact original binary instruction.
    mt: Vec<u8>,
    /// Original reviewed field values.
    options: Options,
    /// Include current notice references.
    references: bool,
    /// Ex-ante document encoding.
    base64: bool,
}

/// Result of an order submission. No branch resends automatically.
#[must_use = "inspect the receipt or review the order"]
pub enum Outcome<'a, T: Transport> {
    /// Bank response with no unambiguous actionable confirmation.
    Received(Receipt),
    /// Bank explicitly requested resubmission of this same order.
    Review(Box<Pending<'a, T>>),
}

/// Single-use confirmation bound to its original client, order and response.
#[must_use = "dropping a pending review poisons the client"]
pub struct Pending<'a, T: Transport> {
    /// Reserves the original dialog until the review finishes.
    guard: Guard,
    /// Dialog used for this order.
    client: &'a mut Client<T>,
    /// Immutable original order.
    submission: Submission,
    /// Bank response containing the information to display.
    receipt: Receipt,
}

impl<'a, T: Transport> Pending<'a, T> {
    /// Returns the original disclosures and references without allowing edits.
    pub fn receipt(&self) -> &Receipt {
        &self.receipt
    }

    /// Submits once after explicit customer review of all returned disclosures.
    pub fn confirm_after_review(
        mut self,
    ) -> Operation<impl Future<Output = Result<Outcome<'a, T>, Error>>> {
        self.guard.resume(async move {
            let reply = &self.receipt.replies[0];
            let updated: Vec<_> = reply.notices.iter().map(|n| n.revision.clone()).collect();
            check_revisions(&updated)?;
            let revisions = &mut self.submission.options.revisions;
            revisions.retain(|old| !updated.iter().any(|new| new.category == old.category));
            revisions.extend(updated);
            check_revisions(revisions)?;
            self.submission
                .send(self.client, reply.instruction.clone(), reply.number.clone())
                .await
        })
    }
}

impl<T: Transport> Client<T> {
    /// Places a securities or fund order after explicit customer approval.
    ///
    /// Offer all master-data documents before approval (and before any TAN).
    /// Supply the bank's PRIIPs ID and complete link/version pair when returned.
    /// Never repeat this call to resolve an ambiguous submission.
    pub fn place_order_after_review(
        &mut self,
        depot: &AccountId,
        order: &Order,
        profile: &Profile,
        options: Options,
    ) -> Operation<impl Future<Output = Result<Outcome<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            let (fund, job, bpd, versions) = match profile {
                Profile::Fund { .. } => (true, "HKWFO", "HIWFOS", &[2, 3][..]),
                Profile::Securities { .. } => (false, "HKWPO", "HIWPOS", &[3, 4, 5][..]),
                _ => return Err(Error::Unsupported("not a placement profile")),
            };
            let (national, version) = order_context(self, depot, job, bpd, versions)?;
            let account = self.capabilities().account(depot)?;
            let mut user_caps = Vec::new();
            for limit in account.limit.iter().chain(
                account
                    .permissions
                    .iter()
                    .filter(|p| p.transaction == job)
                    .filter_map(|p| p.limit.as_ref()),
            ) {
                if limit.kind != LimitKind::SingleOrder {
                    return Err(Error::Unsupported(
                        "remaining periodic order allowance unknown",
                    ));
                }
                user_caps.push(
                    limit
                        .amount
                        .ok_or(Error::Unsupported("order allowance unknown"))?,
                );
            }
            let depot = national;
            if (options.priips.is_some() || options.documents.is_some())
                && version < if fund { 3 } else { 5 }
            {
                return Err(Error::Unsupported(
                    "negotiated order version cannot carry master-data disclosures",
                ));
            }
            let rules = Rules::load(self.capabilities(), fund, version)?;
            rules.validate(order, profile, &depot, &options, &user_caps)?;
            let mt = mt502::encode(
                order,
                profile,
                &depot,
                options.settlement.as_ref().map(|s| &s.account),
            )
            .map_err(|_| Error::Protocol("invalid MT 502 order fields"))?;
            Submission {
                fund,
                version,
                depot,
                options,
                mt,
                references: rules.references,
                base64: rules.base64,
            }
            .send(self, None, None)
            .await
        })
    }
}

impl Submission {
    /// Sends exactly one request and keeps the original only for a safe review.
    async fn send<T: Transport>(
        self,
        client: &mut Client<T>,
        id: Option<String>,
        number: Option<String>,
    ) -> Result<Outcome<'_, T>, Error> {
        let cash = self.options.settlement.as_ref().map(|s| s.account.clone());
        let refs: Vec<ReferenzAufWichtigeInformationenV2> = if self.references {
            self.options
                .revisions
                .iter()
                .map(NoticeVersion::wire)
                .collect()
        } else {
            Vec::new()
        };
        macro_rules! request {
            ($ty:ident, $cash:expr $(, $field:ident: $value:expr)*) => {
                client.exchange(hk::$ty {
                    depot: self.depot.clone(),
                    auftragsidentifikation: id,
                    ordernummer: number,
                    wertpapierorder: Some(self.mt.clone()),
                    verrechnungskonto: $cash,
                    referenz_auf_wichtige_informationen: refs,
                    $($field: $value,)*
                }).await?
            };
        }
        macro_rules! modern {
            ($ty:ident $(, $field:ident: $value:expr)*) => {
                request!($ty, cash.map(international),
                    priipsidentifikation: self.options.priips.clone(),
                    link_kid_wai: self.options.documents.as_ref().map(|d| d.links.clone()),
                    versionsnummer_link_kid_wai: self.options.documents.as_ref().map(|d| d.version.clone()),
                    maximale_anzahl_eintraege: self.options.max_entries.map(u64::from), aufsetzpunkt: None $(, $field: $value)*
                )
            };
        }
        let result = match (self.fund, self.version) {
            (false, 3) => request!(Hkwpo3, cash),
            (false, 4) => request!(Hkwpo4, cash.map(international)),
            (false, 5) => modern!(Hkwpo5),
            (true, 2) => request!(Hkwfo2,cash,wiederanlagerabatt:self.options.discount),
            (true, 3) => modern!(Hkwfo3,wiederanlagerabatt:self.options.discount),
            _ => return Err(Error::Unsupported("unknown order placement version")),
        };
        let receipt = self.decode(result)?;
        if can_confirm(&receipt) {
            Ok(Outcome::Review(Box::new(Pending {
                guard: client.steps.suspend(),
                client,
                submission: self,
                receipt,
            })))
        } else {
            Ok(Outcome::Received(receipt))
        }
    }

    /// Decodes all correlated records with the negotiated layout.
    fn decode(&self, result: ResponseSegments) -> Result<Receipt, Error> {
        macro_rules! rows {
            ($ty:ident $(, $field:ident: $wire:ident)*) => {{
                let mut rows = Vec::new();
                for row in records::<hi::$ty>(&result)? {
                    let reply = Reply {
                        resend: row.erneutes_senden_erforderlich,
                        instruction: row.auftragsidentifikation,
                        number: row.ordernummer,
                        split_number: row.ordernummer_splitting,
                        status: row.wertpapierorderstatus.as_deref().map(OrderState::try_from).transpose()?,
                        information: row.auftragsbezogene_informationen,
                        notices: row.wichtige_informationen.into_iter().map(Notice::try_from).collect::<Result<_,_>>()?,
                        ..Reply::default()
                    };
                    rows.push(Reply { $($field: row.$wire,)* ..reply });
                }
                rows
            }};
        }
        let replies = match (self.fund, self.version) {
            (false, 3) => {
                rows!(Hiwpo3,execution:ausfuehrungsanzeige,settlement:wertpapierabrechnung)
            }
            (false, 4) => {
                rows!(Hiwpo4,execution:ausfuehrungsanzeige,settlement:wertpapierabrechnung)
            }
            (false, 5) => {
                rows!(Hiwpo5,execution:ausfuehrungsanzeige,settlement:wertpapierabrechnung,disclosure:exante_offenlegung_pdf,target_market:zielmarktdaten)
            }
            (true, 2) => rows!(Hiwfo2),
            (true, 3) => {
                rows!(Hiwfo3,disclosure:exante_offenlegung_pdf,target_market:zielmarktdaten)
            }
            _ => return Err(Error::Unsupported("unknown placement response version")),
        };
        if replies.is_empty() {
            return Err(Error::Protocol(
                "missing placement response; reconcile order status",
            ));
        }
        Ok(Receipt {
            incomplete: result.codes.iter().any(|c| c.message.code() == "3040"),
            replies,
            codes: result.codes,
            base64: self.base64,
        })
    }
}

/// Rejects ambiguous, partial, already executing or unreferenced resubmissions.
fn can_confirm(receipt: &Receipt) -> bool {
    let [reply] = receipt.replies.as_slice() else {
        return false;
    };
    reply.resend
        && matches!(
            reply.status,
            None | Some(OrderState::Unknown | OrderState::Rejected)
        )
        && (reply.instruction.is_some() || reply.number.is_some())
        && !receipt.incomplete
        && reply.split_number.is_none()
        && reply.execution.is_none()
        && reply.settlement.is_none()
        && super::review_feedback(&receipt.codes)
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::{
            Arc, Mutex,
            atomic::{AtomicU16, Ordering},
        },
    };

    use sec::Secret;

    use super::{
        Documents, Options, Outcome, Receipt, Reply, Settlement, can_confirm,
        mt502::{Instrument, Limit, Order, Profile, Quantity, Side, TradingSession, Venue},
        within_cap,
    };
    use crate::{
        client::{Client, investments::order_reads::OrderState},
        dialog::{DialogConfig, request::ResponseCode},
        field::Amount,
        parse_message,
        transport::Transport,
    };

    /// In-memory bank which requires one explicit disclosure confirmation.
    struct Peer {
        /// Version of the only advertised job.
        version: u16,
        /// Select the dedicated fund profile.
        fund: bool,
        /// Number of exchanges (login included).
        count: Arc<AtomicU16>,
        /// Original MT 502, for checking byte-identical resubmission.
        original: Mutex<Vec<u8>>,
    }

    impl Transport for Peer {
        type Error = Infallible;
        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.count.fetch_add(1, Ordering::SeqCst) + 1;
            let v = self.version;
            let job = if self.fund { "HKWFO" } else { "HKWPO" };
            let response = if self.fund { "HIWFO" } else { "HIWPO" };
            let modern = if self.fund { v == 3 } else { v == 5 };
            let body = if n == 1 {
                let mut p = if self.fund {
                    vec!["J", "0", "N", "N", "J", "", "", "", "MAKT"]
                } else {
                    vec![
                        "0", "J", "0", "N", "N", "XETR", "", "", "", "", "MAKT", "", "GDAY",
                    ]
                };
                if modern {
                    p.extend(["J", "N"]);
                }
                format!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'{response}S:4:{v}:4+1+1+1+{}'HIPINS:5:1:4+1+1+0+:::::{job}:N'HIUPA:6:4:4+12345+4+0'HIUPD:7:6:4+0123::280:10020030++12345+1+EUR+Holder++++{job}:1'",
                    p.join(":")
                )
            } else {
                let outer = parse_message(bytes).expect("signed envelope");
                let inner =
                    parse_message(outer[2].de(0, 0).expect("container")).expect("signed jobs");
                let order = inner
                    .iter()
                    .find(|s| s.seg_type() == job)
                    .expect("expected order job");
                assert_eq!(order.version(), v);
                assert_eq!(order.de(0, 0), Some(b"0123".as_slice()));
                let kti = if self.fund { v == 3 } else { v >= 4 };
                assert_eq!(
                    order.de(4, if kti { 2 } else { 0 }),
                    Some(b"0899".as_slice())
                );
                if modern {
                    let first = if self.fund { 6 } else { 5 };
                    assert_eq!(order.de(first, 0), Some(b"PRIIP".as_slice()));
                    assert_eq!(order.de(first + 2, 0), Some(b"7".as_slice()));
                    assert_eq!(order.de(first + 3, 0), Some(b"10".as_slice()));
                }
                if self.fund {
                    assert_eq!(order.de(5, 0), Some(b"N".as_slice()));
                }
                assert!(order.is_binary(3, 0));
                let mt = order.de(3, 0).expect("MT 502");
                assert!(
                    std::str::from_utf8(mt)
                        .expect("ASCII instruction")
                        .contains(":97A::CASH//10020030/0899\r\n")
                );
                let mut original = self.original.lock().expect("fixture lock");
                match n {
                    2 => {
                        assert!(order.de(1, 0).is_none_or(<[u8]>::is_empty));
                        original.extend_from_slice(mt);
                        let notice_index = match (self.fund, modern) {
                            (false, false) => 8,
                            (false, true) => 10,
                            (true, false) => 6,
                            (true, true) => 8,
                        };
                        let mut fields = vec![""; notice_index + 1];
                        fields[..6].copy_from_slice(&[
                            "J",
                            "REQ",
                            "ORDER",
                            "",
                            "3",
                            "Review terms",
                        ]);
                        fields[notice_index] = "1::20260201:3:terms";
                        format!(
                            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3060::Confirm'{response}:4:{v}:3+{}'",
                            fields.join("+")
                        )
                    }
                    3 => {
                        assert_eq!(order.de(1, 0), Some(b"REQ".as_slice()));
                        assert_eq!(order.de(2, 0), Some(b"ORDER".as_slice()));
                        assert_eq!(mt, original.as_slice());
                        let refs = match (self.fund, modern) {
                            (false, false) => 5,
                            (false, true) => 10,
                            (true, false) => 6,
                            (true, true) => 11,
                        };
                        assert_eq!(order.de(refs, 3), Some(b"3".as_slice()));
                        format!(
                            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted'{response}:4:{v}:3+N+REQ+ORDER++2'"
                        )
                    }
                    _ => panic!("unexpected replay"),
                }
            };
            let trailer = body.matches('\'').count() + 2;
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
                body.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Exercises every placement layout and the one-shot handoff to the caller.
    #[tokio::test]
    async fn review_precedes_byte_identical_resubmission_in_each_layout() {
        for (fund, version) in [(false, 3), (false, 4), (false, 5), (true, 2), (true, 3)] {
            let count = Arc::new(AtomicU16::new(0));
            let peer = Peer {
                version,
                fund,
                count: Arc::clone(&count),
                original: Mutex::default(),
            };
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
                client.login().await.expect("offline initialization"),
                crate::client::login::LoginStep::Ready(_)
            ));
            let depot = *client.capabilities().accounts().next().expect("depot").0;
            let order = Order {
                instrument: Instrument::Wkn("123ABC".into()),
                quantity: Quantity::Units("1,".parse().expect("quantity")),
                session: TradingSession::Continuous,
                phone: None,
            };
            let profile = if fund {
                Profile::Fund {
                    side: Side::Buy,
                    limit: None,
                }
            } else {
                Profile::Securities {
                    side: Side::Buy,
                    limit: Limit::Market,
                    venue: Venue::Exchange("XETR".into()),
                    validity: None,
                }
            };
            let bad = Options {
                discount: (!fund).then_some(true),
                ..Options::default()
            };
            assert!(
                client
                    .place_order_after_review(&depot, &order, &profile, bad)
                    .await
                    .is_err()
            );
            assert_eq!(count.load(Ordering::SeqCst), 1);
            let mut cash = client
                .capabilities()
                .account(&depot)
                .expect("fixture depot")
                .account
                .clone()
                .expect("national account");
            cash.number = "0899".into();
            let modern = if fund { version == 3 } else { version == 5 };
            let options = Options {
                settlement: Some(Settlement {
                    account: cash,
                    is_designated: true,
                }),
                max_entries: modern.then_some(10),
                priips: modern.then(|| "PRIIP".into()),
                documents: modern.then(|| Documents {
                    links: "<KID-URL>https://bank.invalid/doc</KID-URL>".into(),
                    version: "7".into(),
                }),
                discount: fund.then_some(false),
                ..Options::default()
            };
            let Outcome::Review(review) = client
                .place_order_after_review(&depot, &order, &profile, options)
                .await
                .expect("first submission")
            else {
                panic!("expected review")
            };
            assert_eq!(review.receipt().replies[0].notices[0].text, "terms");
            assert_eq!(count.load(Ordering::SeqCst), 2);
            let Outcome::Received(receipt) = review
                .confirm_after_review()
                .await
                .expect("confirmed submission")
            else {
                panic!("expected final receipt")
            };
            assert_eq!(receipt.replies[0].status, Some(OrderState::Accepted));
            assert_eq!(count.load(Ordering::SeqCst), 3);
        }
    }

    /// A bank must unambiguously identify a non-executed order to resend it.
    #[test]
    fn incomplete_executed_and_unreferenced_orders_cannot_be_confirmed() {
        let mut receipt = Receipt {
            codes: Vec::new(),
            incomplete: false,
            base64: false,
            replies: vec![Reply {
                resend: true,
                ..Reply::default()
            }],
        };
        assert!(!can_confirm(&receipt));
        receipt.replies[0].instruction = Some("ref".into());
        receipt.incomplete = true;
        assert!(!can_confirm(&receipt));
        receipt.incomplete = false;
        assert!(can_confirm(&receipt));
        for code in ["0020", "3000", "3820", "9999"] {
            receipt.codes = vec![ResponseCode::new(
                code.into(),
                "conflicting feedback".into(),
            )];
            assert!(!can_confirm(&receipt));
        }
        receipt.codes.clear();
        receipt.replies[0].status = Some(OrderState::PartiallyExecuted);
        assert!(!can_confirm(&receipt));
        receipt.replies.push(Reply::default());
        assert!(!can_confirm(&receipt));
    }

    /// A floor quarter ends on the calendar boundary, not after ninety days.
    #[test]
    fn expiry_uses_the_selected_venue_calendar() {
        let today = "2028-03-30".parse().expect("date");
        let expiry = super::Validity::Through("2028-04-01".parse().expect("expiry"));
        assert!(
            super::check_horizon(
                today,
                expiry,
                &Venue::Exchange("XFRA".into()),
                Some(2),
                Some("2")
            )
            .is_err()
        );
        assert!(
            super::check_horizon(
                today,
                expiry,
                &Venue::Exchange("XETR".into()),
                Some(2),
                Some("2")
            )
            .is_ok()
        );
    }

    /// Caps compare exact fractional values rather than rounded minor units.
    #[test]
    fn fractional_unit_price_must_not_exceed_cap() {
        let eur = "EUR".parse().expect("currency");
        let p = Amount {
            currency: eur,
            value: "9,99".parse().expect("price"),
        };
        let q = "0,3".parse().expect("quantity");
        for (amount, ok) in [("2,99", false), ("2,997", true), ("3,", true)] {
            assert_eq!(
                within_cap(
                    q,
                    p,
                    Amount {
                        currency: eur,
                        value: amount.parse().expect("cap")
                    }
                ),
                ok
            );
        }
    }
}
