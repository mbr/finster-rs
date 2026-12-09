//! Physical groups for the file report's variable-width nested records.

use ::serde::{Serialize, Serializer, ser::Error as _};

use super::{
    Direction, FileInfo, Format, Hibaz1, Missing, Outstanding, Present, Signed, Signer, date,
    date_string, occupied, stamp, text, time_string, valid_hash,
};
use crate::{
    business::{Error, institution, sal::Account},
    field::{Amount, BankId},
    serde::value::{Body, Element, Group},
};

/// Maximum text widths by file-information position; the hash is binary.
const FILE: &[usize] = &[1, 15, 3, 1, 7, 8, 35, 8, 6, 35, 0, 8, 200];
/// Maximum widths for signer identity and signature details.
const SIGNATURE: &[usize] = &[3, 30, 30, 35, 1, 8, 6];

/// Checks positional width and repertoire without collapsing omitted elements.
fn check(g: &Group, bounds: &[usize], file: bool) -> Result<(), Error> {
    if g.0.len() > bounds.len() {
        return Err(Error::Invalid("HIBAZ group width"));
    }
    for (i, (el, &max)) in g.0.iter().zip(bounds).enumerate() {
        match el {
            Element::Omitted => (),
            Element::Binary(h) if file && i == 10 && valid_hash(h) => (),
            Element::Text(s) if !s.is_empty() => {
                text(s, max, file && i == 9)?;
            }
            _ => return Err(Error::Invalid("HIBAZ element framing")),
        }
    }
    Ok(())
}

/// Returns a previously checked text position.
fn opt(g: &Group, i: usize) -> Option<&str> {
    match g.0.get(i) {
        Some(Element::Text(s)) => Some(s),
        _ => None,
    }
}
/// Requires a nonempty text position.
fn req(g: &Group, i: usize) -> Result<&str, Error> {
    opt(g, i).ok_or(Error::Invalid("missing HIBAZ field"))
}
/// Reads a country and its optional, country-specific institution identifier.
fn bank(g: &Group, i: usize) -> Result<BankId, Error> {
    let bank = BankId {
        country: req(g, i)?.parse()?,
        code: opt(g, i + 1).map(str::to_owned),
    };
    institution::validate(&bank)?;
    Ok(bank)
}
/// Reads both possible sets of identifiers in a KTI group.
fn account(g: &Group) -> Result<Account, Error> {
    let account = Account::from_kti_group(g.clone())?;
    if account.national().is_some() && g.0.len() != 6 {
        return Err(Error::Invalid("truncated HIBAZ institution"));
    }
    Ok(account)
}

impl TryFrom<Body> for Hibaz1 {
    type Error = Error;
    fn try_from(body: Body) -> Result<Self, Error> {
        let [a, id, g, signatures @ ..] = body.0.as_slice() else {
            return Err(Error::Invalid("incomplete HIBAZ"));
        };
        if signatures.len() > 5 {
            return Err(Error::Invalid("extra HIBAZ groups"));
        }
        let account = account(a)?;
        check(id, &[99], false)?;
        let order_id = req(id, 0)?.into();
        check(g, FILE, true)?;
        let format = Format::parse(req(g, 0)?)?;
        if !format.accepts(&account) {
            return Err(Error::Invalid("HIBAZ account format"));
        }
        let created = stamp(opt(g, 7).map(str::to_owned), opt(g, 8).map(str::to_owned))?;
        if created.is_some() && g.0.len() < 9 {
            return Err(Error::Invalid("truncated HIBAZ timestamp"));
        }
        let payment_count = opt(g, 4)
            .map(|s| {
                if !super::digits(s, s.len()) || (s.len() > 1 && s.starts_with('0')) {
                    return Err(Error::Invalid("HIBAZ count"));
                }
                s.parse().map_err(|_| Error::Invalid("HIBAZ count"))
            })
            .transpose()?;
        let file = FileInfo {
            format,
            total: Amount {
                value: req(g, 1)?.parse()?,
                currency: req(g, 2)?.parse()?,
            },
            direction: Direction::parse(req(g, 3)?)?,
            payment_count,
            execution: opt(g, 5).map(date).transpose()?,
            submitter: opt(g, 6).map(str::to_owned),
            created,
            file_id: opt(g, 9).map(str::to_owned),
            hash: match g.0.get(10) {
                Some(Element::Binary(b)) => Some(b.clone()),
                _ => None,
            },
            new_execution: opt(g, 11).map(date).transpose()?,
            additional: opt(g, 12).map(str::to_owned),
        };
        let mut present = [None, None];
        let mut missing = [None, None, None];
        for (i, g) in signatures.iter().enumerate() {
            check(g, &SIGNATURE[..if i < 2 { 7 } else { 5 }], false)?;
            if matches!(g.0.as_slice(), [] | [Element::Omitted]) {
                continue;
            }
            let signer = Signer {
                bank: bank(g, 0)?,
                user: opt(g, 2).map(str::to_owned),
                name: opt(g, 3).map(str::to_owned),
            };
            if signer.user.is_none() && signer.name.is_none() {
                return Err(Error::Invalid("HIBAZ signer"));
            }
            if i < 2 {
                if g.0.len() != 7 {
                    return Err(Error::Invalid("truncated HIBAZ signature"));
                }
                present[i] = Some(Present {
                    signer,
                    action: Signed::parse(req(g, 4)?)?,
                    signed_at: stamp(Some(req(g, 5)?.into()), opt(g, 6).map(str::to_owned))?
                        .ok_or(Error::Invalid("HIBAZ signature date"))?,
                });
            } else {
                missing[i - 2] = Some(Missing {
                    signer,
                    action: opt(g, 4).map(Outstanding::parse).transpose()?,
                });
            }
        }
        Ok(Self {
            account,
            order_id,
            file,
            present,
            missing,
        })
    }
}

