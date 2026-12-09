//! Encodes new orders in the common subset of the basic and extended MT 502.
//!
//! Wire layout: FinTS 4.1 Finanzdatenformate C.1.1 and C.1.2. The GV-specific
//! constraints are from FinTS 3.0 Geschaeftsvorfaelle, chapter C.4. Callers
//! must separately check bank parameters and any offer-specific restrictions.

use jiff::civil::Date;

use crate::field::{Amount, CountryCode, Decimal, NationalAccount};

/// Identifies exactly one security without a free-text description.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Instrument {
    /// International securities identification number.
    Isin(String),
    /// German securities identification number.
    Wkn(String),
}

/// Specifies units or face value, without floating-point rounding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quantity {
    /// Number of securities.
    Units(Decimal),
    /// Nominal amount.
    Nominal(Decimal),
}

/// Selects how the execution price is determined.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TradingSession {
    /// Trade in an auction.
    Auction,
    /// Trade continuously.
    Continuous,
}

/// Carries the details shared by all new order profiles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    /// Security to trade.
    pub instrument: Instrument,
    /// Positive quantity requested.
    pub quantity: Quantity,
    /// Price determination method.
    pub session: TradingSession,
    /// Optional callback telephone number.
    pub phone: Option<String>,
}

/// Selects which side of a trade to place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    /// Acquire securities.
    Buy,
    /// Dispose of securities.
    Sell,
}

/// Specifies an absolute price or a percentage of face value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Price {
    /// Currency-denominated price.
    Amount(Amount),
    /// Percentage quotation.
    Percent(Decimal),
}

/// Selects where to execute a securities order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Venue {
    /// Trade on the exchange with this four-character MIC.
    Exchange(String),
    /// Delegate the choice of home-market venue to the bank.
    Free,
    /// Trade over the counter.
    Otc,
}

/// Associates price blocks with a supported order type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Limit {
    /// Trade at market.
    Market,
    /// Trade at a specified limit.
    Limit(Price),
    /// Trigger a market order at this price.
    Stop(Price),
    /// Trigger a limited order at a stop price.
    StopLimit {
        /// Limit on the execution price.
        limit: Price,
        /// Activation price.
        stop: Price,
    },
}

impl Limit {
    /// Returns the TOOR indicator for comparison with bank parameters.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Market => "MAKT",
            Self::Limit(_) => "LMTO",
            Self::Stop(_) => "STOP",
            Self::StopLimit { .. } => "STLI",
        }
    }
}

/// Specifies how long a securities order remains valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Validity {
    /// Valid on the day of placement.
    Day,
    /// Valid through the end of the month.
    Month,
    /// Valid until canceled.
    UntilCanceled,
    /// Valid through the given calendar date.
    Through(Date),
}

impl Validity {
    /// Returns the TILI indicator for comparison with bank parameters.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Day => "GDAY",
            Self::Month => "GTMO",
            Self::UntilCanceled => "GTCA",
            Self::Through(_) => "GTHD",
        }
    }
}

/// Restricts each segment to the MT 502 fields it can carry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Profile {
    /// Exchange or OTC securities order (`HKWPO`).
    Securities {
        /// Trade direction.
        side: Side,
        /// Execution venue.
        venue: Venue,
        /// Price conditions.
        limit: Limit,
        /// Explicit validity, if requested.
        validity: Option<Validity>,
    },
    /// Fund order (`HKWFO`), in units only.
    Fund {
        /// Trade direction.
        side: Side,
        /// Limit price, only when allowed by the bank.
        limit: Option<Price>,
    },
    /// Fixed-price purchase (`HKFPO`).
    FixedPrice {
        /// Quoted price, absent only for an unpriced offer.
        deal: Option<Price>,
    },
    /// New issue subscription (`HKNEZ`).
    Subscription {
        /// Maximum purchase price, if applicable.
        limit: Option<Price>,
        /// Incentive identifier, only when permitted by the issue.
        incentive: Option<String>,
    },
}

/// Identifies invalid input without including account or order data.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    /// The security identifier has an invalid shape.
    #[error("invalid MT 502 security identifier")]
    Instrument,
    /// The MIC is not a four-character venue code.
    #[error("invalid MT 502 market identifier")]
    Venue,
    /// The account cannot be represented unambiguously as BLZ/number.
    #[error("invalid MT 502 domestic account")]
    Account,
    /// Quantity is zero or incompatible with the profile.
    #[error("invalid MT 502 order quantity")]
    Quantity,
    /// The price is not positive.
    #[error("invalid MT 502 price")]
    Price,
    /// The expiration year is not representable.
    #[error("invalid MT 502 expiration date")]
    Date,
    /// A narrative is not a bounded single-line value.
    #[error("invalid MT 502 narrative")]
    Text,
}

