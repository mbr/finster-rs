//! TAN medium entries in the PIN/TAN data dictionary, versions 1 through 5.

use std::borrow::Cow;

use jiff::civil::Date;
use sec::Secret;

use crate::{
    field::CountryCode,
    security::{SecurityError, number, shape, tan::Account, text},
    serde::value::{Element, Group},
    wire::{
        ParsedSegment,
        writer::{DegWriter, WireText},
    },
};

/// One medium reported by the bank. Account components occupy consecutive DEs.
#[derive(Default)]
pub struct Medium {
    /// Bank-reported medium class.
    pub class: char,
    /// Activation status code.
    pub status: u16,
    /// Two-step security function of a bilateral medium.
    pub security_function: Option<u16>,
    /// Generator card identifier.
    pub card_number: Option<Secret<String>>,
    /// Card sequence identifier, preserving leading zeros.
    pub card_sequence: Option<Secret<String>>,
    /// Bank-defined card type.
    pub card_type: Option<u16>,
    /// Ordering account: number, subaccount, country and bank code (`ktv`).
    pub ordering_account: [Option<Secret<String>>; 4],
    /// First day of card validity.
    pub valid_from: Option<Date>,
    /// Last day of card validity.
    pub valid_until: Option<Date>,
    /// TAN list identifier.
    pub list_number: Option<Secret<String>>,
    /// Bank or customer designation of the medium.
    pub name: Option<Secret<String>>,
    /// Masked mobile number.
    pub masked_phone: Option<Secret<String>>,
    /// Unmasked mobile number.
    pub phone: Option<Secret<String>>,
    /// International or domestic account for SMS billing (`kti`).
    pub sms_account: Option<Account>,
    /// Number of unused TANs.
    pub free_tans: Option<u16>,
    /// Date of last use.
    pub last_used: Option<Date>,
    /// Date of activation.
    pub activated: Option<Date>,
}

/// First version containing each flattened slot, in version-five wire order.
const SINCE: [u16; 25] = [
    1, 1, 5, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1, 2, 3, 4, 2, 2, 2, 2, 2, 2, 1, 1, 1,
];
/// Maximum unescaped width of each slot in the same order.
const WIDTH: [usize; 25] = [
    1, 1, 3, 30, 30, 2, 30, 30, 3, 30, 8, 8, 20, 32, 35, 35, 34, 11, 30, 30, 3, 30, 3, 8, 8,
];

/// Reads one flattened list entry; optional trailing elements may be absent.
pub(super) fn decode(s: &ParsedSegment, g: usize, version: u16) -> Result<Medium, SecurityError> {
    let mut count = 0;
    let positions = SINCE.map(|first| {
        (first <= version).then(|| {
            count += 1;
            count - 1
        })
    });
    shape(s, g, 2, count)?;
    let position = |slot: usize| -> Result<Option<usize>, SecurityError> {
        let Some(i) = positions[slot] else {
            return Ok(None);
        };
        if s.is_binary(g, i) {
            return Err(SecurityError::Field("binary medium field"));
        }
        Ok(s.de(g, i).filter(|bytes| !bytes.is_empty()).map(|_| i))
    };
    let secret = |slot: usize| {
        position(slot)?
            .map(|i| text(s, g, i, WIDTH[slot]).map(Secret::new))
            .transpose()
    };
    let num = |slot: usize| {
        position(slot)?
            .map(|i| number(s, g, i, WIDTH[slot]).map(|n| n as u16))
            .transpose()
    };
    let date = |slot: usize| {
        position(slot)?
            .map(|i| {
                let d = text(s, g, i, 8)?;
                medium_date(&d)
            })
            .transpose()
    };
    let class = text(s, g, 0, 1)?
        .parse()
        .map_err(|_| SecurityError::Field("medium class"))?;
    let status = number(s, g, 1, 1)? as u16;
    medium_from_slots(version, class, status, secret, num, date)
}

/// Parses a fixed-width calendar date.
fn medium_date(d: &str) -> Result<Date, SecurityError> {
    if d.len() != 8 || !d.bytes().all(|b| b.is_ascii_digit()) {
        return Err(SecurityError::Field("medium date"));
    }
    Date::strptime("%Y%m%d", d).map_err(|_| SecurityError::Field("medium date"))
}

