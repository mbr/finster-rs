//! Account and contact groups for `HIKIF:4` through `HIKIF:7`.

use crate::{
    business::{
        Error,
        sal::{Amount, International, National},
    },
    wire::writer::WireText,
};

/// Validates the width and `an` repertoire before expanding omitted positions.
fn fields<const N: usize>(parts: &[String], widths: [usize; N]) -> Result<[&str; N], Error> {
    if parts.len() > N {
        return Err(Error::Invalid("too many KIF group fields"));
    }
    let mut fields = [""; N];
    for ((slot, value), max) in fields.iter_mut().zip(parts).zip(widths) {
        if value.trim_matches(' ') != value
            || value.chars().count() > max
            || WireText::an(value).is_err()
        {
            return Err(Error::Invalid("invalid KIF text field"));
        }
        *slot = value;
    }
    Ok(fields)
}

/// Omits trailing empty fields but preserves interior placeholders.
fn shorten(mut fields: Vec<String>) -> Vec<String> {
    while fields.last().is_some_and(String::is_empty) {
        fields.pop();
    }
    fields
}

/// Converts an unoccupied position to an absent value.
fn optional(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

/// Identifies an account by international or national details, or both.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    /// Paired IBAN and BIC.
    pub international: Option<International>,
    /// Domestic account and institution identifiers.
    pub national: Option<National>,
}

impl Account {
    /// Decodes a `kti` group (GV B.3.2), including its flattened `kik`.
    pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
        let [iban, bic, number, subaccount, country, bank] =
            fields(parts, [34, 11, 30, 30, 3, 30])?;
        let international = match (iban, bic) {
            ("", "") => None,
            ("", _) | (_, "") => return Err(Error::Invalid("incomplete international account")),
            _ => Some(International {
                iban: iban.into(),
                bic: bic.into(),
            }),
        };
        let national = if [number, subaccount, country, bank]
            .iter()
            .all(|s| s.is_empty())
        {
            if international.is_none() {
                return Err(Error::Invalid("empty KIF account"));
            }
            None
        } else {
            // A present nested KIK cannot be shortened (Formals H.1.2).
            if parts.len() != 6
                || number.is_empty()
                || !crate::business::institution::valid(country, bank)
            {
                return Err(Error::Invalid("invalid KIF national account"));
            }
            Some(National {
                number: number.into(),
                subaccount: optional(subaccount),
                country: country.into(),
                bank: optional(bank),
            })
        };
        Ok(Self {
            international,
            national,
        })
    }

    /// Encodes the flattened `kti` positions without wire escaping.
    pub(super) fn encode(&self) -> Vec<String> {
        let mut parts = self
            .international
            .as_ref()
            .map(|i| [i.iban.clone(), i.bic.clone()])
            .unwrap_or_default()
            .to_vec();
        if let Some(n) = &self.national {
            parts.extend([
                n.number.clone(),
                n.subaccount.clone().unwrap_or_default(),
                n.country.clone(),
                n.bank.clone().unwrap_or_default(),
            ]);
        }
        parts
    }
}

/// Postal address and contact channels (`addr`, GV B.5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Address {
    /// First name line.
    pub name1: String,
    /// Additional name line.
    pub name2: Option<String>,
    /// Street address or post office box.
    pub street: String,
    /// Postal code, retaining leading zeros.
    pub postal_code: String,
    /// Locality.
    pub city: String,
    /// Numeric country code.
    pub country: Option<String>,
    /// Telephone number.
    pub phone: Option<String>,
    /// Fax number.
    pub fax: Option<String>,
    /// Email address.
    pub email: Option<String>,
}

impl Address {
    /// Decodes an `addr` group.
    pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
        let [
            name1,
            name2,
            street,
            postal_code,
            city,
            country,
            phone,
            fax,
            email,
        ] = fields(parts, [35, 35, 35, 10, 35, 3, 35, 35, 35])?;
        if [name1, street, postal_code, city].contains(&"") {
            return Err(Error::Invalid("missing KIF address field"));
        }
        if !country.is_empty()
            && !(country.len() == 3 && country.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(Error::Invalid("invalid KIF address country"));
        }
        Ok(Self {
            name1: name1.into(),
            name2: optional(name2),
            street: street.into(),
            postal_code: postal_code.into(),
            city: city.into(),
            country: optional(country),
            phone: optional(phone),
            fax: optional(fax),
            email: optional(email),
        })
    }

    /// Encodes the address in dictionary order.
    pub(super) fn encode(&self) -> Vec<String> {
        shorten(vec![
            self.name1.clone(),
            self.name2.clone().unwrap_or_default(),
            self.street.clone(),
            self.postal_code.clone(),
            self.city.clone(),
            self.country.clone().unwrap_or_default(),
            self.phone.clone().unwrap_or_default(),
            self.fax.clone().unwrap_or_default(),
            self.email.clone().unwrap_or_default(),
        ])
    }
}