/// Tests the uppercase ASCII code repertoire.
fn code(s: &str, width: usize) -> bool {
    s.len() == width
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Checks the ISO 6166 shape and Luhn digit without allocating expanded text.
fn valid_isin(s: &str) -> bool {
    if !code(s, 12)
        || !s.as_bytes()[..2].iter().all(u8::is_ascii_uppercase)
        || !s.as_bytes()[11].is_ascii_digit()
    {
        return false;
    }
    let mut sum = 0u16;
    let mut double = false;
    let mut digit = |n: u8| {
        let n = if double { n * 2 } else { n };
        sum += u16::from(n / 10 + n % 10);
        double = !double;
    };
    for b in s.bytes().rev() {
        if b.is_ascii_digit() {
            digit(b - b'0');
        } else {
            let n = b - b'A' + 10;
            digit(n % 10);
            digit(n / 10);
        }
    }
    sum.is_multiple_of(10)
}

/// Returns the validated German BLZ and number, retaining leading zeros.
fn account(a: &NationalAccount) -> Result<(&str, &str), Error> {
    if a.bank.country != CountryCode::GERMANY
        || a.subaccount.is_some()
        || a.number.is_empty()
        || a.number.len() > 26
        || !a.number.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return Err(Error::Account);
    }
    a.bank.validate_german_blz().map_err(|_| Error::Account)?;
    Ok((a.bank.code.as_deref().ok_or(Error::Account)?, &a.number))
}

/// Adds a single-line narrative in a conservative ASCII subset.
fn narrative(tags: &mut Vec<String>, tag: &str, value: &str) -> Result<(), Error> {
    if value.trim().is_empty()
        || value.len() > 35
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" /-+().,".contains(&b))
    {
        return Err(Error::Text);
    }
    tags.push(format!("{tag}{value}"));
    Ok(())
}

/// Adds one price sequence with a profile-selected qualifier.
fn price(tags: &mut Vec<String>, qualifier: &str, price: Price) -> Result<(), Error> {
    let tag = match price {
        Price::Amount(a) if a.value.coefficient() != 0 => {
            format!(":90B::{qualifier}//ACTU/{}{}", a.currency, a.value)
        }
        Price::Percent(p) if p.coefficient() != 0 => format!(":90A::{qualifier}//PRCT/{p}"),
        _ => return Err(Error::Price),
    };
    tags.extend([":16R:PRIC".into(), tag, ":16S:PRIC".into()]);
    Ok(())
}

