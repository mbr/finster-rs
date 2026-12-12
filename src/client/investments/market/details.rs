//! Master data and bank research for a single security.

use jiff::civil::Date;

use super::{depot_job, quotes::QuotationUnit};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        investments::{InstrumentReference, has_no_entries, records},
        operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::{CurrencyCode, Decimal, NationalAccount, schema::layouts},
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// Describes the order for which master data is requested.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrderSide {
    /// Purchases the security.
    Buy,
    /// Sells the security.
    Sell,
}

impl OrderSide {
    /// Returns the order indicator accepted by the master data job.
    fn code(self) -> &'static str {
        match self {
            Self::Buy => "K",
            Self::Sell => "V",
        }
    }
}

/// Bank research and optional illustration for a security.
#[derive(Debug)]
pub struct InstrumentInfo {
    /// Reference echoed by the bank.
    pub reference: InstrumentReference,
    /// Bank's description of the security.
    pub name: Option<String>,
    /// Research or other bank-specific information.
    pub text: Option<String>,
    /// Bank's graphic format identifier.
    pub graphic_format: Option<String>,
    /// Illustration in its original format.
    pub graphic: Option<Vec<u8>>,
    /// Further information published by the bank.
    pub web_link: Option<String>,
}

impl TryFrom<hi::Hiwpi3> for InstrumentInfo {
    type Error = Error;

    fn try_from(value: hi::Hiwpi3) -> Result<Self, Error> {
        Ok(Self {
            reference: value.wertpapierreferenz.try_into()?,
            name: value.wertpapierbezeichnung,
            text: value.wertpapierinformation,
            graphic_format: value.grafikformat,
            graphic: value.grafik,
            web_link: value.weblink,
        })
    }
}