/// Builds one text position, retaining present-but-empty values for validation.
fn slot(s: Option<&str>) -> Element {
    s.map_or(Element::Omitted, |s| Element::Text(s.into()))
}
/// Shortens only optional positions beyond the required nested record width.
fn trim(g: &mut Group, min: usize) {
    while g.0.len() > min && matches!(g.0.last(), Some(Element::Omitted)) {
        g.0.pop();
    }
}
/// Projects a signer's identity into the prefix of either signature layout.
fn identity(s: &Signer) -> Result<Group, Error> {
    if s.user.is_none() && s.name.is_none() {
        return Err(Error::Invalid("HIBAZ signer"));
    }
    institution::validate(&s.bank)?;
    Ok(Group(vec![
        slot(Some(s.bank.country.as_str())),
        slot(s.bank.code.as_deref()),
        slot(s.user.as_deref()),
        slot(s.name.as_deref()),
    ]))
}

impl TryFrom<&Hibaz1> for Body {
    type Error = Error;
    fn try_from(v: &Hibaz1) -> Result<Self, Error> {
        let a = &v.account;
        let f = &v.file;
        if !f.format.accepts(a) {
            return Err(Error::Invalid("HIBAZ account format"));
        }
        let mut account = a.to_kti_group()?;
        if a.national().is_some() {
            account.0.resize(6, Element::Omitted);
        }
        let order = Group(vec![slot(Some(&v.order_id))]);
        check(&order, &[99], false)?;
        let day = |d| {
            date_string(d)
                .map(Element::Text)
                .map_err(|_| Error::Invalid("HIBAZ date"))
        };
        let clock = |t| {
            time_string(t)
                .map(Element::Text)
                .map_err(|_| Error::Invalid("HIBAZ time"))
        };
        let mut file = Group(vec![
            slot(Some(f.format.code())),
            Element::Text(f.total.value.to_string()),
            slot(Some(f.total.currency.as_str())),
            slot(Some(f.direction.code())),
            f.payment_count
                .map_or(Element::Omitted, |n| Element::Text(n.to_string())),
            f.execution
                .map(day)
                .transpose()?
                .unwrap_or(Element::Omitted),
            slot(f.submitter.as_deref()),
            f.created
                .as_ref()
                .map(|t| day(t.date))
                .transpose()?
                .unwrap_or(Element::Omitted),
            f.created
                .as_ref()
                .and_then(|t| t.time)
                .map(clock)
                .transpose()?
                .unwrap_or(Element::Omitted),
            slot(f.file_id.as_deref()),
            f.hash.clone().map_or(Element::Omitted, Element::Binary),
            f.new_execution
                .map(day)
                .transpose()?
                .unwrap_or(Element::Omitted),
            slot(f.additional.as_deref()),
        ]);
        trim(&mut file, if f.created.is_some() { 9 } else { 4 });
        check(&file, FILE, true)?;
        let mut groups = vec![account, order, file];
        let missing = occupied(&v.missing);
        for p in &v.present[..if missing > 0 { 2 } else { occupied(&v.present) }] {
            let mut g = Group(vec![]);
            if let Some(p) = p {
                g = identity(&p.signer)?;
                g.0.extend([
                    slot(Some(p.action.code())),
                    day(p.signed_at.date)?,
                    p.signed_at
                        .time
                        .map(clock)
                        .transpose()?
                        .unwrap_or(Element::Omitted),
                ]);
                check(&g, SIGNATURE, false)?;
            }
            groups.push(g);
        }
        for m in &v.missing[..missing] {
            let mut g = Group(vec![]);
            if let Some(m) = m {
                g = identity(&m.signer)?;
                g.0.push(slot(m.action.map(Outstanding::code)));
                trim(&mut g, 0);
                check(&g, SIGNATURE, false)?;
            }
            groups.push(g);
        }
        Ok(Body(groups))
    }
}

impl Serialize for Hibaz1 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Body::try_from(self).map_err(S::Error::custom)?.serialize(s)
    }
}
