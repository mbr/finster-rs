//! Buy-side new issue subscriptions and fixed-price offers (C.4.5).
//! A bank-requested resubmission is never a transport retry. Review every
//! returned record and disclosure before consuming a confirmation token.

use std::cmp::Ordering;

use base64::{Engine, engine::general_purpose::STANDARD};
use jiff::civil::Date;

use super::{
    Notice, NoticeVersion, check_revisions,
    mt502::{self, Instrument, Order, Price, Profile, Quantity},
    order_context, params,
};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        investments::{
            InstrumentReference,
            market::{
                details::{InstrumentData, Tradability},
                discovery::{FixedPriceOffer, IssueDate, IssueStatus, NewIssue},
                quotes::QuotationUnit,
            },
            order_reads::OrderState,
            records,
        },
        operation::{Guard, Operation},
    },
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        Amount, Bic, Decimal, Iban, NationalAccount,
        administration::parameters::LimitKind,
        business::kif::contact::Address,
        schema::layouts::{AdresseV2, KontoverbindungInternationalV1, ZielmarktdatenV1},
    },
    segments::{
        hi::{Hifpo2, Hifpo3, Hifpos2, Hifpos3, Hinez2, Hinez3, Hinezs2, Hinezs3},
        hk::{Hkfpo2, Hkfpo3, Hknez2, Hknez3},
    },
    transport::Transport,
};

/// Settlement details. Declare whether this is the depot's registered cash
/// account, not merely an account belonging to the same customer.
pub struct Settlement {
    /// Domestic account for the MT 502 CASH field.
    pub national: NationalAccount,
    /// Corresponding IBAN and BIC for a version 3 order.
    pub international: Option<(Iban, Bic)>,
    /// True only for the settlement account registered with this depot.
    pub registered: bool,
}

/// Evidence from the last master-data inquiry. Display the supplied documents
/// to the customer before authorization; do not synthesize document IDs.
#[derive(Default)]
pub struct OrderDetails {
    /// Account to debit, or bank default if omitted.
    pub cash: Option<Settlement>,
    /// PRIIPs ID supplied by the bank.
    pub priips: Option<String>,
    /// KID/sales document link and its version, together.
    pub document: Option<(String, String)>,
    /// Maximum records requested from a version 3 bank.
    pub page_size: Option<u16>,
}

/// Person for whom the new issue is being subscribed.
pub struct Beneficiary {
    /// Postal address and contact information.
    pub address: Address,
    /// Optional birthday of this beneficiary.
    pub birth_date: Option<Date>,
}

impl Beneficiary {
    /// Copies the address into the subscription segment.
    fn wire(&self) -> AdresseV2 {
        let a = &self.address;
        AdresseV2 {
            name_1: a.name1.clone(),
            name_2: a.name2.clone(),
            strasse_postfach: a.street.clone(),
            plz: a.postal_code.clone(),
            ort: a.city.clone(),
            land: a.country,
            telefon: a.phone.clone(),
            telefaxnummer: a.fax.clone(),
            emailadresse: a.email.clone(),
        }
    }
}

/// Describes the requested subscription to an issue from the bank's listing.
pub struct Subscription {
    /// Limit, or market subscription if omitted.
    pub limit: Option<Price>,
    /// Incentive identifier when the issue permits one.
    pub incentive: Option<String>,
    /// Beneficiary other than the depot holder.
    pub beneficiary: Option<Beneficiary>,
}

/// Data for one order or split, including documents and warnings.
pub struct BuyRecord {
    /// The bank requests a separate submission after review.
    pub resend: bool,
    /// Bank instruction identifier.
    pub instruction: Option<String>,
    /// Bank order number.
    pub number: Option<String>,
    /// Bank's split order number.
    pub split: Option<String>,
    /// Securities status code; receipt is not a guarantee of execution.
    pub status: Option<OrderState>,
    /// Bank warning or information text.
    pub information: Option<String>,
    /// Fixed-price execution report, retained in bank format.
    pub execution: Option<Vec<u8>>,
    /// Fixed-price settlement report, retained in bank format.
    pub settlement: Option<Vec<u8>>,
    /// Decoded ex-ante disclosure PDF bytes, if returned.
    pub disclosure: Option<Vec<u8>>,
    /// Structured target market assessment.
    pub target_market: Option<ZielmarktdatenV1>,
    /// Important information for the customer to review.
    pub notices: Vec<Notice>,
}

/// Result of exactly one exchange; inspect feedback for partial replies.
#[must_use = "inspect the purchase status and any request for confirmation"]
pub struct BuyReceipt<'a, T: Transport> {
    /// Every returned record in bank order.
    pub records: Vec<BuyRecord>,
    /// All referenced feedback, including pagination parameters.
    pub feedback: Vec<ResponseCode>,
    /// Available only for an unambiguous bank-requested resubmission.
    pub confirmation: Option<BuyConfirmation<'a, T>>,
}