/// Defines a domain record and transfers its fields from the protocol layout.
macro_rules! detail_record {
    ($(#[$doc:meta])* $name:ident from $source:ident { $($(#[$fd:meta])* $field:ident: $ty:ty = $wire:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub struct $name { $($(#[$fd])* pub $field: $ty,)* }
        impl From<layouts::$source> for $name {
            fn from(value: layouts::$source) -> Self { Self { $($field: value.$wire,)* } }
        }
    };
}

detail_record! {
    /// Exchange and trading terms for a security.
    TradingVenue from BoersenplatzinformationV3 {
        /// Exchange MIC.
        exchange: String = boersenplatz,
        /// Currency of trades at this exchange.
        currency: CurrencyCode = handelswaehrung,
        /// Trading model code.
        trading_model: Option<String> = handelstyp,
        /// Xetra trading model code.
        xetra_model: Option<String> = handelstyp_xetra,
        /// Minimum tradable unit.
        minimum_unit: Option<Decimal> = kleinste_handelbare_einheit,
        /// Foreign market segment.
        foreign_segment: Option<String> = marktsegment_ausland,
        /// Domestic market segment codes.
        domestic_segments: Vec<String> = marktsegment_inland,
    }
}

detail_record! {
    /// Equity-specific master data.
    EquityData from StammdatenAktienV2 {
        /// Home exchange MIC.
        home_exchange: Option<String> = heimatboerse,
        /// Nominal share value.
        par_value: Option<Decimal> = nennwert_wert,
        /// Capital change code.
        capital_change: Option<String> = kapitalveraenderungen,
        /// Nominal value of the change.
        change_value: Option<Decimal> = nominalwert_der_kapitalveraenderung,
        /// Dividend amount.
        dividend: Option<Decimal> = dividende,
        /// General meeting date.
        meeting_date: Option<Date> = hvtermin,
    }
}

detail_record! {
    /// Bond-specific master data.
    BondData from StammdatenRentenV2 {
        /// Home exchange MIC.
        home_exchange: Option<String> = heimatboerse,
        /// Nominal interest rate.
        coupon: Option<Decimal> = nominalzinssatz,
        /// Date of issue.
        issued: Option<Date> = emissionsdatum,
        /// Date of maturity.
        maturity: Option<Date> = faelligkeit,
        /// First coupon date.
        first_coupon: Option<Date> = erster_zinstermin,
        /// Interest period code.
        coupon_period: Option<String> = zinsperiode,
        /// Redemption price.
        redemption_price: Option<Decimal> = einloesungskurs,
        /// Redemption method code.
        redemption_method: Option<String> = einloesungsart,
    }
}

detail_record! {
    /// Warrant-specific master data.
    WarrantData from StammdatenOptionsscheineV1 {
        /// Home exchange MIC.
        home_exchange: Option<String> = heimatboerse,
        /// Date of maturity.
        maturity: Option<Date> = faelligkeit,
        /// Underlying instrument.
        underlying: Option<String> = underlying,
        /// Subscription ratio.
        ratio: Option<String> = bezugsverhaeltnis,
    }
}

detail_record! {
    /// Fund-specific master data.
    FundData from StammdatenFondsV2 {
        /// Date of maturity.
        maturity: Option<Date> = faelligkeit,
        /// First day eligible for reinvestment discount.
        discount_from: Option<Date> = wiederanlagerabatt_von,
        /// Last day eligible for reinvestment discount.
        discount_until: Option<Date> = wiederanlagerabatt_bis,
        /// Reinvestment discount amount.
        discount: Option<Decimal> = wiederanlagerabatt_hoehe,
        /// Subscription surcharge.
        sales_charge: Option<Decimal> = ausgabeaufschlag,
        /// Management fee.
        management_fee: Option<Decimal> = verwaltungsgebuehr,
        /// Depositary fee.
        depositary_fee: Option<Decimal> = depotbankgebuehr,
        /// Additional remarks.
        remarks: Option<String> = bemerkungen,
        /// Link to sales documents.
        documents_link: Option<String> = link_verkaufsunterlagen,
    }
}

impl From<layouts::StammdatenFondsV1> for FundData {
    fn from(value: layouts::StammdatenFondsV1) -> Self {
        Self {
            maturity: value.faelligkeit,
            discount_from: value.wiederanlagerabatt_von,
            discount_until: value.wiederanlagerabatt_bis,
            discount: value.wiederanlagerabatt_hoehe,
            sales_charge: value.ausgabeaufschlag,
            management_fee: value.verwaltungsgebuehr,
            depositary_fee: value.depotbankgebuehr,
            remarks: value.bemerkungen,
            documents_link: None,
        }
    }
}

/// Data concerning the execution of orders for the requested account.
#[derive(Debug)]
pub struct ExecutionData {
    /// Whether the instrument is complex, if the bank can determine it.
    pub complex: Option<bool>,
    /// Best execution venue MIC.
    pub best_exchange: Option<String>,
    /// Associated custody account.
    pub custody_account: Option<NationalAccount>,
    /// Whether this account is execution-only.
    pub execution_only: Option<bool>,
    /// Whether this account supports direct trading.
    pub direct_trading: Option<bool>,
}

/// Regulatory disclosure references in a master data response.
#[derive(Debug)]
pub struct PriipsData {
    /// Whether PRIIPs disclosures apply to the instrument.
    pub relevant: bool,
    /// Disclosure identifier.
    pub identifier: Option<String>,
    /// Bank-provided tagged links to key information and sales documents.
    pub document_links: Option<String>,
    /// Version supplied with the links.
    pub document_version: Option<String>,
    /// Bank's notice concerning the links.
    pub notice: Option<String>,
}

/// Master data specific to the instrument's category.
#[derive(Debug)]
pub enum InstrumentClass {
    /// A share in a company.
    Equity(EquityData),
    /// A fixed-income instrument.
    Bond(BondData),
    /// A fund unit.
    Fund(FundData),
    /// A warrant on another instrument.
    Warrant(WarrantData),
}

/// Trading availability reported by the bank for this security.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tradability {
    /// No trading is available.
    Unavailable,
    /// Only purchases are available.
    BuyOnly,
    /// Only sales are available.
    SellOnly,
    /// Both purchases and sales are available.
    BuyAndSell,
    /// The security can also be traded on Xetra.
    IncludingXetra,
}

impl TryFrom<&str> for Tradability {
    type Error = Error;

    fn try_from(code: &str) -> Result<Self, Error> {
        match code {
            "0" => Ok(Self::Unavailable),
            "1" => Ok(Self::BuyOnly),
            "2" => Ok(Self::SellOnly),
            "3" => Ok(Self::BuyAndSell),
            "4" => Ok(Self::IncludingXetra),
            _ => Err(Error::Protocol("unknown tradability code")),
        }
    }
}

