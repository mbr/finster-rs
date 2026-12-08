//! Interest schedules in `HIKIF` versions 5 through 7 (GV data dictionary).
//! Formals H.1 requires nested groups to keep every slot, even trailing ones.

use std::{fmt, str::FromStr};

use crate::business::{Error, value::Value};

/// Describes how the bank applies a rate schedule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateSchedule {
    /// A single rate (`Einzelzins`).
    Single,
    /// A graduated rate (`Staffelzins`).
    Graduated,
    /// A stepped rate (`Stufenzins`).
    Stepped,
}

impl FromStr for RateSchedule {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        match s {
            "1" => Ok(Self::Single),
            "2" => Ok(Self::Graduated),
            "3" => Ok(Self::Stepped),
            _ => Err(Error::Invalid("invalid interest schedule code")),
        }
    }
}

impl fmt::Display for RateSchedule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Single => "1",
            Self::Graduated => "2",
            Self::Stepped => "3",
        })
    }
}

/// Identifies the kind of credit interest reported by the bank.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CreditInterestKind {
    /// Interest on a credit balance.
    Credit,
    /// Bonus interest.
    Bonus,
}

impl FromStr for CreditInterestKind {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        match s {
            "1" => Ok(Self::Credit),
            "2" => Ok(Self::Bonus),
            _ => Err(Error::Invalid("invalid credit interest code")),
        }
    }
}

impl fmt::Display for CreditInterestKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Credit => "1",
            Self::Bonus => "2",
        })
    }
}

/// Parses a populated component, treating an empty slot as absent.
fn optional<T: FromStr<Err = Error>>(s: &str) -> Result<Option<T>, Error> {
    (!s.is_empty()).then(|| s.parse()).transpose()
}

/// Reads an independently optional three-letter `cur` field.
fn currency(s: &str) -> Result<Option<String>, Error> {
    if s.is_empty() {
        Ok(None)
    } else if s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) {
        Ok(Some(s.to_owned()))
    } else {
        Err(Error::Invalid("invalid interest currency"))
    }
}

/// Keeps the slot of an absent component.
fn slot<T: fmt::Display>(value: &Option<T>) -> String {
    value.as_ref().map(ToString::to_string).unwrap_or_default()
}

/// Reports the bank's overdraft terms at a credit limit.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OverdraftRate {
    /// Rate schedule classification.
    pub schedule: Option<RateSchedule>,
    /// Limit to which the rates apply.
    pub credit_limit: Option<Value>,
    /// Currency of the limit.
    pub currency: Option<String>,
    /// Combined debit and excess overdraft rate.
    pub total_rate: Option<Value>,
    /// Debit rate component (`Sollueberziehungszins`).
    pub debit_rate: Option<Value>,
    /// Excess overdraft rate component.
    pub overdraft_rate: Option<Value>,
}

impl OverdraftRate {
    /// Decodes one full nested overdraft group.
    fn decode(parts: &[String]) -> Result<Self, Error> {
        let [schedule, limit, cur, total, debit, overdraft] = parts else {
            return Err(Error::Invalid("invalid overdraft row width"));
        };
        Ok(Self {
            schedule: optional(schedule)?,
            credit_limit: optional(limit)?,
            currency: currency(cur)?,
            total_rate: optional(total)?,
            debit_rate: optional(debit)?,
            overdraft_rate: optional(overdraft)?,
        })
    }

    /// Encodes the nested group without shortening it.
    fn encode(&self) -> Vec<String> {
        vec![
            slot(&self.schedule),
            slot(&self.credit_limit),
            slot(&self.currency),
            slot(&self.total_rate),
            slot(&self.debit_rate),
            slot(&self.overdraft_rate),
        ]
    }
}

/// Reports credit or bonus interest starting at a threshold.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BonusInterestRate {
    /// Credit or bonus interest classification.
    pub kind: Option<CreditInterestKind>,
    /// Rate schedule classification.
    pub schedule: Option<RateSchedule>,
    /// Lower bound for application of the rate.
    pub threshold: Option<Value>,
    /// Currency of the threshold.
    pub currency: Option<String>,
    /// Interest paid on the balance.
    pub rate: Option<Value>,
}

impl BonusInterestRate {
    /// Decodes one full nested credit or bonus interest group.
    fn decode(parts: &[String]) -> Result<Self, Error> {
        let [kind, schedule, threshold, cur, rate] = parts else {
            return Err(Error::Invalid("invalid bonus interest row width"));
        };
        Ok(Self {
            kind: optional(kind)?,
            schedule: optional(schedule)?,
            threshold: optional(threshold)?,
            currency: currency(cur)?,
            rate: optional(rate)?,
        })
    }

    /// Encodes the nested group without shortening it.
    fn encode(&self) -> Vec<String> {
        vec![
            slot(&self.kind),
            slot(&self.schedule),
            slot(&self.threshold),
            slot(&self.currency),
            slot(&self.rate),
        ]
    }
}