/// Encodes one complete binary DE, including the leading CRLF and final hyphen.
///
/// Accounts must be unqualified domestic accounts: the MT has no subaccount
/// field. Optional bank-specific extensions and report/copy forms are not sent.
pub fn encode(
    order: &Order,
    profile: &Profile,
    depot: &NationalAccount,
    cash: Option<&NationalAccount>,
) -> Result<Vec<u8>, Error> {
    let (blz, number) = account(depot)?;
    let mut tags: Vec<String> = [
        "",
        ":16R:GENL",
        ":20C::SEME//NONREF",
        ":23G:NEWM",
        if matches!(profile, Profile::Subscription { .. }) {
            ":22F::TRTR/ZEKR/SUBS"
        } else {
            ":22F::TRTR//TRAD"
        },
        ":16S:GENL",
        ":16R:ORDRDET",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let (venue, side, limit, validity) = match profile {
        Profile::Securities {
            side,
            venue,
            limit,
            validity,
        } => (venue, *side, *limit, *validity),
        Profile::Fund { side, limit } => (
            &Venue::Otc,
            *side,
            limit.map_or(Limit::Market, Limit::Limit),
            None,
        ),
        Profile::Subscription { limit, .. } | Profile::FixedPrice { deal: limit } => (
            &Venue::Otc,
            Side::Buy,
            limit.map_or(Limit::Market, Limit::Limit),
            None,
        ),
    };
    tags.push(match venue {
        Venue::Otc => ":94B::TRAD//OTCO".into(),
        Venue::Free => ":94B::TRAD/ZEKR/FREE".into(),
        Venue::Exchange(mic) if code(mic, 4) => format!(":94B::TRAD//EXCH/{mic}"),
        Venue::Exchange(_) => return Err(Error::Venue),
    });
    match limit {
        Limit::Market => (),
        Limit::Limit(p) if matches!(profile, Profile::FixedPrice { .. }) => {
            price(&mut tags, "DEAL", p)?
        }
        // C.1 puts the standalone STOP trigger in the first (LIMI) sequence.
        Limit::Limit(p) | Limit::Stop(p) => price(&mut tags, "LIMI", p)?,
        Limit::StopLimit { limit, stop } => {
            price(&mut tags, "LIMI", limit)?;
            price(&mut tags, "STOP", stop)?;
        }
    }
    tags.push(
        match side {
            Side::Buy => ":22H::BUSE//BUYI",
            Side::Sell => ":22H::BUSE//SELL",
        }
        .into(),
    );
    tags.push(
        match order.session {
            TradingSession::Auction => ":22F::TRSE//AUCT",
            TradingSession::Continuous => ":22F::TRSE//CONT",
        }
        .into(),
    );
    tags.push(format!(":22F::TOOR//{}", limit.code()));
    if let Some(v) = validity {
        tags.push(format!(":22F::TILI//{}", v.code()));
    }
    tags.push(":22H::PAYM//APMT".into());
    if let Some(Validity::Through(date)) = validity {
        if date.year() < 1 {
            return Err(Error::Date);
        }
        tags.push(format!(
            ":98A::EXPI//{:04}{:02}{:02}",
            date.year(),
            date.month(),
            date.day()
        ));
    }
    tags.extend([
        ":16R:TRADPRTY".into(),
        format!(":95R::INVE/DEBL/{blz}"),
        format!(":97A::SAFE//{blz}/{number}"),
    ]);
    if let Some(cash) = cash {
        let (blz, n) = account(cash)?;
        tags.push(format!(":97A::CASH//{blz}/{n}"));
    }
    if let Some(phone) = &order.phone {
        narrative(&mut tags, ":70C::PACO//", phone)?;
    }
    if let Profile::Subscription {
        incentive: Some(id),
        ..
    } = profile
    {
        narrative(&mut tags, ":70C::INCE//", id)?;
    }
    tags.push(":16S:TRADPRTY".into());
    let (kind, q) = match order.quantity {
        Quantity::Units(q) => ("UNIT", q),
        Quantity::Nominal(q) if !matches!(profile, Profile::Fund { .. }) => ("FAMT", q),
        _ => return Err(Error::Quantity),
    };
    if q.coefficient() == 0 {
        return Err(Error::Quantity);
    }
    tags.push(format!(":36B::ORDR//{kind}/{q}"));
    tags.push(match &order.instrument {
        Instrument::Isin(s) if valid_isin(s) => format!(":35B:ISIN {s}"),
        Instrument::Wkn(s) if code(s, 6) => format!(":35B:/DE/{s}"),
        _ => return Err(Error::Instrument),
    });
    tags.extend([":16S:ORDRDET".into(), "-".into()]);
    Ok(tags.join("\r\n").into_bytes())
}

#[cfg(test)]
mod tests {
    use super::{
        Error, Instrument, Limit, Order, Price, Profile, Quantity, Side, TradingSession, Validity,
        Venue, encode,
    };
    use crate::field::{Amount, BankId, CountryCode, Decimal, NationalAccount};

    /// Constructs exact decimal test data.
    fn decimal(s: &str) -> Decimal {
        s.parse().expect("decimal fixture")
    }

    /// Constructs a domestic depot with significant leading zeros.
    fn depot() -> NationalAccount {
        NationalAccount {
            bank: BankId {
                country: CountryCode::GERMANY,
                code: Some("01234567".into()),
            },
            number: "0012345".into(),
            subaccount: None,
        }
    }

    /// Creates a market order resembling the example in C.1.1.
    fn order() -> Order {
        Order {
            instrument: Instrument::Isin("DE000BASF111".into()),
            quantity: Quantity::Units(decimal("100,")),
            session: TradingSession::Auction,
            phone: Some("030/1234567".into()),
        }
    }

    #[test]
    fn encodes_a_complete_exchange_order_without_fin_headers() {
        let profile = Profile::Securities {
            side: Side::Buy,
            venue: Venue::Exchange("XFRA".into()),
            limit: Limit::Market,
            validity: None,
        };
        let data = encode(&order(), &profile, &depot(), None).expect("new order");
        let expected = [
            "",
            ":16R:GENL",
            ":20C::SEME//NONREF",
            ":23G:NEWM",
            ":22F::TRTR//TRAD",
            ":16S:GENL",
            ":16R:ORDRDET",
            ":94B::TRAD//EXCH/XFRA",
            ":22H::BUSE//BUYI",
            ":22F::TRSE//AUCT",
            ":22F::TOOR//MAKT",
            ":22H::PAYM//APMT",
            ":16R:TRADPRTY",
            ":95R::INVE/DEBL/01234567",
            ":97A::SAFE//01234567/0012345",
            ":70C::PACO//030/1234567",
            ":16S:TRADPRTY",
            ":36B::ORDR//UNIT/100,",
            ":35B:ISIN DE000BASF111",
            ":16S:ORDRDET",
            "-",
        ]
        .join("\r\n");
        assert_eq!(data, expected.as_bytes());
    }

    #[test]
    fn distinguishes_primary_and_secondary_prices_and_linked_expiry() {
        let profile = Profile::Securities {
            side: Side::Sell,
            venue: Venue::Free,
            limit: Limit::StopLimit {
                limit: Price::Percent(decimal("99,75")),
                stop: Price::Percent(decimal("97,25")),
            },
            validity: Some(Validity::Through("2028-02-29".parse().expect("date"))),
        };
        let order = Order {
            instrument: Instrument::Wkn("123456".into()),
            quantity: Quantity::Nominal(decimal("50000,")),
            session: TradingSession::Continuous,
            phone: None,
        };
        let text = String::from_utf8(
            encode(
                &order,
                &profile,
                &depot(),
                Some(&NationalAccount {
                    number: "987".into(),
                    ..depot()
                }),
            )
            .expect("stop-limit"),
        )
        .expect("ASCII");
        let expected = [
            ":94B::TRAD/ZEKR/FREE",
            ":16R:PRIC",
            ":90A::LIMI//PRCT/99,75",
            ":16S:PRIC",
            ":16R:PRIC",
            ":90A::STOP//PRCT/97,25",
            ":16S:PRIC",
            ":22H::BUSE//SELL",
            ":22F::TRSE//CONT",
            ":22F::TOOR//STLI",
            ":22F::TILI//GTHD",
            ":22H::PAYM//APMT",
            ":98A::EXPI//20280229",
        ]
        .join("\r\n");
        assert!(text.contains(&expected));
        assert!(text.contains(":97A::CASH//01234567/987\r\n:16S:TRADPRTY\r\n:36B::ORDR//FAMT/50000,\r\n:35B:/DE/123456"));
    }

    #[test]
    fn restricts_the_otc_profiles_to_their_own_qualifiers() {
        let price = Price::Amount(Amount {
            value: decimal("52,7"),
            currency: "EUR".parse().expect("currency"),
        });
        for (profile, transaction, direction, qualifier) in [
            (
                Profile::Subscription {
                    limit: Some(price),
                    incentive: Some("bonus1".into()),
                },
                "ZEKR/SUBS",
                "BUYI",
                "LIMI",
            ),
            (
                Profile::FixedPrice { deal: Some(price) },
                "/TRAD",
                "BUYI",
                "DEAL",
            ),
            (
                Profile::Fund {
                    side: Side::Sell,
                    limit: Some(price),
                },
                "/TRAD",
                "SELL",
                "LIMI",
            ),
        ] {
            let text =
                String::from_utf8(encode(&order(), &profile, &depot(), None).expect("OTC order"))
                    .expect("ASCII");
            assert!(text.contains(&format!(":22F::TRTR/{transaction}\r\n")));
            assert!(text.contains(&format!(":94B::TRAD//OTCO\r\n:16R:PRIC\r\n:90B::{qualifier}//ACTU/EUR52,7\r\n:16S:PRIC\r\n:22H::BUSE//{direction}")));
            assert_eq!(text.matches(":22F::TOOR/").count(), 1);
            assert!(text.contains(":22F::TOOR//LMTO"));
            assert!(!text.contains(":22F::TILI/") && !text.contains(":98A:"));
            assert_eq!(
                text.contains(":70C::INCE//bonus1"),
                matches!(profile, Profile::Subscription { .. })
            );
        }
    }

    #[test]
    fn refuses_ambiguous_accounts_injection_and_invalid_quantities() {
        let profile = Profile::Fund {
            side: Side::Buy,
            limit: None,
        };
        let try_order = |o: Order| encode(&o, &profile, &depot(), None);
        assert_eq!(
            try_order(Order {
                instrument: Instrument::Isin("DE000BASF112".into()),
                ..order()
            }),
            Err(Error::Instrument)
        );
        for quantity in [
            Quantity::Nominal(decimal("1,")),
            Quantity::Units(decimal("0,")),
        ] {
            assert_eq!(
                try_order(Order {
                    quantity,
                    ..order()
                }),
                Err(Error::Quantity)
            );
        }
        assert_eq!(
            try_order(Order {
                phone: Some("0\r\n:16S:TRADPRTY".into()),
                ..order()
            }),
            Err(Error::Text)
        );
        assert_eq!(
            try_order(Order {
                instrument: Instrument::Wkn("A\nB123".into()),
                ..order()
            }),
            Err(Error::Instrument)
        );
        for account in [
            NationalAccount {
                subaccount: Some("01".into()),
                ..depot()
            },
            NationalAccount {
                number: "012/345".into(),
                ..depot()
            },
        ] {
            assert_eq!(
                encode(&order(), &profile, &account, None),
                Err(Error::Account)
            );
            assert_eq!(
                encode(&order(), &profile, &depot(), Some(&account)),
                Err(Error::Account)
            );
        }
    }
}
