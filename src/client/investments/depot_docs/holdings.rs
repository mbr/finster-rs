//! Interprets MT 535 financial instrument and sub-balance sequences (profile C.4).

use super::{
    Instrument, ParseError, Sequence, SignedMoney, StatementTime, decimal, instrument, money,
    timestamp,
};
use crate::field::{Amount, CurrencyCode, Decimal};

/// Basis on which the instrument balance is expressed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuantityKind {
    /// Number of securities.
    Units,
    /// Face value in the instrument's denomination.
    Nominal,
}

/// Signed security balance, retaining the distinction between units and face value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quantity {
    /// How to interpret the magnitude.
    pub kind: QuantityKind,
    /// Whether this is a short or debit balance.
    pub negative: bool,
    /// Absolute magnitude.
    pub value: Decimal,
}

/// A custody or availability subdivision of a position.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubBalance {
    /// Balance qualifier, e.g. `TAVI` or `BLOK`.
    pub qualifier: String,
    /// Whether the securities are available for sale.
    pub available: bool,
    /// Signed balance of this subdivision.
    pub quantity: Quantity,
    /// Country of safekeeping.
    pub country: Option<String>,
    /// Bank details from `70C`, retaining logical lines.
    pub details: Option<String>,
}

/// Price reported for one unit or as a percentage of face value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Price {
    /// Currency-denominated price.
    Actual(Amount),
    /// Percentage of face value.
    Percent(Decimal),
}

/// A market or indicative price.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quote {
    /// Whether the price is indicative rather than a market price.
    pub indicative: bool,
    /// Value as quoted.
    pub price: Price,
}

/// Conversion rate between the reported valuation currencies.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExchangeRate {
    /// First currency in the quoted pair.
    pub first: CurrencyCode,
    /// Second currency in the quoted pair.
    pub second: CurrencyCode,
    /// Reported rate, without inversion or rounding.
    pub rate: Decimal,
}

/// An instrument position and its component balances, in statement order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Position {
    /// Security identification and description.
    pub instrument: Instrument,
    /// Aggregate balance of the position.
    pub aggregate: Quantity,
    /// Individual balances that make up the aggregate.
    pub sub_balances: Vec<SubBalance>,
    /// Market or indicative quote.
    pub quote: Option<Quote>,
    /// Price source code and optional market identifier.
    pub price_source: Option<String>,
    /// Observation date and optional time of the quote.
    pub price_time: Option<StatementTime>,
    /// Number of days of accrued interest.
    pub accrued_days: Option<i16>,
    /// Position values in statement and optionally instrument currency.
    pub values: Vec<SignedMoney>,
    /// Accrued interest in statement and optionally instrument currency.
    pub accrued_interest: Vec<SignedMoney>,
    /// Conversion rate for the valuations.
    pub exchange_rate: Option<ExchangeRate>,
    /// Supplementary bank details from `70E`, retaining logical lines.
    pub details: Option<String>,
}

/// Splits the qualifier from a SWIFT field's payload.
fn qualified(value: &str) -> Result<(&str, &str), ParseError> {
    value
        .strip_prefix(':')
        .and_then(|v| v.split_once("//"))
        .ok_or(ParseError::Invalid("expected qualified holdings field"))
}

/// Extracts a field with a particular qualifier.
fn payload<'a>(value: &'a str, expected: &str) -> Result<&'a str, ParseError> {
    let (qualifier, data) = qualified(value)?;
    if qualifier != expected || data.is_empty() {
        return Err(ParseError::Invalid(
            "invalid holdings field qualifier or empty value",
        ));
    }
    Ok(data)
}

/// Converts the unit discriminator and signed decimal of a balance.
fn quantity(kind: &str, value: &str) -> Result<Quantity, ParseError> {
    let kind = match kind {
        "UNIT" => QuantityKind::Units,
        "FAMT" => QuantityKind::Nominal,
        _ => return Err(ParseError::Invalid("unknown holdings quantity kind")),
    };
    Ok(Quantity {
        kind,
        negative: value.starts_with('N'),
        value: decimal(value.strip_prefix('N').unwrap_or(value))?,
    })
}

