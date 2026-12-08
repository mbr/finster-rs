//! Customer requests for the archived two-step TAN processes (PIN/TAN E.1).

use sec::Secret;

use super::{
    Element, Group, binary_group, parse_groups, process, scalar_binary, scalar_text, text_group,
};
use crate::{
    security::{SecurityError, tan::Account},
    wire::{ParsedSegment, writer::WireText},
};

/// Describes a legacy `HKTAN` step independently of negotiated bank parameters.
#[derive(Debug)]
pub struct Request {
    /// Negotiated segment version.
    pub version: u16,
    /// Requested TAN process.
    pub process: u16,
    /// Segment identifier of the order being authorized.
    pub order_type: Option<Secret<String>>,
    /// Ordering account.
    pub account: Option<Account>,
    /// Hash of the order bytes.
    pub order_hash: Option<Secret<Vec<u8>>>,
    /// Customer or bank reference for the order.
    pub order_reference: Option<Secret<String>>,
    /// Selected TAN list.
    pub list_number: Option<Secret<String>>,
    /// Whether a further signature will follow.
    pub further_tan: Option<bool>,
    /// Additional method-specific TAN information.
    pub additional_info: Option<Secret<String>>,
    /// Whether to cancel the referenced order.
    pub cancel: Option<bool>,
    /// Account to debit for SMS charges.
    pub sms_account: Option<Account>,
    /// Method-specific challenge class.
    pub challenge_class: Option<u16>,
    /// Positional parameters for the challenge class.
    pub parameters: Vec<Option<Secret<String>>>,
    /// Designated TAN medium.
    pub medium: Option<Secret<String>>,
}

/// Returns the maximum body length for an archived layout.
fn width(version: u16) -> Result<usize, SecurityError> {
    match version {
        1 => Ok(6),
        2 => Ok(8),
        3 => Ok(9),
        4 => Ok(10),
        5 => Ok(12),
        _ => Err(SecurityError::Unsupported),
    }
}

/// Reads an optional yes/no flag without treating other text as false.
fn flag(groups: &[Group], idx: usize) -> Result<Option<bool>, SecurityError> {
    scalar_text(groups, idx, 1)?
        .map(|s| match s.reveal().as_str() {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(SecurityError::Field("HKTAN flag")),
        })
        .transpose()
}

/// Encodes an optional yes/no flag.
fn flag_group(value: Option<bool>) -> Group {
    text_group(&value.map(|v| Secret::new(if v { "J" } else { "N" }.to_owned())))
}

/// Validates a positional text element without collapsing empty slots.
fn component(
    element: Option<&Element>,
    max: usize,
) -> Result<Option<Secret<String>>, SecurityError> {
    match element {
        None | Some(Element::Empty) => Ok(None),
        Some(Element::Text(s)) if s.reveal().trim_matches(' ') == s.reveal() => {
            WireText::an_required(s.reveal(), max, "HKTAN component")?;
            Ok(Some(s.clone()))
        }
        _ => Err(SecurityError::Field("HKTAN component")),
    }
}

/// Reads a flattened international account group, including domestic-only accounts.
fn account(group: Option<&Group>) -> Result<Option<Account>, SecurityError> {
    let Some(g) = group.filter(|g| !g.is_empty()) else {
        return Ok(None);
    };
    if g.len() > 6 {
        return Err(SecurityError::Field("kti"));
    }
    let a = Account {
        iban: component(g.first(), 34)?,
        bic: component(g.get(1), 11)?,
        account: component(g.get(2), 30)?,
        subaccount: component(g.get(3), 30)?,
        country: component(g.get(4), 3)?,
        bank: component(g.get(5), 30)?,
    };
    a.validate()?;
    Ok(Some(a))
}

/// Encodes positional fields up to the last present value.
fn components<'a>(values: impl IntoIterator<Item = &'a Option<Secret<String>>>) -> Group {
    let mut group: Group = values
        .into_iter()
        .map(|v| {
            v.as_ref()
                .map_or(Element::Empty, |s| Element::Text(s.clone()))
        })
        .collect();
    while matches!(group.last(), Some(Element::Empty)) {
        group.pop();
    }
    group
}

/// Encodes the international and national parts of an account.
fn account_group(account: &Option<Account>) -> Result<Group, SecurityError> {
    let Some(a) = account else {
        return Ok(Vec::new());
    };
    a.validate()?;
    Ok(components([
        &a.iban,
        &a.bic,
        &a.account,
        &a.subaccount,
        &a.country,
        &a.bank,
    ]))
}