/// Master data for a security, including its class-specific details.
#[derive(Debug)]
pub struct InstrumentData {
    /// Reference echoed by the bank.
    pub reference: InstrumentReference,
    /// Security name.
    pub name: String,
    /// Unit in which the price is quoted.
    pub quotation_unit: QuotationUnit,
    /// Instrument category and its terms.
    pub class: InstrumentClass,
    /// Security type code.
    pub kind: Option<u64>,
    /// Security group code.
    pub group: Option<String>,
    /// Bank's type description.
    pub kind_description: Option<String>,
    /// Custody account currency.
    pub custody_currency: Option<CurrencyCode>,
    /// Settlement currency.
    pub settlement_currency: Option<CurrencyCode>,
    /// Trading availability at this bank.
    pub tradability: Option<Tradability>,
    /// Bank-specific risk class.
    pub risk_class: Option<String>,
    /// Issuer code.
    pub issuer: Option<u64>,
    /// Additional bank information.
    pub additional_info: Option<String>,
    /// Account and execution information if the job supports it.
    pub execution: Option<ExecutionData>,
    /// Regulatory disclosure information if the job supports it.
    pub priips: Option<PriipsData>,
    /// Venues carrying this instrument.
    pub venues: Vec<TradingVenue>,
}

/// Maps the shared fields without requiring a second wire representation.
macro_rules! instrument_data {
    ($wire:ident, $execution:expr, $priips:expr) => {
        InstrumentData {
            reference: $wire.wertpapierreferenz.try_into()?,
            name: $wire.wertpapierbezeichnung,
            quotation_unit: QuotationUnit::try_from($wire.einheit_der_effektennotiz.as_str())?,
            class: match (
                $wire.wertpapierkategorie.as_str(),
                $wire.stammdaten_aktien,
                $wire.stammdaten_renten,
                $wire.stammdaten_fonds,
                $wire.stammdaten_optionsscheine,
            ) {
                ("1", Some(x), None, None, None) => InstrumentClass::Equity(x.into()),
                ("2", None, Some(x), None, None) => InstrumentClass::Bond(x.into()),
                ("3", None, None, Some(x), None) => InstrumentClass::Fund(x.into()),
                ("4", None, None, None, Some(x)) => InstrumentClass::Warrant(x.into()),
                _ => {
                    return Err(Error::Protocol(
                        "master data does not match the instrument category",
                    ))
                }
            },
            kind: $wire.wertpapierart,
            group: $wire.wertpapiergruppe,
            kind_description: $wire.wertpapierart_text,
            custody_currency: $wire.depotwaehrung,
            settlement_currency: $wire.abrechnungswaehrung,
            tradability: $wire
                .ordern_moeglich
                .as_deref()
                .map(Tradability::try_from)
                .transpose()?,
            risk_class: $wire.risikoklasse_des_wertpapiers,
            issuer: $wire.emittent,
            additional_info: $wire.weitere_informationen,
            venues: $wire
                .boersenplatzinformation
                .into_iter()
                .map(Into::into)
                .collect(),
            execution: $execution,
            priips: $priips,
        }
    };
}

/// Extracts execution terms from response versions that carry them.
macro_rules! execution_data {
    ($wire:ident) => {
        Some(ExecutionData {
            complex: match $wire.kennzeichen_komplexes_finanzinstrument.as_deref() {
                Some("J") => Some(true),
                Some("N") => Some(false),
                Some("K") | None => None,
                _ => return Err(Error::Protocol("unknown instrument complexity code")),
            },
            best_exchange: $wire.bestexecutionboersenplatz,
            custody_account: $wire.depot,
            execution_only: $wire.kennzeichen_executiononlydepot,
            direct_trading: $wire.direkthandeldepot,
        })
    };
}

impl TryFrom<hi::Hiwsd3> for InstrumentData {
    type Error = Error;
    fn try_from(value: hi::Hiwsd3) -> Result<Self, Error> {
        Ok(instrument_data!(value, None, None))
    }
}

impl TryFrom<hi::Hiwsd4> for InstrumentData {
    type Error = Error;
    fn try_from(value: hi::Hiwsd4) -> Result<Self, Error> {
        Ok(instrument_data!(value, execution_data!(value), None))
    }
}