/// Single-use confirmation bound to the original order and account snapshot.
#[must_use = "dropping a pending review poisons the client"]
pub struct BuyConfirmation<'a, T: Transport> {
    /// Reserves the original dialog until the review finishes.
    guard: Guard,
    /// Original dialog awaiting the customer's review.
    client: &'a mut Client<T>,
    /// Frozen original order with the unmodified MT payload.
    order: Prepared,
    /// Identifiers supplied by the bank, not by the caller.
    references: (Option<String>, Option<String>),
    /// Bank-supplied notice revisions required on confirmation.
    required: Vec<NoticeVersion>,
}

/// Order-specific segment fields not present in the MT.
enum Kind {
    /// Optional new issue beneficiary.
    Issue(Option<Box<Beneficiary>>, Option<IssueDate>),
    /// Bank's fixed-price offer number.
    Offer(String),
}

impl Kind {
    /// Identifies the job and its BPD family.
    fn codes(&self) -> (&'static str, &'static str) {
        match self {
            Self::Issue(..) => ("HKNEZ", "HINEZS"),
            Self::Offer(_) => ("HKFPO", "HIFPOS"),
        }
    }
}

/// Constraints for a negotiated job/version.
struct Rules {
    /// Whether notice references may be sent (all held revisions if true).
    notices: bool,
    /// Whether a third-party beneficiary is allowed.
    beneficiary: bool,
    /// Buy/sell settlement policy code.
    alternate: String,
    /// Whether the CASH field is required.
    cash: bool,
    /// Whether a callback number is required.
    phone: bool,
    /// Maximum buy value, zero meaning unlimited.
    cap: Option<Amount>,
    /// Whether the bank allows the page size input.
    page_size: bool,
    /// Whether the disclosure is base64 encoded.
    base64: bool,
}

impl Rules {
    /// Reads only the parameters for the selected order family and version.
    fn load(caps: &Capabilities, kind: &Kind, version: u16) -> Result<Self, Error> {
        macro_rules! rules {
            ($p:ident, $beneficiary:expr, $size:expr, $base:expr) => {
                Self {
                    notices: $p.wichtige_informationen_verpflichtend,
                    beneficiary: $beneficiary,
                    alternate: $p.abweichendes_verrechnungskonto_erlaubt,
                    cash: $p.verrechnungskonto_verpflichtend,
                    phone: $p.telefonnummer_verpflichtend,
                    cap: $p.maximal_zulaessiger_auftragswert,
                    page_size: $size,
                    base64: $base,
                }
            };
        }
        Ok(match (kind, version) {
            (Kind::Issue(..), 2) => {
                let p = params::<Hinezs2>(caps)?.parameter_neuemission_zeichnen;
                rules!(p, p.beguenstigter_moeglich, false, false)
            }
            (Kind::Issue(..), 3) => {
                let p = params::<Hinezs3>(caps)?.parameter_neuemission_zeichnen;
                rules!(
                    p,
                    p.beguenstigter_moeglich,
                    p.eingabe_anzahl_eintraege_erlaubt,
                    p.base64_kodiert
                )
            }
            (Kind::Offer(_), 2) => {
                let p = params::<Hifpos2>(caps)?.parameter_festpreisorder;
                rules!(p, false, false, false)
            }
            (Kind::Offer(_), 3) => {
                let p = params::<Hifpos3>(caps)?.parameter_festpreisorder;
                rules!(
                    p,
                    false,
                    p.eingabe_anzahl_eintraege_erlaubt,
                    p.base64_kodiert
                )
            }
            _ => return Err(Error::Unsupported("unsupported buy order version")),
        })
    }
}

/// Compares an exactly priced unit order with a monetary boundary. Unknown
/// currencies, market prices and nominal quotations cannot prove compliance.
fn compare_value(
    quantity: Quantity,
    price: Option<Price>,
    boundary: Amount,
) -> Result<Ordering, Error> {
    let (Quantity::Units(q), Some(Price::Amount(p))) = (quantity, price) else {
        return Err(Error::Unsupported("cannot verify buy order value"));
    };
    if p.currency != boundary.currency {
        return Err(Error::Unsupported(
            "buy order currency differs from boundary",
        ));
    }
    let product = u128::from(q.coefficient()) * u128::from(p.value.coefficient());
    let rhs = u128::from(boundary.value.coefficient());
    let scale = q.scale() + p.value.scale();
    Ok(if scale > boundary.value.scale() {
        rhs.checked_mul(10u128.pow(u32::from(scale - boundary.value.scale())))
            .map_or(Ordering::Less, |n| product.cmp(&n))
    } else {
        product
            .checked_mul(10u128.pow(u32::from(boundary.value.scale() - scale)))
            .map_or(Ordering::Greater, |n| n.cmp(&rhs))
    })
}