/// Finds an optional singleton while rejecting ambiguous duplicate fields.
fn optional<'a>(
    seq: &'a Sequence,
    tags: &[&str],
) -> Result<Option<(&'a str, &'a str)>, ParseError> {
    let mut fields = seq.fields.iter().filter(|f| tags.contains(&f.tag.as_str()));
    let field = fields.next();
    if fields.next().is_some() {
        return Err(ParseError::Invalid("duplicate singleton holdings field"));
    }
    Ok(field.map(|f| (f.tag.as_str(), f.value.as_str())))
}

/// Reads optional qualified text without flattening its continuation lines.
fn text(seq: &Sequence, tag: &str, qualifier: &str) -> Result<Option<String>, ParseError> {
    optional(seq, &[tag])?
        .map(|(_, v)| payload(v, qualifier).map(str::to_owned))
        .transpose()
}

/// Reads a narrative, retaining up to four lines from the bank.
fn narrative(seq: &Sequence, tag: &str, qualifier: &str) -> Result<Option<String>, ParseError> {
    let value = text(seq, tag, qualifier)?;
    if value.as_ref().is_some_and(|s| {
        s.split('\n').count() > 4 || s.split('\n').any(|line| line.chars().count() > 35)
    }) {
        return Err(ParseError::Invalid("oversized holdings narrative"));
    }
    Ok(value)
}

/// Validates the price source while retaining the bank's optional market text.
fn price_source(seq: &Sequence) -> Result<Option<String>, ParseError> {
    let value = text(seq, "94B", "PRIC")?;
    if let Some(s) = &value {
        let (source, market) = s
            .split_once('/')
            .map_or((s.as_str(), None), |(s, m)| (s, Some(m)));
        if !matches!(source, "LMAR" | "THEO" | "VEND")
            || market.is_some_and(|m| m.is_empty() || m.contains('\n') || m.chars().count() > 30)
        {
            return Err(ParseError::Invalid("invalid holdings price source"));
        }
    }
    Ok(value)
}

/// Interprets a component balance without consulting the enclosing position.
fn sub_balance(seq: &Sequence) -> Result<SubBalance, ParseError> {
    if seq.name != "SUBBAL" || !seq.children.is_empty() {
        return Err(ParseError::Invalid("expected leaf SUBBAL sequence"));
    }
    if seq
        .fields
        .iter()
        .any(|f| !matches!(f.tag.as_str(), "93C" | "94C" | "70C"))
    {
        return Err(ParseError::Invalid("unsupported sub-balance field"));
    }
    let (qualifier, data) = qualified(seq.one("93C")?)?;
    if !matches!(
        qualifier,
        "BLOK"
            | "BORR"
            | "COLI"
            | "COLO"
            | "LOAN"
            | "NOMI"
            | "PECA"
            | "PEND"
            | "PENR"
            | "REGO"
            | "RSTR"
            | "SPOS"
            | "TAVI"
            | "TRAN"
    ) {
        return Err(ParseError::Invalid("unknown sub-balance qualifier"));
    }
    let mut parts = data.split('/');
    let (Some(kind), Some(availability), Some(value), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(ParseError::Invalid("invalid 93C sub-balance"));
    };
    let available = match availability {
        "AVAI" => true,
        "NAVL" => false,
        _ => return Err(ParseError::Invalid("invalid sub-balance availability")),
    };
    let country = text(seq, "94C", "SAFE")?;
    if country
        .as_ref()
        .is_some_and(|s| s.len() != 2 || !s.bytes().all(|b| b.is_ascii_uppercase()))
    {
        return Err(ParseError::Invalid("invalid custody country"));
    }
    Ok(SubBalance {
        qualifier: qualifier.to_owned(),
        available,
        quantity: quantity(kind, value)?,
        country,
        details: narrative(seq, "70C", "SUBB")?,
    })
}