impl TryFrom<hi::Hiwsd5> for InstrumentData {
    type Error = Error;
    fn try_from(value: hi::Hiwsd5) -> Result<Self, Error> {
        let priips = PriipsData {
            relevant: value.kennzeichen_priiprelevantes_wertpapier,
            identifier: value.priipsidentifikation,
            document_links: value.link_kid_wai,
            document_version: value.versionsnummer_link_kid_wai,
            notice: value.hinweistext_link_kid_wai,
        };
        Ok(instrument_data!(
            value,
            execution_data!(value),
            Some(priips)
        ))
    }
}

/// Requires an unpaged response with the matching payload version.
fn one<R: SegmentPayload>(response: &ResponseSegments) -> Result<R, Error> {
    if response.codes.iter().any(|c| c.message.code() == "3040") {
        return Err(Error::Protocol(
            "unexpected continuation in instrument details",
        ));
    }
    let [row] = records::<R>(response)?
        .try_into()
        .map_err(|_| Error::Protocol("expected one instrument details record"))?;
    Ok(row)
}

/// Applies the bank's mandatory custody account flag before sending the job.
fn check_depot(required: bool, depot: &Option<NationalAccount>) -> Result<(), Error> {
    if required && depot.is_none() {
        Err(Error::Unsupported("bank requires a custody account"))
    } else {
        Ok(())
    }
}

impl<T: Transport> Client<T> {
    /// Retrieves master data for one security. An order-specific inquiry
    /// requires the bank to support a trade side; it never places the order.
    pub fn instrument_data(
        &mut self,
        depot: Option<&AccountId>,
        reference: &InstrumentReference,
        side: Option<OrderSide>,
    ) -> Operation<impl Future<Output = Result<InstrumentData, Error>>> {
        self.steps.clone().run(async move {
            reference.validate()?;
            let supported: &[u16] = if side.is_some() { &[5] } else { &[3, 4, 5] };
            let (version, depot) = depot_job(self, depot, "HKWSD", "HIWSDS", supported)?;
            let p = self
                .capabilities()
                .parameter("HIWSDS", version)
                .ok_or(Error::Unsupported("missing master data parameters"))?;
            let wertpapierreferenz = reference.wire();
            let row: InstrumentData = match version {
                3 => {
                    check_depot(
                        p.decode_as::<hi::Hiwsds3>()
                            .map_err(Error::Decode)?
                            .parameter_wertpapierstammdaten
                            .depot_erforderlich,
                        &depot,
                    )?;
                    let result = self
                        .exchange(hk::Hkwsd3 {
                            depot,
                            wertpapierreferenz,
                        })
                        .await?;
                    one::<hi::Hiwsd3>(&result)?.try_into()?
                }
                4 => {
                    check_depot(
                        p.decode_as::<hi::Hiwsds4>()
                            .map_err(Error::Decode)?
                            .parameter_wertpapierstammdaten
                            .depot_erforderlich,
                        &depot,
                    )?;
                    let result = self
                        .exchange(hk::Hkwsd4 {
                            depot,
                            wertpapierreferenz,
                        })
                        .await?;
                    one::<hi::Hiwsd4>(&result)?.try_into()?
                }
                5 => {
                    check_depot(
                        p.decode_as::<hi::Hiwsds5>()
                            .map_err(Error::Decode)?
                            .parameter_wertpapierstammdaten
                            .depot_erforderlich,
                        &depot,
                    )?;
                    let result = self
                        .exchange(hk::Hkwsd5 {
                            depot,
                            kennzeichen_kauf_verkauf_tausch: side.map(|s| s.code().into()),
                            wertpapierreferenz,
                        })
                        .await?;
                    one::<hi::Hiwsd5>(&result)?.try_into()?
                }
                _ => return Err(Error::Unsupported("unsupported instrument data version")),
            };
            if &row.reference != reference {
                return Err(Error::Protocol("unexpected instrument reference"));
            }
            Ok(row)
        })
    }