/// Verifies national and international fields identify the same German account.
fn international(cash: &Settlement) -> Result<KontoverbindungInternationalV1, Error> {
    let (iban, bic) = cash.international.as_ref().ok_or(Error::Unsupported(
        "version 3 settlement requires IBAN and BIC",
    ))?;
    let n = &cash.national;
    let code = n
        .bank
        .code
        .as_deref()
        .ok_or(Error::Protocol("missing settlement bank code"))?;
    let s = iban.as_str();
    if n.number.is_empty()
        || n.number.len() > 10
        || !n.number.bytes().all(|b| b.is_ascii_digit())
        || s.len() != 22
        || !s.starts_with("DE")
        || !s[2..].bytes().all(|b| b.is_ascii_digit())
        || s.get(4..) != Some(&format!("{code}{:0>10}", n.number))
    {
        return Err(Error::Protocol("settlement IBAN does not match MT account"));
    }
    Ok(KontoverbindungInternationalV1 {
        iban: Some(iban.clone()),
        bic: Some(bic.clone()),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    })
}

/// Validates the listing identity and the quantity convention if known.
fn listing(
    order: &Order,
    reference: Option<&InstrumentReference>,
    unit: Option<QuotationUnit>,
) -> Result<(), Error> {
    if !matches!((&order.instrument,reference),(Instrument::Isin(a),Some(InstrumentReference::Isin(b)))|(Instrument::Wkn(a),Some(InstrumentReference::Wkn(b))) if a==b)
    {
        return Err(Error::Protocol("order instrument differs from listing"));
    }
    if !matches!(
        (order.quantity, unit),
        (_, None)
            | (Quantity::Units(_), Some(QuotationUnit::PerUnit))
            | (Quantity::Nominal(_), Some(QuotationUnit::Percent))
    ) {
        return Err(Error::Unsupported(
            "unsupported or inconsistent quotation unit",
        ));
    }
    Ok(())
}

/// Compares bank-local date and optional time, treating date-only boundaries
/// as inclusive for the whole German banking day.
fn compare_issue_time(bound: IssueDate) -> Result<Ordering, Error> {
    let now = crate::client::banking_now()?;
    Ok(now
        .date()
        .cmp(&bound.date)
        .then_with(|| bound.time.map_or(Ordering::Equal, |t| now.time().cmp(&t))))
}

/// Aligns two finite FinTS magnitudes at a common scale without rounding.
fn aligned(a: Decimal, b: Decimal) -> (u128, u128) {
    let scale = a.scale().max(b.scale());
    (
        u128::from(a.coefficient()) * 10u128.pow(u32::from(scale - a.scale())),
        u128::from(b.coefficient()) * 10u128.pow(u32::from(scale - b.scale())),
    )
}

/// Checks the quantitative and time restrictions returned in the issue list.
fn issue_terms(i: &NewIssue, q: Quantity, price: Option<Price>) -> Result<(), Error> {
    if i.opens
        .map(compare_issue_time)
        .transpose()?
        .is_some_and(|c| c.is_lt())
    {
        return Err(Error::Unsupported("subscription window has not opened"));
    }
    if let Some(min) = i.minimum_units {
        let Quantity::Units(q) = q else {
            return Err(Error::Unsupported("unit subscription minimum"));
        };
        let (v, min) = aligned(q, min);
        if v < min {
            return Err(Error::Unsupported("subscription below minimum units"));
        }
    }
    if let Some(min) = i.minimum_amount.filter(|a| a.value.coefficient() != 0)
        && compare_value(q, i.price.map(Price::Amount), min)?.is_lt()
    {
        return Err(Error::Unsupported("subscription below minimum amount"));
    }
    if let Some(p) = price {
        if !matches!(
            (i.quotation_unit, p),
            (Some(QuotationUnit::PerUnit), Price::Amount(_))
                | (Some(QuotationUnit::Percent), Price::Percent(_))
        ) {
            return Err(Error::Unsupported(
                "unknown or inconsistent issue price convention",
            ));
        }
        let v = match p {
            Price::Amount(a) => {
                if i.currency
                    .or(i.price.map(|p| p.currency))
                    .or(i.price_from.map(|p| p.currency))
                    .or(i.price_to.map(|p| p.currency))
                    != Some(a.currency)
                {
                    return Err(Error::Protocol("subscription price currency mismatch"));
                }
                a.value
            }
            Price::Percent(v) => v,
        };
        for (bound, invalid) in [
            (i.price_from, Ordering::Less),
            (i.price_to, Ordering::Greater),
        ] {
            if let Some(bound) = bound {
                let Price::Amount(a) = p else {
                    return Err(Error::Unsupported("cannot verify issue price range"));
                };
                let (v, b) = aligned(v, bound.value);
                if a.currency != bound.currency || v.cmp(&b) == invalid {
                    return Err(Error::Unsupported("outside issue price range"));
                }
            }
        }
        if let Some(step) = i.limit_step {
            let (v, s) = aligned(v, step);
            if s == 0 || !v.is_multiple_of(s) {
                return Err(Error::Unsupported("invalid subscription limit increment"));
            }
        }
    }
    Ok(())
}

