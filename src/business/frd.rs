//! Tax-exemption inquiries (Messages C.9.1.1.3, D and Formals B.4, H.1).
//! Bank permission flags, institution membership and continuation state are
//! dialog constraints, not properties of an isolated request.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use crate::{business::Error, field::BankId, segments::SegmentPayload, wire::writer::WireText};

/// Names the institution, account and years whose exemption data are sought.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Hkfrd4 {
    /// Bank selected by national identifier.
    pub bank: Option<BankId>,
    /// Institution selector from the bank parameters.
    pub institution: Option<u8>,
    /// Whether to query all institutions in the bank's list.
    pub all_institutions: Option<bool>,
    /// Account or custody-account identifier (leading zeros are significant).
    pub account: Option<String>,
    /// Maximum number of entries to return.
    pub max_entries: Option<u16>,
    /// Positional validity-year slots; omitting every year requests all years.
    pub years: [Option<u16>; 9],
    /// Opaque continuation supplied by the bank.
    pub continuation: Option<String>,
}

/// Checks the unescaped `an` repertoire and byte width.
fn check_text(s: &str, max: usize) -> Result<(), Error> {
    if !(1..=max).contains(&s.chars().count()) || s.trim_matches(' ') != s {
        return Err(Error::Invalid("invalid HKFRD text width or padding"));
    }
    WireText::an(s)
        .map(|_| ())
        .map_err(|_| Error::Invalid("invalid HKFRD text"))
}

impl SegmentPayload for Hkfrd4 {
    const TYPE: &'static str = "HKFRD";
    const VERSION: u16 = 4;
}

impl Hkfrd4 {
    /// Checks business constraints beyond the positional Serde layout.
    fn validate(&self) -> Result<(), Error> {
        if self.institution.is_some_and(|n| n > 99)
            || self.max_entries.is_some_and(|n| !(1..=9999).contains(&n))
            || self
                .years
                .iter()
                .flatten()
                .any(|n| !(1000..=9999).contains(n))
        {
            return Err(Error::Invalid("invalid HKFRD numeric selection"));
        }
        if let Some(bank) = &self.bank {
            super::institution::validate(bank)?;
        }
        if let Some(account) = &self.account {
            check_text(account, 30)?;
        }
        if let Some(token) = &self.continuation {
            check_text(token, 35)?;
        }
        Ok(())
    }
}

impl Serialize for Hkfrd4 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(ser::Error::custom)?;
        let [a, b, c, d, e, f, g, h, i] = self.years;
        (
            &self.bank,
            self.institution,
            self.all_institutions,
            &self.account,
            self.max_entries,
            a,
            b,
            c,
            d,
            e,
            f,
            g,
            h,
            i,
            &self.continuation,
        )
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hkfrd4 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (
            bank,
            institution,
            all_institutions,
            account,
            max_entries,
            a,
            b,
            c,
            d,
            e,
            f,
            g,
            h,
            i,
            continuation,
        ) = Deserialize::deserialize(deserializer)?;
        let request = Self {
            bank,
            institution,
            all_institutions,
            account,
            max_entries,
            years: [a, b, c, d, e, f, g, h, i],
            continuation,
        };
        request.validate().map_err(de::Error::custom)?;
        Ok(request)
    }
}