/// Reports the debit interest applicable to a credit line.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DebitInterestRate {
    /// Rate schedule classification.
    pub schedule: Option<RateSchedule>,
    /// Credit line to which this rate applies.
    pub credit_limit: Option<Value>,
    /// Currency of the credit line.
    pub currency: Option<String>,
    /// Debit rate charged on the credit line.
    pub rate: Option<Value>,
}

impl DebitInterestRate {
    /// Decodes one full nested debit interest group.
    fn decode(parts: &[String]) -> Result<Self, Error> {
        let [schedule, limit, cur, rate] = parts else {
            return Err(Error::Invalid("invalid debit interest row width"));
        };
        Ok(Self {
            schedule: optional(schedule)?,
            credit_limit: optional(limit)?,
            currency: currency(cur)?,
            rate: optional(rate)?,
        })
    }

    /// Encodes the nested group without shortening it.
    fn encode(&self) -> Vec<String> {
        vec![
            slot(&self.schedule),
            slot(&self.credit_limit),
            slot(&self.currency),
            slot(&self.rate),
        ]
    }
}

/// Defines a group containing unbounded repetitions of one nested DEG.
macro_rules! rate_list {
    ($doc:literal, $name:ident, $row:ident, $width:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Default, Eq, PartialEq)]
        pub struct $name {
            /// Rate entries in wire order.
            pub entries: Vec<$row>,
        }

        impl $name {
            /// Decodes the sequence, rejecting empty or partial nested groups.
            pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
                Ok(Self {
                    entries: parts
                        .chunks($width)
                        .map(|row| {
                            if row.iter().all(String::is_empty) {
                                return Err(Error::Invalid("empty repeated interest row"));
                            }
                            $row::decode(row)
                        })
                        .collect::<Result<_, _>>()?,
                })
            }

            /// Encodes entries consecutively, preserving empty component slots.
            pub(super) fn encode(&self) -> Vec<String> {
                self.entries.iter().flat_map($row::encode).collect()
            }
        }
    };
}

rate_list!(
    "Overdraft group in `HIKIF:5` (`Ueberziehung`).",
    OverdraftV5,
    OverdraftRate,
    6
);
rate_list!(
    "Overdraft list in `HIKIF:6/7` (`Aufstellung Ueberziehungen`).",
    OverdraftList,
    OverdraftRate,
    6
);
rate_list!(
    "Credit and bonus interest list in `HIKIF:6/7`.",
    BonusInterestList,
    BonusInterestRate,
    5
);
rate_list!(
    "Debit interest list in `HIKIF:5/6/7`.",
    DebitInterestList,
    DebitInterestRate,
    4
);

#[cfg(test)]
mod tests {
    use super::{
        BonusInterestList, CreditInterestKind, DebitInterestList, OverdraftList, OverdraftV5,
        RateSchedule,
    };

    #[test]
    fn repeated_overdraft_rows_keep_their_empty_slots() {
        let parts = ["3", "", "EUR", "", "4,5", "", "", "250,", "", "", "", "1,"].map(String::from);
        let group = OverdraftList::decode(&parts).expect("valid overdraft schedule");
        assert_eq!(group.entries[0].schedule, Some(RateSchedule::Stepped));
        assert_eq!(
            group.entries[1].credit_limit,
            Some("250,".parse().expect("valid limit"))
        );
        assert_eq!(group.encode(), parts);
        assert_eq!(
            OverdraftV5::decode(&parts)
                .expect("same nested layout")
                .encode(),
            parts
        );
        assert!(OverdraftList::decode(&parts[..11]).is_err());
    }

    #[test]
    fn unbounded_repeat_distinguishes_no_rows_from_an_empty_row() {
        assert!(
            DebitInterestList::decode(&[])
                .expect("zero rows")
                .entries
                .is_empty()
        );
        let parts = ["1", "", "", "", "", "", "", ""].map(String::from);
        assert!(DebitInterestList::decode(&parts).is_err());
    }

    #[test]
    fn credit_and_debit_layouts_validate_their_own_fields() {
        let mut bonus = ["2", "1", "3000,", "EUR", "1,25"].map(String::from);
        let group = BonusInterestList::decode(&bonus).expect("valid bonus rate");
        assert_eq!(group.entries[0].kind, Some(CreditInterestKind::Bonus));
        assert_eq!(group.encode(), bonus);
        bonus[0] = "3".into();
        assert!(BonusInterestList::decode(&bonus).is_err());
        let mut debit = ["", "", "EUR", "2,"].map(String::from);
        assert_eq!(
            DebitInterestList::decode(&debit)
                .expect("valid debit rate")
                .encode(),
            debit
        );
        debit[2] = "eur".into();
        assert!(DebitInterestList::decode(&debit).is_err());
        debit[2].clear();
        debit[3] = "2.5".into();
        assert!(DebitInterestList::decode(&debit).is_err());
    }
}