/// Frozen fields for one customer instruction.
struct Prepared {
    /// Snapshot-local depot identity.
    account: AccountId,
    /// Negotiated version retained for confirmation.
    version: u16,
    /// Job-specific request fields.
    kind: Kind,
    /// Original binary MT 502.
    mt: Vec<u8>,
    /// Original disclosures and settlement instructions.
    details: OrderDetails,
}

impl<T: Transport> Client<T> {
    /// Submits one new issue subscription. Supply all held notice revisions
    /// when required. An empty slice declares there are none.
    pub fn subscribe_issue(
        &mut self,
        depot: &AccountId,
        issue: &NewIssue,
        order: &Order,
        subscription: Subscription,
        details: OrderDetails,
        notices: &[NoticeVersion],
    ) -> Operation<impl Future<Output = Result<BuyReceipt<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            listing(order, issue.instrument.as_ref(), issue.quotation_unit)?;
            issue_terms(issue, order.quantity, subscription.limit)?;
            if !issue.can_subscribe
                || issue.status.is_some_and(|s| s != IssueStatus::Open)
                || subscription.incentive.is_some() && !issue.allows_incentive
            {
                return Err(Error::Unsupported("issue not subscribable on these terms"));
            }
            self.place_buy(
                depot,
                order,
                Kind::Issue(subscription.beneficiary.map(Box::new), issue.closes),
                Profile::Subscription {
                    limit: subscription.limit,
                    incentive: subscription.incentive,
                },
                details,
                notices,
            )
            .await
        })
    }

    /// Purchases at the listed price, using matching instrument master data
    /// for the settlement currency and mandatory disclosure references.
    pub fn buy_fixed_price(
        &mut self,
        depot: &AccountId,
        offer: &FixedPriceOffer,
        order: &Order,
        master: &InstrumentData,
        mut details: OrderDetails,
        notices: &[NoticeVersion],
    ) -> Operation<impl Future<Output = Result<BuyReceipt<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            listing(order, Some(&offer.instrument), Some(master.quotation_unit))?;
            if offer
                .quotation_unit
                .is_some_and(|u| u != master.quotation_unit)
                || master.reference != offer.instrument
                || matches!(
                    master.tradability,
                    Some(Tradability::SellOnly | Tradability::Unavailable)
                )
            {
                return Err(Error::Unsupported(
                    "master data do not permit offer purchase",
                ));
            }
            if let Some(p) = &master.priips {
                details.priips = p.identifier.clone();
                details.document = match (&p.document_links, &p.document_version) {
                    (None, None) => None,
                    (Some(l), Some(v)) => Some((l.clone(), v.clone())),
                    _ => return Err(Error::Protocol("incomplete document reference")),
                };
            }
            let deal = match (offer.price, master.quotation_unit) {
                (None, _) => None,
                (Some(value), QuotationUnit::PerUnit) => Some(Price::Amount(Amount {
                    value,
                    currency: master
                        .settlement_currency
                        .ok_or(Error::Unsupported("unknown offer currency"))?,
                })),
                (Some(value), QuotationUnit::Percent) => Some(Price::Percent(value)),
                _ => return Err(Error::Unsupported("unknown offer price convention")),
            };
            if let Some(min) = offer
                .minimum_purchase
                .filter(|a| a.value.coefficient() != 0)
                && compare_value(order.quantity, deal, min)?.is_lt()
            {
                return Err(Error::Unsupported("order below minimum purchase"));
            }
            self.place_buy(
                depot,
                order,
                Kind::Offer(offer.offer_id.clone()),
                Profile::FixedPrice { deal },
                details,
                notices,
            )
            .await
        })
    }

    /// Validates the advertised terms before creating any financial message.
    async fn place_buy(
        &mut self,
        id: &AccountId,
        order: &Order,
        kind: Kind,
        profile: Profile,
        details: OrderDetails,
        notices: &[NoticeVersion],
    ) -> Result<BuyReceipt<'_, T>, Error> {
        let (job, bpd) = kind.codes();
        let (depot, version) = order_context(self, id, job, bpd, &[2, 3])?;
        let rules = Rules::load(self.capabilities(), &kind, version)?;
        if rules.cash && details.cash.is_none()
            || rules.phone && order.phone.is_none()
            || matches!(kind, Kind::Issue(Some(_), _)) && !rules.beneficiary
        {
            return Err(Error::Unsupported(
                "beneficiary, settlement or phone violates bank parameters",
            ));
        }
        if let Some(c) = &details.cash
            && !c.registered
        {
            let allowed = match rules.alternate.as_str() {
                "6" | "7" | "8" => true,
                "3" | "4" | "5" => c.national.bank == depot.bank,
                _ => false,
            };
            if !allowed {
                return Err(Error::Unsupported("alternate buy settlement not permitted"));
            }
        }
        if version == 2 && (details.priips.is_some() || details.document.is_some())
            || details
                .page_size
                .is_some_and(|s| !rules.page_size || !(1..=9999).contains(&s))
        {
            return Err(Error::Unsupported("disclosure or page size not supported"));
        }
        let price = match &profile {
            Profile::FixedPrice { deal } => *deal,
            Profile::Subscription { limit, .. } => *limit,
            _ => return Err(Error::Protocol("unexpected buy profile")),
        };
        let account = self.capabilities().account(id)?;
        for limit in account.limit.iter().chain(
            account
                .permissions
                .iter()
                .filter(|p| p.transaction == job)
                .filter_map(|p| p.limit.as_ref()),
        ) {
            if limit.kind != LimitKind::SingleOrder
                || compare_value(
                    order.quantity,
                    price,
                    limit
                        .amount
                        .ok_or(Error::Unsupported("unknown customer buy limit"))?,
                )?
                .is_gt()
            {
                return Err(Error::Unsupported("cannot verify customer buy limit"));
            }
        }
        if let Some(cap) = rules.cap.filter(|a| a.value.coefficient() != 0)
            && compare_value(order.quantity, price, cap)?.is_gt()
        {
            return Err(Error::Unsupported("order exceeds bank buy limit"));
        }
        let mt = mt502::encode(
            order,
            &profile,
            &depot,
            details.cash.as_ref().map(|c| &c.national),
        )
        .map_err(|_| Error::Protocol("invalid MT 502 buy instruction"))?;
        Prepared {
            account: *id,
            version,
            kind,
            details,
            mt,
        }
        .send(self, (None, None), notices)
        .await
    }
}