/// Assembles a medium from typed slots in version-five dictionary order.
fn medium_from_slots(
    version: u16,
    class: char,
    status: u16,
    secret: impl Fn(usize) -> Result<Option<Secret<String>>, SecurityError>,
    num: impl Fn(usize) -> Result<Option<u16>, SecurityError>,
    date: impl Fn(usize) -> Result<Option<Date>, SecurityError>,
) -> Result<Medium, SecurityError> {
    let sms_account = Account {
        iban: secret(16)?,
        bic: secret(17)?,
        account: secret(18)?,
        subaccount: secret(19)?,
        country: secret(20)?,
        bank: secret(21)?,
    };
    let billing_present = account_fields(&sms_account)
        .into_iter()
        .any(Option::is_some);
    let entry = Medium {
        class,
        status,
        security_function: num(2)?,
        card_number: secret(3)?,
        card_sequence: secret(4)?,
        card_type: num(5)?,
        ordering_account: [secret(6)?, secret(7)?, secret(8)?, secret(9)?],
        valid_from: date(10)?,
        valid_until: date(11)?,
        list_number: secret(12)?,
        name: secret(13)?,
        masked_phone: secret(14)?,
        phone: secret(15)?,
        sms_account: billing_present.then_some(sms_account),
        free_tans: num(22)?,
        last_used: date(23)?,
        activated: date(24)?,
    };
    entry.validate(version)?;
    Ok(entry)
}

impl Medium {
    /// Validates and projects the entry into flattened slots without copying secrets.
    fn fields(&self, version: u16) -> Result<[Option<Cow<'_, str>>; 25], SecurityError> {
        let classes = match version {
            1 => "GL",
            2 => "GLM",
            3 => "GLMS",
            4 => "AGLMS",
            5 => "AGLMSB",
            _ => return Err(SecurityError::Field("media version")),
        };
        let generator = self.class == 'G';
        let mobile = self.class == 'M';
        let ordering = self.ordering_account.iter().any(Option::is_some);
        if let Some(billing) = &self.sms_account {
            billing.validate()?;
        }
        if !classes.contains(self.class)
            || !(1..=4).contains(&self.status)
            || self.security_function.is_some() != (self.class == 'B')
            || self
                .security_function
                .is_some_and(|n| !(900..=997).contains(&n))
            || self.card_number.is_some() != generator
            || self.card_sequence.is_some() != generator
            || (!generator
                && (self.card_type.is_some()
                    || ordering
                    || self.valid_from.is_some()
                    || self.valid_until.is_some()))
            || self.list_number.is_some() != (self.class == 'L')
            || (mobile && self.name.is_none())
            || (self.masked_phone.is_some() || self.phone.is_some()) != (mobile && version >= 3)
            || (self.sms_account.is_some() && !mobile)
        {
            return Err(SecurityError::Field("medium class fields"));
        }
        if ordering && (self.ordering_account[0].is_none() || self.ordering_account[2].is_none()) {
            return Err(SecurityError::Field("ordering account"));
        }
        if let Some(country) = &self.ordering_account[2] {
            country
                .reveal()
                .parse::<CountryCode>()
                .map_err(|_| SecurityError::Field("account country"))?;
        }
        let date = |d: Option<Date>| {
            d.map(|d| {
                if !(0..=9999).contains(&d.year()) {
                    return Err(SecurityError::Field("medium date"));
                }
                Ok(Cow::Owned(format!(
                    "{:04}{:02}{:02}",
                    d.year(),
                    d.month(),
                    d.day()
                )))
            })
            .transpose()
        };
        let num = |n: Option<u16>| n.map(|n| Cow::Owned(n.to_string()));
        let [account, sub, country, bank] = self.ordering_account.each_ref().map(borrow_secret);
        let [iban, bic, sms, sms_sub, sms_country, sms_bank] = self
            .sms_account
            .as_ref()
            .map_or_else(Default::default, |a| account_fields(a).map(borrow_secret));
        let fields = [
            Some(Cow::Owned(self.class.to_string())),
            num(Some(self.status)),
            num(self.security_function),
            borrow_secret(&self.card_number),
            borrow_secret(&self.card_sequence),
            num(self.card_type),
            account,
            sub,
            country,
            bank,
            date(self.valid_from)?,
            date(self.valid_until)?,
            borrow_secret(&self.list_number),
            borrow_secret(&self.name),
            borrow_secret(&self.masked_phone),
            borrow_secret(&self.phone),
            iban,
            bic,
            sms,
            sms_sub,
            sms_country,
            sms_bank,
            num(self.free_tans),
            date(self.last_used)?,
            date(self.activated)?,
        ];
        for (i, field) in fields.iter().enumerate() {
            if let Some(value) = field {
                if version < SINCE[i] || value.trim_matches(' ') != value.as_ref() {
                    return Err(SecurityError::Field("medium element"));
                }
                WireText::an_required(value, WIDTH[i], "medium element")?;
            }
        }
        Ok(fields)
    }