/// Informational account authorization (`Verfuegungsberechtigte` version 2).
///
/// The group table restricts authority to 0 through 3 even though the
/// standalone authority element also defines code 4.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorizedPerson {
    /// First name line.
    pub name1: String,
    /// Additional name line.
    pub name2: Option<String>,
    /// Holder, agent, or creditor code.
    pub role: Option<u8>,
    /// Read-only, sole, or joint authority code.
    pub authority: Option<u8>,
    /// Optional monetary limit and its currency.
    pub amount: Option<Amount>,
    /// Institution-assigned risk classification.
    pub risk_class: Option<String>,
}

impl AuthorizedPerson {
    /// Decodes the v2 authorization group, including its optional nested `btg`.
    pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
        let [name1, name2, role, authority, value, currency, risk] =
            fields(parts, [35, 35, 1, 1, 15, 3, 2])?;
        if name1.is_empty()
            || !matches!(role, "" | "1" | "2" | "3")
            || !matches!(authority, "" | "0" | "1" | "2" | "3")
        {
            return Err(Error::Invalid("invalid KIF authorized person"));
        }
        let amount = match (value, currency) {
            ("", "") => None,
            (_, c) if c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase()) => Some(Amount {
                value: value.parse()?,
                currency: c.into(),
            }),
            _ => return Err(Error::Invalid("invalid KIF authorization amount")),
        };
        Ok(Self {
            name1: name1.into(),
            name2: optional(name2),
            role: role.parse().ok(),
            authority: authority.parse().ok(),
            amount,
            risk_class: optional(risk),
        })
    }

    /// Encodes the authorization group using both positions of the nested amount.
    pub(super) fn encode(&self) -> Vec<String> {
        let [value, currency] = self
            .amount
            .as_ref()
            .map(|a| [a.value.to_string(), a.currency.clone()])
            .unwrap_or_default();
        shorten(vec![
            self.name1.clone(),
            self.name2.clone().unwrap_or_default(),
            self.role.map(|v| v.to_string()).unwrap_or_default(),
            self.authority.map(|v| v.to_string()).unwrap_or_default(),
            value,
            currency,
            self.risk_class.clone().unwrap_or_default(),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::{Account, Address, AuthorizedPerson};

    /// Splits fixture text into already unescaped components.
    fn parts(s: &str) -> Vec<String> {
        s.split(':').map(str::to_owned).collect()
    }

    #[test]
    fn accounts_require_complete_identifier_sets() {
        for valid in [
            "DE123:BIC",
            "::01::280:12345678",
            "DE123:BIC:012345678901:S:056:",
        ] {
            let group = parts(valid);
            assert_eq!(Account::decode(&group).expect("valid KTI").encode(), group);
        }
        for invalid in [
            "",
            "DE123",
            ":BIC",
            ":::S:280:12345678",
            "::01::280:",
            "::012345678901::056",
        ] {
            assert!(Account::decode(&parts(invalid)).is_err());
        }
    }

    #[test]
    fn address_keeps_omissions_before_contact_channels() {
        let group = parts("Name::Box 1:00123:City::::me@example.test");
        assert_eq!(
            Address::decode(&group).expect("valid address").encode(),
            group
        );
        assert!(Address::decode(&parts("Name:::00123:City")).is_err());
    }

    #[test]
    fn person_limit_occupies_two_positions_even_when_absent() {
        for valid in ["Holder::1:0:1,23:EUR:R1", "Holder::::::R1"] {
            let group = parts(valid);
            assert_eq!(
                AuthorizedPerson::decode(&group)
                    .expect("valid person")
                    .encode(),
                group
            );
        }
        for invalid in [
            "Holder:::4",
            "Holder::::1,",
            "Holder:::::EUR",
            "Holder::::1,00:EUR",
        ] {
            assert!(AuthorizedPerson::decode(&parts(invalid)).is_err());
        }
    }
}