impl<'a, T: Transport> BuyConfirmation<'a, T> {
    /// Sends the unchanged instruction once after explicit customer review.
    /// Never call this merely because transport failed or a reply was partial.
    pub fn confirm_after_review(
        self,
        acknowledged: &[NoticeVersion],
    ) -> Operation<impl Future<Output = Result<BuyReceipt<'a, T>, Error>>> {
        self.guard.resume(async move {
            if !self.required.iter().all(|n| acknowledged.contains(n)) {
                return Err(Error::Protocol(
                    "confirmation missing updated notice revisions",
                ));
            }
            self.order
                .send(self.client, self.references, acknowledged)
                .await
        })
    }
}

impl Prepared {
    /// Constructs the negotiated layout and collects all correlated responses.
    async fn send<'a, T: Transport>(
        self,
        client: &'a mut Client<T>,
        references: (Option<String>, Option<String>),
        notices: &[NoticeVersion],
    ) -> Result<BuyReceipt<'a, T>, Error> {
        if let Kind::Issue(_, Some(close)) = &self.kind
            && compare_issue_time(*close)?.is_gt()
        {
            return Err(Error::Unsupported("subscription window closed"));
        }
        let (job, bpd) = self.kind.codes();
        let (depot, _) = order_context(client, &self.account, job, bpd, &[self.version])?;
        let rules = Rules::load(client.capabilities(), &self.kind, self.version)?;
        check_revisions(notices)?;
        if !rules.notices && !notices.is_empty() {
            return Err(Error::Unsupported("bank forbids notice references"));
        }
        let acknowledged = notices.iter().map(NoticeVersion::wire).collect();
        let (instruction, number) = references;
        let mt = Some(self.mt.clone());
        let cash = self.details.cash.as_ref();
        let details = &self.details;
        let (link, link_version) = details.document.clone().unzip();
        let result = match (&self.kind, self.version) {
            (Kind::Offer(id), 2) => {
                client
                    .exchange(Hkfpo2 {
                        depot,
                        auftragsidentifikation: instruction,
                        ordernummer: number,
                        wertpapierorder: mt,
                        festpreisangebotsnummer: Some(id.clone()),
                        verrechnungskonto: cash.map(|c| c.national.clone()),
                        referenz_auf_wichtige_informationen: acknowledged,
                    })
                    .await?
            }
            (Kind::Offer(id), 3) => {
                client
                    .exchange(Hkfpo3 {
                        depot,
                        auftragsidentifikation: instruction,
                        ordernummer: number,
                        wertpapierorder: mt,
                        festpreisangebotsnummer: Some(id.clone()),
                        verrechnungskonto: cash.map(international).transpose()?,
                        priipsidentifikation: details.priips.clone(),
                        link_kid_wai: link,
                        versionsnummer_link_kid_wai: link_version,
                        maximale_anzahl_eintraege: details.page_size.map(u64::from),
                        aufsetzpunkt: None,
                        referenz_auf_wichtige_informationen: acknowledged,
                    })
                    .await?
            }
            (Kind::Issue(b, _), 2) => {
                client
                    .exchange(Hknez2 {
                        depot,
                        auftragsidentifikation: instruction,
                        ordernummer: number,
                        wertpapierorder: mt,
                        beguenstigter: b.as_deref().map(Beneficiary::wire),
                        geburtsdatum_beguenstigter: b.as_ref().and_then(|b| b.birth_date),
                        verrechnungskonto: cash.map(|c| c.national.clone()),
                        referenz_auf_wichtige_informationen: acknowledged,
                    })
                    .await?
            }
            (Kind::Issue(b, _), 3) => {
                client
                    .exchange(Hknez3 {
                        depot,
                        auftragsidentifikation: instruction,
                        ordernummer: number,
                        wertpapierorder: mt,
                        beguenstigter: b.as_deref().map(Beneficiary::wire),
                        geburtsdatum_beguenstigter: b.as_ref().and_then(|b| b.birth_date),
                        verrechnungskonto: cash.map(international).transpose()?,
                        priipsidentifikation: details.priips.clone(),
                        link_kid_wai: link,
                        versionsnummer_link_kid_wai: link_version,
                        maximale_anzahl_eintraege: details.page_size.map(u64::from),
                        aufsetzpunkt: None,
                        referenz_auf_wichtige_informationen: acknowledged,
                    })
                    .await?
            }
            _ => return Err(Error::Unsupported("unsupported buy order version")),
        };
        if result.codes.iter().any(|c| c.message.code() == "3040") {
            return Err(Error::Protocol(
                "incomplete buy receipt; check order status, do not replay",
            ));
        }
        let rows = buy_records(&result, &self.kind, self.version, rules.base64)?;
        let confirmation = match rows.as_slice() {
            [r] if can_confirm(r, &result.codes) => Some(BuyConfirmation {
                required: if rules.notices {
                    let updated: Vec<_> = r.notices.iter().map(|n| n.revision.clone()).collect();
                    check_revisions(&updated)?;
                    notices
                        .iter()
                        .filter(|held| !updated.iter().any(|u| u.category == held.category))
                        .cloned()
                        .chain(updated.iter().cloned())
                        .collect()
                } else {
                    Vec::new()
                },
                guard: client.steps.suspend(),
                client,
                order: self,
                references: (r.instruction.clone(), r.number.clone()),
            }),
            _ => None,
        };
        Ok(BuyReceipt {
            records: rows,
            feedback: result.codes,
            confirmation,
        })
    }
}