    /// Checks the context-free version, class, format and presence constraints.
    pub(super) fn validate(&self, version: u16) -> Result<(), SecurityError> {
        self.fields(version).map(|_| ())
    }

    /// Projects the medium into a version-specific Serde group.
    pub(super) fn to_group(&self, version: u16) -> Result<Group, SecurityError> {
        let fields = self.fields(version)?;
        let end = fields
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        let elements = fields
            .into_iter()
            .zip(SINCE)
            .take(end)
            .filter(|(_, since)| *since <= version)
            .map(|(field, _)| field.map_or(Element::Omitted, |s| Element::Text(s.into_owned())))
            .collect();
        Ok(Group(elements))
    }

    /// Reads a version-specific Serde group with optional trailing slots.
    pub(super) fn from_group(group: Group, version: u16) -> Result<Self, SecurityError> {
        if !(1..=5).contains(&version) {
            return Err(SecurityError::Field("media version"));
        }
        let slots = (0..SINCE.len()).filter(|&i| SINCE[i] <= version);
        if !(2..=slots.clone().count()).contains(&group.0.len()) {
            return Err(SecurityError::Field("element count"));
        }
        let mut fields: [Option<String>; SINCE.len()] = Default::default();
        for (i, element) in slots.zip(group.0) {
            fields[i] = match element {
                Element::Text(s) => Some(s),
                Element::Omitted => None,
                Element::Binary(_) => return Err(SecurityError::Field("binary medium field")),
            };
        }
        let class = fields[0]
            .as_deref()
            .and_then(|s| s.parse().ok())
            .ok_or(SecurityError::Field("medium class"))?;
        let num = |i: usize| {
            fields[i]
                .as_deref()
                .map(|s| {
                    if s.len() > WIDTH[i]
                        || (s.len() > 1 && s.starts_with('0'))
                        || !s.bytes().all(|b| b.is_ascii_digit())
                    {
                        return Err(SecurityError::Field("number"));
                    }
                    s.parse().map_err(|_| SecurityError::Field("number"))
                })
                .transpose()
        };
        let status = num(1)?.ok_or(SecurityError::Field("number"))?;
        medium_from_slots(
            version,
            class,
            status,
            |i| Ok(fields[i].clone().map(Secret::new)),
            num,
            |i| fields[i].as_deref().map(medium_date).transpose(),
        )
    }

    /// Writes a validated medium, omitting only trailing unoccupied slots.
    pub(super) fn write(
        &self,
        version: u16,
        group: &mut DegWriter<'_>,
    ) -> Result<(), SecurityError> {
        let fields = self.fields(version)?;
        let end = fields
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        for (i, field) in fields[..end].iter().enumerate() {
            if SINCE[i] <= version {
                group.de(WireText::an(field.as_deref().unwrap_or(""))?);
            }
        }
        Ok(())
    }
}

/// Projects an international account into its nested wire order.
fn account_fields(a: &Account) -> [&Option<Secret<String>>; 6] {
    [
        &a.iban,
        &a.bic,
        &a.account,
        &a.subaccount,
        &a.country,
        &a.bank,
    ]
}

/// Borrows sensitive text for validation or immediate wire encoding.
fn borrow_secret(value: &Option<Secret<String>>) -> Option<Cow<'_, str>> {
    value.as_ref().map(|s| Cow::Borrowed(s.reveal().as_str()))
}

#[cfg(test)]
mod tests {
    use super::{Element, Group, Medium};

    /// Checks the compact list-medium layout and preservation of identifier zeros.
    #[test]
    fn version_one_list_group() {
        let group = Group(vec![
            Element::Text("L".into()),
            Element::Text("1".into()),
            Element::Omitted,
            Element::Omitted,
            Element::Text("007".into()),
            Element::Omitted,
        ]);
        let medium = Medium::from_group(group, 1).expect("valid list medium");
        let id = medium.list_number.as_ref().expect("list number");
        assert_eq!(id.reveal().as_str(), "007");
        let group = medium.to_group(1).expect("valid list medium");
        assert!(
            matches!(group.0.as_slice(), [Element::Text(c), Element::Text(s),
            Element::Omitted, Element::Omitted, Element::Text(n)]
            if c == "L" && s == "1" && n == "007")
        );
    }

    /// Rejects a noncanonical security function before numeric normalization.
    #[test]
    fn rejects_padded_number() {
        let group = Group(vec![
            Element::Text("B".into()),
            Element::Text("1".into()),
            Element::Text("0900".into()),
        ]);
        assert!(Medium::from_group(group, 5).is_err());
    }
}