    /// Retrieves the bank's research for one security. Returns `None` when
    /// the bank explicitly reports that no information is available.
    pub fn instrument_info(
        &mut self,
        depot: Option<&AccountId>,
        reference: &InstrumentReference,
    ) -> Operation<impl Future<Output = Result<Option<InstrumentInfo>, Error>>> {
        self.steps.clone().run(async move {
            reference.validate()?;
            let (version, depot) = depot_job(self, depot, "HKWPI", "HIWPIS", &[3])?;
            let p = self
                .capabilities()
                .parameter("HIWPIS", version)
                .ok_or(Error::Unsupported(
                    "missing instrument information parameters",
                ))?
                .decode_as::<hi::Hiwpis3>()
                .map_err(Error::Decode)?;
            check_depot(p.depot_erforderlich, &depot)?;
            let result = self
                .exchange(hk::Hkwpi3 {
                    depot,
                    wertpapierreferenz: reference.wire(),
                })
                .await?;
            info_reply(&result, reference)
        })
    }
}

/// Checks availability, cardinality and the echoed research identifier.
fn info_reply(
    result: &ResponseSegments,
    reference: &InstrumentReference,
) -> Result<Option<InstrumentInfo>, Error> {
    if has_no_entries(result)
        && result.data.is_empty()
        && !result.codes.iter().any(|c| c.message.code() == "3040")
    {
        return Ok(None);
    }
    let row: InstrumentInfo = one::<hi::Hiwpi3>(result)?.try_into()?;
    if &row.reference != reference {
        return Err(Error::Protocol("unexpected instrument reference"));
    }
    Ok(Some(row))
}

#[cfg(test)]
mod tests {
    use super::{InstrumentClass, InstrumentData, info_reply, one};
    use crate::{
        client::investments::InstrumentReference,
        dialog::request::{ResponseCode, ResponseSegments},
        parse_message,
        segments::hi::{Hiwsd3, Hiwsd4, Hiwsd5},
    };

    /// Constructs a master data reply with equity terms at the version's offset.
    fn master(version: u16) -> ResponseSegments {
        let mut fields = vec!["2:ABC123", "Example", "1", "1"];
        let equity_offset = if version == 3 { 13 } else { 18 };
        fields.resize(equity_offset, "");
        if version >= 4 {
            fields[8] = "XETR";
        }
        fields.push("XETR:10,");
        if version == 5 {
            fields.extend(["", "", "", "J", "key42", "document", "2", "notice"]);
        }
        ResponseSegments {
            data: parse_message(format!("HIWSD:4:{version}:3+{}'", fields.join("+")).as_bytes())
                .expect("master data fixture"),
            codes: vec![],
        }
    }

    /// Normalizes historical layouts without inventing modern fields.
    #[test]
    fn master_data_versions() {
        for version in 3..=5 {
            let response = master(version);
            let data: InstrumentData = match version {
                3 => one::<Hiwsd3>(&response).expect("v3").try_into(),
                4 => one::<Hiwsd4>(&response).expect("v4").try_into(),
                _ => one::<Hiwsd5>(&response).expect("v5").try_into(),
            }
            .expect("equity details");
            let InstrumentClass::Equity(equity) = data.class else {
                panic!("expected equity terms")
            };
            assert_eq!(equity.home_exchange.as_deref(), Some("XETR"));
            assert_eq!(
                data.execution.and_then(|e| e.best_exchange).as_deref(),
                (version >= 4).then_some("XETR")
            );
            assert_eq!(
                data.priips.and_then(|p| p.identifier).as_deref(),
                (version == 5).then_some("key42")
            );
        }
        assert!(one::<Hiwsd4>(&master(3)).is_err());
    }

    /// Distinguishes absent research from malformed or misattributed replies.
    #[test]
    fn research_correlation_and_availability() {
        let reference = InstrumentReference::Wkn("ABC123".into());
        let mut result = ResponseSegments {
            codes: vec![],
            data: parse_message(b"HIWPI:4:3:3+2:ABC123++Research+PNG+@3@\x00'\xff'")
                .expect("binary illustration"),
        };
        let info = info_reply(&result, &reference)
            .expect("research reply")
            .expect("available");
        assert_eq!(info.graphic.as_deref(), Some(b"\x00'\xff".as_slice()));
        assert_eq!(info.text.as_deref(), Some("Research"));
        assert!(info_reply(&result, &InstrumentReference::Wkn("ABC124".into())).is_err());
        result
            .codes
            .push(ResponseCode::new("3010".into(), String::new()));
        assert!(info_reply(&result, &reference).is_err());
        result.data.clear();
        assert!(
            info_reply(&result, &reference)
                .expect("no research")
                .is_none()
        );
        result.codes.clear();
        assert!(info_reply(&result, &reference).is_err());
    }
}