/// Requires consistent evidence of an unprocessed order before offering review.
fn can_confirm(r: &BuyRecord, codes: &[ResponseCode]) -> bool {
    r.resend
        && matches!(
            r.status,
            None | Some(OrderState::Unknown | OrderState::Rejected)
        )
        && r.split.is_none()
        && r.execution.is_none()
        && r.settlement.is_none()
        && (r.instruction.is_some() || r.number.is_some())
        && r.instruction
            .iter()
            .chain(&r.number)
            .all(|s| !s.trim().is_empty())
        && super::review_feedback(codes)
}

/// Collects one version 2 reply or all version 3 splits without replaying.
fn buy_records(
    result: &ResponseSegments,
    kind: &Kind,
    version: u16,
    base64: bool,
) -> Result<Vec<BuyRecord>, Error> {
    macro_rules! collect {
        ($ty:ty,$r:ident,$exec:expr,$settlement:expr,$pdf:expr,$target:expr) => {{
            records::<$ty>(result)?
                .into_iter()
                .map(|$r| {
                    let pdf: Option<Vec<u8>> = $pdf;
                    Ok(BuyRecord {
                        resend: $r.erneutes_senden_erforderlich,
                        instruction: $r.auftragsidentifikation,
                        number: $r.ordernummer,
                        split: $r.ordernummer_splitting,
                        status: $r
                            .wertpapierorderstatus
                            .as_deref()
                            .map(OrderState::try_from)
                            .transpose()?,
                        information: $r.auftragsbezogene_informationen,
                        execution: $exec,
                        settlement: $settlement,
                        disclosure: pdf
                            .map(|p| {
                                if base64 {
                                    STANDARD
                                        .decode(p)
                                        .map_err(|_| Error::Protocol("invalid base64 disclosure"))
                                } else {
                                    Ok(p)
                                }
                            })
                            .transpose()?,
                        target_market: $target,
                        notices: $r
                            .wichtige_informationen
                            .into_iter()
                            .map(Notice::try_from)
                            .collect::<Result<_, _>>()?,
                    })
                })
                .collect::<Result<Vec<_>, Error>>()?
        }};
    }
    let rows = match (kind, version) {
        (Kind::Offer(_), 2) => collect!(
            Hifpo2,
            r,
            r.ausfuehrungsanzeige,
            r.wertpapierabrechnung,
            None,
            None
        ),
        (Kind::Offer(_), 3) => collect!(
            Hifpo3,
            r,
            r.ausfuehrungsanzeige,
            r.wertpapierabrechnung,
            r.exante_offenlegung_pdf,
            r.zielmarktdaten
        ),
        (Kind::Issue(..), 2) => collect!(Hinez2, r, None, None, None, None),
        (Kind::Issue(..), 3) => collect!(
            Hinez3,
            r,
            None,
            None,
            r.exante_offenlegung_pdf,
            r.zielmarktdaten
        ),
        _ => return Err(Error::Unsupported("unsupported buy reply version")),
    };
    if rows.is_empty() || version == 2 && rows.len() != 1 {
        return Err(Error::Protocol(
            "missing or ambiguous buy receipt; check order status",
        ));
    }
    Ok(rows)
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
        BuyReceipt, FixedPriceOffer, InstrumentData, Kind, NewIssue, OrderDetails, Price, Quantity,
        Subscription, buy_records, can_confirm, compare_value,
        mt502::{Instrument, Order, TradingSession},
    };
    use crate::{
        client::{Client, Error, capabilities::AccountId, investments::order_reads::OrderState},
        dialog::{
            DialogConfig,
            request::{ResponseCode, ResponseSegments},
        },
        field::Amount,
        parse_message,
        segments::{
            SegmentPayload,
            hi::{Hinea2, Hiwfp3, Hiwsd3},
        },
        transport::Transport,
    };

    /// In-memory peer that checks each financial message before replying.
    struct Bank {
        /// Subscription rather than fixed-price order.
        issue: bool,
        /// Only advertised job version.
        version: u16,
        /// Number of messages including initialization.
        count: Arc<AtomicU16>,
        /// MT captured for the confirmation comparison.
        mt: Mutex<Vec<u8>>,
    }

    impl Transport for Bank {
        type Error = Infallible;
        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.count.fetch_add(1, Ordering::SeqCst) + 1;
            let (job, reply) = if self.issue {
                ("HKNEZ", "HINEZ")
            } else {
                ("HKFPO", "HIFPO")
            };
            let v = self.version;
            let body = if n == 1 {
                let mut p = if self.issue {
                    "J:N:0:N:J".to_owned()
                } else {
                    "J:0:N:J".to_owned()
                };
                if v == 3 {
                    p.push_str(":::N:N")
                }
                format!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'{reply}S:4:{v}:4+1+1+1+{p}'HIPINS:5:1:4+1+1+0+:::::{job}:N'HIUPA:6:4:4+12345+4+0'HIUPD:7:6:4+0123::280:10020030++12345+1+EUR+Holder++++{job}:1'"
                )
            } else {
                let outer = parse_message(bytes).expect("signed envelope");
                let inner =
                    parse_message(outer[2].de(0, 0).expect("container")).expect("signed jobs");
                let s = inner
                    .iter()
                    .find(|s| s.seg_type() == job)
                    .expect("expected order job");
                assert_eq!(s.version(), v);
                assert_eq!(s.de(0, 0), Some(b"0123".as_slice()));
                assert!(s.is_binary(3, 0));
                if !self.issue {
                    assert_eq!(s.de(4, 0), Some(b"OFFER".as_slice()));
                }
                let mt = s.de(3, 0).expect("MT 502");
                let mut original = self.mt.lock().expect("fixture lock");
                match n {
                    2 => {
                        assert!(s.de(1, 0).is_none_or(<[u8]>::is_empty));
                        original.extend_from_slice(mt);
                        let notices = 6 + usize::from(!self.issue) * 2 + usize::from(v == 3) * 2;
                        let mut fields = vec![""; notices + 1];
                        fields[..6].copy_from_slice(&[
                            "J",
                            "REQ",
                            "ORDER",
                            "",
                            "3",
                            "Review terms",
                        ]);
                        fields[notices] = "1::20260201:3:Terms";
                        format!(
                            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3060::Confirm'{reply}:4:{v}:3+{}'",
                            fields.join("+")
                        )
                    }
                    3 => {
                        assert_eq!(s.de(1, 0), Some(b"REQ".as_slice()));
                        assert_eq!(s.de(2, 0), Some(b"ORDER".as_slice()));
                        assert_eq!(mt, original.as_slice());
                        let references = 6 + usize::from(self.issue) + usize::from(v == 3) * 5;
                        assert_eq!(s.de(references, 3), Some(b"3".as_slice()));
                        format!(
                            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted'{reply}:4:{v}:3+N+REQ+ORDER++2'"
                        )
                    }
                    _ => panic!("unexpected order replay"),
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

    /// Decodes an offline listing or instrument master record.
    fn fixture<P: SegmentPayload>(bytes: &[u8]) -> P {
        parse_message(bytes).expect("wire segment")[0]
            .decode_as()
            .expect("typed segment")
    }

    /// Calls the public job using a listing with the same instrument identity.
    async fn submit<'a>(
        client: &'a mut Client<Bank>,
        depot: &AccountId,
        issue: bool,
        order: &Order,
    ) -> Result<BuyReceipt<'a, Bank>, Error> {
        if issue {
            let listing =
                NewIssue::try_from(fixture::<Hinea2>(b"HINEA:6:2:4+2:123ABC+Open+2+J+EUR+1+N'"))?;
            client
                .subscribe_issue(
                    depot,
                    &listing,
                    order,
                    Subscription {
                        limit: None,
                        incentive: None,
                        beneficiary: None,
                    },
                    OrderDetails::default(),
                    &[],
                )
                .await
        } else {
            let offer = FixedPriceOffer::try_from(fixture::<Hiwfp3>(
                b"HIWFP:6:3:4+OFFER+2:123ABC+Example+Bonds'",
            ))?;
            let mut fields = vec!["2:123ABC", "Example", "1", "1"];
            fields.resize(13, "");
            fields.push("XETR:10,");
            let master = InstrumentData::try_from(fixture::<Hiwsd3>(
                format!("HIWSD:4:3:3+{}'", fields.join("+")).as_bytes(),
            ))?;
            client
                .buy_fixed_price(depot, &offer, order, &master, OrderDetails::default(), &[])
                .await
        }
    }

    /// Exercises each negotiated layout with rejection before transport and
    /// a separate, byte-identical order only after customer review.
    #[tokio::test]
    async fn review_precedes_resubmission_in_each_buy_layout() {
        for (issue, version) in [(true, 2), (true, 3), (false, 2), (false, 3)] {
            let count = Arc::new(AtomicU16::new(0));
            let bank = Bank {
                issue,
                version,
                count: count.clone(),
                mt: Mutex::default(),
            };
            let mut client = Client::new(
                bank,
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
            let depot = *client
                .capabilities()
                .accounts()
                .next()
                .expect("fixture depot")
                .0;

            let mut order = Order {
                instrument: Instrument::Wkn("123ABC".into()),
                quantity: Quantity::Units("1,".parse().expect("quantity")),
                session: TradingSession::Continuous,
                phone: None,
            };
            assert!(submit(&mut client, &depot, issue, &order).await.is_err());
            assert_eq!(count.load(Ordering::SeqCst), 1);
            order.phone = Some("123456".into());
            let receipt = submit(&mut client, &depot, issue, &order)
                .await
                .expect("first receipt");
            assert_eq!(count.load(Ordering::SeqCst), 2);
            let ack = receipt.records[0].notices[0].revision.clone();
            let receipt = receipt
                .confirmation
                .expect("review requested")
                .confirm_after_review(&[ack])
                .await
                .expect("separate confirmation");
            assert_eq!(receipt.records[0].status, Some(OrderState::Accepted));
            assert!(receipt.confirmation.is_none());
            assert_eq!(count.load(Ordering::SeqCst), 3);
        }
    }

    /// Rejects ambiguous feedback and processing evidence even with resend J.
    #[test]
    fn contradictory_receipt_never_permits_confirmation() {
        let response = ResponseSegments {
            codes: Vec::new(),
            data: parse_message(b"HIFPO:4:3:3+J+REQ++++Review+@3@mtx++@4@UERG'")
                .expect("bank reply"),
        };
        let mut rows =
            buy_records(&response, &Kind::Offer("offer".into()), 3, true).expect("decoded reply");
        let r = &mut rows[0];
        assert_eq!(r.disclosure.as_deref(), Some(b"PDF".as_slice()));
        assert!(!can_confirm(r, &[]));
        r.execution = None;
        assert!(can_confirm(r, &[]));
        for code in ["0020", "0010", "3000", "3040", "3820", "9999"] {
            assert!(!can_confirm(
                r,
                &[ResponseCode::new(code.into(), String::new())]
            ));
        }
        r.split = Some("split".into());
        assert!(!can_confirm(r, &[]));
        r.split = None;
        r.status = Some(OrderState::PartiallyExecuted);
        assert!(!can_confirm(r, &[]));
    }

    /// Uses exact fractional multiplication, not rounded or estimated prices.
    #[test]
    fn monetary_limits_require_an_exact_common_currency() {
        let amount = |value: &str| Amount {
            currency: "EUR".parse().expect("currency"),
            value: value.parse().expect("magnitude"),
        };
        let q = Quantity::Units("1,25".parse().expect("quantity"));
        let p = Some(Price::Amount(amount("4,02")));
        assert!(compare_value(q, p, amount("5,025")).expect("equal").is_eq());
        assert!(
            compare_value(q, p, amount("5,02"))
                .expect("above cap")
                .is_gt()
        );
        assert!(compare_value(q, None, amount("5,")).is_err());
    }
}