impl Request {
    /// Creates a request without optional fields.
    pub fn new(version: u16, process: u16) -> Self {
        Self {
            version,
            process,
            order_type: None,
            account: None,
            order_hash: None,
            order_reference: None,
            list_number: None,
            further_tan: None,
            additional_info: None,
            cancel: None,
            sms_account: None,
            challenge_class: None,
            parameters: Vec::new(),
            medium: None,
        }
    }

    /// Checks the version and process dependencies that do not require bank state.
    fn validate(&self) -> Result<(), SecurityError> {
        let v = self.version;
        let p = self.process;
        width(v)?;
        if !(1..=4).contains(&p)
            || self.order_type.is_some() != (v == 5 && p == 1)
            || (self.account.is_some() && !(v == 5 && p == 1))
            || (self.order_hash.is_some() && p != 1)
            || (matches!(p, 2 | 3) && self.order_reference.is_none())
            || (v == 1 && matches!(p, 1 | 4) && self.order_reference.is_some())
            || self.further_tan.is_some() != matches!(p, 1 | 2)
            || (self.additional_info.is_some() && !(v == 1 && p == 1))
            || (self.cancel.is_some() && !(v >= 2 && p == 2))
            || (self.sms_account.is_some() && (v < 4 || (v == 4 && p == 2)))
            || (self.challenge_class.is_some() && !(v >= 2 && p == 1))
            || self.parameters.len() > 9
            || (!self.parameters.is_empty()
                && (self.challenge_class.is_none() || self.parameters.iter().all(Option::is_none)))
            || (self.medium.is_some() && v < 3)
        {
            return Err(SecurityError::Field("HKTAN process fields"));
        }
        Ok(())
    }

    /// Decodes a legacy customer request from its negotiated layout.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        if s.seg_type() != "HKTAN" {
            return Err(SecurityError::Unsupported);
        }
        let v = s.version();
        Self::from_groups(v, &parse_groups(s, width(v)?)?)
    }

    /// Interprets groups in version-specific wire order.
    fn from_groups(v: u16, g: &[Group]) -> Result<Self, SecurityError> {
        let mut r = Self::new(v, process(g)?);
        let mut i = 1;
        if v == 5 {
            r.order_type = scalar_text(g, i, 6)?;
            r.account = account(g.get(i + 1))?;
            i += 2;
        }
        r.order_hash = scalar_binary(g, i, 256)?;
        r.order_reference = scalar_text(g, i + 1, 35)?;
        r.list_number = scalar_text(g, i + 2, 20)?;
        r.further_tan = flag(g, i + 3)?;
        i += 4;
        if v == 1 {
            r.additional_info = scalar_text(g, i, 99)?;
        } else {
            r.cancel = flag(g, i)?;
            i += 1;
            if v >= 4 {
                r.sms_account = account(g.get(i))?;
                i += 1;
            }
            r.challenge_class = scalar_text(g, i, 2)?
                .map(|s| {
                    let n = s.reveal();
                    if !n.bytes().all(|b| b.is_ascii_digit()) || (n.len() > 1 && n.starts_with('0'))
                    {
                        return Err(SecurityError::Field("challenge class"));
                    }
                    n.parse()
                        .map_err(|_| SecurityError::Field("challenge class"))
                })
                .transpose()?;
            if let Some(params) = g.get(i + 1) {
                if params.len() > 9 {
                    return Err(SecurityError::Field("challenge parameters"));
                }
                r.parameters = params
                    .iter()
                    .map(|e| component(Some(e), 999))
                    .collect::<Result<_, _>>()?;
            }
            if v >= 3 {
                r.medium = scalar_text(g, i + 2, 32)?;
            }
        }
        r.validate()?;
        Ok(r)
    }

    /// Builds validated wire groups, omitting only trailing absent fields.
    pub(super) fn body(&self) -> Result<Vec<Group>, SecurityError> {
        self.validate()?;
        let mut g = vec![vec![Element::Text(Secret::new(self.process.to_string()))]];
        if self.version == 5 {
            g.extend([text_group(&self.order_type), account_group(&self.account)?]);
        }
        g.extend([
            binary_group(&self.order_hash),
            text_group(&self.order_reference),
            text_group(&self.list_number),
            flag_group(self.further_tan),
        ]);
        if self.version == 1 {
            g.push(text_group(&self.additional_info));
        } else {
            g.push(flag_group(self.cancel));
            if self.version >= 4 {
                g.push(account_group(&self.sms_account)?);
            }
            g.extend([
                text_group(&self.challenge_class.map(|c| Secret::new(c.to_string()))),
                components(&self.parameters),
            ]);
            if self.version >= 3 {
                g.push(text_group(&self.medium));
            }
        }
        while g.last().is_some_and(Vec::is_empty) {
            g.pop();
        }
        Self::from_groups(self.version, &g)?;
        Ok(g)
    }
}