/// Interprets the qualifier and price basis together with the SWIFT field option.
fn quote(tag: &str, data: &str) -> Result<Quote, ParseError> {
    let (q, data) = qualified(data)?;
    let indicative = match q {
        "MRKT" => false,
        "INDC" => true,
        _ => return Err(ParseError::Invalid("unknown price qualifier")),
    };
    let price = match (tag, data.split_once('/')) {
        ("90A", Some(("PRCT", v))) => Price::Percent(decimal(v)?),
        ("90B", Some(("ACTU", v))) => {
            let (currency, magnitude) = v
                .split_at_checked(3)
                .ok_or(ParseError::Invalid("invalid price currency"))?;
            Price::Actual(Amount {
                currency: currency
                    .parse()
                    .map_err(|_| ParseError::Invalid("invalid price currency"))?,
                value: decimal(magnitude)?,
            })
        }
        _ => return Err(ParseError::Invalid("invalid holdings price basis")),
    };
    Ok(Quote { indicative, price })
}

/// Reads both currencies and the exact rate of a conversion.
fn exchange_rate(data: &str) -> Result<ExchangeRate, ParseError> {
    let mut parts = payload(data, "EXCH")?.split('/');
    let (Some(a), Some(b), Some(rate), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(ParseError::Invalid("invalid holdings exchange rate"));
    };
    Ok(ExchangeRate {
        first: a
            .parse()
            .map_err(|_| ParseError::Invalid("invalid exchange currency"))?,
        second: b
            .parse()
            .map_err(|_| ParseError::Invalid("invalid exchange currency"))?,
        rate: decimal(rate)?,
    })
}

/// Reads the signed three-digit accrued day count.
fn days(data: &str) -> Result<i16, ParseError> {
    let data = payload(data, "DAAC")?;
    let digits = data.strip_prefix('N').unwrap_or(data);
    if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::Invalid("invalid accrued days"));
    }
    let count: i16 = digits
        .parse()
        .map_err(|_| ParseError::Invalid("invalid accrued days"))?;
    Ok(if data.starts_with('N') { -count } else { count })
}

/// Checks that the component balances represent exactly the aggregate quantity.
fn reconcile(total: &Quantity, balances: &[SubBalance]) -> Result<(), ParseError> {
    let scale = balances
        .iter()
        .map(|b| b.quantity.value.scale())
        .fold(total.value.scale(), u8::max);
    let scaled = |q: &Quantity| {
        let n = i128::from(q.value.coefficient()) * 10i128.pow(u32::from(scale - q.value.scale()));
        if q.negative { -n } else { n }
    };
    if balances.is_empty()
        || balances.iter().any(|b| b.quantity.kind != total.kind)
        || balances.iter().map(|b| scaled(&b.quantity)).sum::<i128>() != scaled(total)
    {
        return Err(ParseError::Invalid("sub-balances do not match aggregate"));
    }
    Ok(())
}

/// Interprets a single MT 535 `FIN` sequence.
pub(super) fn parse(fin: &Sequence) -> Result<Position, ParseError> {
    if fin.fields.iter().any(|f| {
        !matches!(
            f.tag.as_str(),
            "35B" | "90A" | "90B" | "94B" | "98A" | "98C" | "93B" | "99A" | "19A" | "92B" | "70E"
        )
    }) {
        return Err(ParseError::Invalid("unsupported MT535 instrument field"));
    }
    let (kind, magnitude) = payload(fin.one("93B")?, "AGGR")?
        .split_once('/')
        .ok_or(ParseError::Invalid("invalid aggregate balance"))?;
    let aggregate = quantity(kind, magnitude)?;
    let sub_balances: Vec<_> = fin
        .children
        .iter()
        .map(sub_balance)
        .collect::<Result<_, _>>()?;
    reconcile(&aggregate, &sub_balances)?;
    let mut values = Vec::new();
    let mut accrued_interest = Vec::new();
    for field in fin.fields.iter().filter(|f| f.tag == "19A") {
        let (q, v) = qualified(&field.value)?;
        let amounts = match q {
            "HOLD" => &mut values,
            "ACRU" => &mut accrued_interest,
            _ => return Err(ParseError::Invalid("unknown holdings amount qualifier")),
        };
        let amount = money(v)?;
        if amounts.len() >= 2
            || amounts
                .iter()
                .any(|a: &SignedMoney| a.currency == amount.currency)
        {
            return Err(ParseError::Invalid("duplicate holdings valuation"));
        }
        amounts.push(amount);
    }
    Ok(Position {
        instrument: instrument(fin)?,
        aggregate,
        sub_balances,
        quote: optional(fin, &["90A", "90B"])?
            .map(|(tag, v)| quote(tag, v))
            .transpose()?,
        price_source: price_source(fin)?,
        price_time: optional(fin, &["98A", "98C"])?
            .map(|(tag, v)| timestamp(payload(v, "PRIC")?, tag == "98C"))
            .transpose()?,
        accrued_days: optional(fin, &["99A"])?.map(|(_, v)| days(v)).transpose()?,
        values,
        accrued_interest,
        exchange_rate: optional(fin, &["92B"])?
            .map(|(_, v)| exchange_rate(v))
            .transpose()?,
        details: narrative(fin, "70E", "HOLD")?,
    })
}

#[cfg(test)]
mod tests {
    use super::{super::parse_mt535, Price, QuantityKind};

    /// Synthetic month-end inventory of shares and reserve notes.
    const FIXTURE: &str = include_str!("fixtures/holdings.mt535");

    /// Reads both price bases, signed quantities and multiple valuation currencies.
    #[test]
    fn interprets_positions_and_their_component_balances() {
        let page = parse_mt535(FIXTURE.as_bytes()).expect("valid holdings statement");
        let [shares, bonds] = page.records.as_slice() else {
            panic!("expected two positions")
        };
        assert_eq!(shares.instrument.wkn.as_deref(), Some("TST810"));
        assert_eq!(shares.aggregate.kind, QuantityKind::Units);
        assert_eq!(shares.aggregate.value.coefficient(), 48);
        let share_quote = shares.quote.as_ref().expect("share quote");
        assert!(!share_quote.indicative);
        let Price::Actual(amount) = share_quote.price else {
            panic!("expected currency price")
        };
        assert_eq!(amount.currency.as_str(), "EUR");
        assert_eq!(amount.value.to_string(), "12,5");
        let [available, pending] = shares.sub_balances.as_slice() else {
            panic!("expected component balances")
        };
        assert!(available.available);
        assert_eq!(
            available.details.as_deref(),
            Some("Released from escrow\nWinter allotment")
        );
        assert!(!pending.available);
        assert!(pending.quantity.negative);
        assert_eq!(pending.quantity.value.to_string(), "2,75");
        assert_eq!(bonds.aggregate.kind, QuantityKind::Nominal);
        let bond_quote = bonds.quote.as_ref().expect("bond quote");
        assert!(bond_quote.indicative);
        assert_eq!(
            bond_quote.price,
            Price::Percent("98,75".parse().expect("percentage"))
        );
        assert!(
            bonds
                .price_time
                .as_ref()
                .expect("price time")
                .time
                .is_some()
        );
        assert_eq!(bonds.accrued_days, Some(8));
        assert_eq!(bonds.values.len(), 2);
        assert_eq!(bonds.values[0].value.to_string(), "5372,");
        assert_eq!(bonds.values[1].currency.as_str(), "CAD");
        assert_eq!(bonds.accrued_interest.len(), 2);
        assert_eq!(bonds.accrued_interest[1].value.to_string(), "10,");
        let fx = bonds.exchange_rate.as_ref().expect("exchange rate");
        assert_eq!((fx.first.as_str(), fx.second.as_str()), ("CAD", "EUR"));
        assert_eq!(fx.rate.to_string(), "0,68");
    }

    /// Rejects inconsistent component balances and invalid or ambiguous price fields.
    #[test]
    fn rejects_invalid_holdings() {
        for (original, invalid) in [
            ("UNIT/NAVL/N2,75", "UNIT/NAVL/2,75"),
            ("UNIT/NAVL/N2,75", "FAMT/NAVL/N2,75"),
            (":90A::INDC//PRCT/98,75", ":90A::INDC//ACTU/EUR98,75"),
            (
                ":90A::INDC//PRCT/98,75",
                ":90A::INDC//PRCT/98,75\n:90B::MRKT//ACTU/EUR1,",
            ),
            (":93C::BLOK//FAMT/NAVL/1200,", ":93C::BLOK//FAMT/NAVL/x"),
        ] {
            let modified = FIXTURE.replace(original, invalid);
            assert!(
                parse_mt535(modified.as_bytes()).is_err(),
                "accepted {invalid}"
            );
        }
    }
}
