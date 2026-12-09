//! Positional Serde representation for TAN bodies.

use jiff::civil::DateTime;
use sec::Secret;

use super::{Account, ChallengeDetails, OrderDetails, Process, ReaderResponse};
use crate::{
    serde::value::{Body, Element},
    wire::{MAX_BINARY_LENGTH, writer::WireText},
};

/// Reports a field category without including sensitive data.
type Result<T> = std::result::Result<T, &'static str>;

/// Reads the elements at a position, including interior omissions.
fn fields(body: &Body, n: usize) -> &[Element] {
    body.0.get(n).map_or(&[], |g| g.0.as_slice())
}

/// Checks that a populated scalar occupies exactly one element.
fn scalar(body: &Body, n: usize) -> Result<Option<&Element>> {
    match fields(body, n) {
        [] => Ok(None),
        [v] => Ok(Some(v)),
        _ => Err("TAN scalar"),
    }
}

/// Extracts canonical bounded alphanumeric text.
fn text(v: &Element, max: usize) -> Result<&str> {
    match v {
        Element::Text(s)
            if s.trim_matches(' ') == s && WireText::an_required(s, max, "TAN text").is_ok() =>
        {
            Ok(s)
        }
        _ => Err("TAN text"),
    }
}

/// Extracts a nonempty binary value with its framing checked.
fn binary(v: &Element, max: usize) -> Result<Secret<Vec<u8>>> {
    match v {
        Element::Binary(b) if (1..=max).contains(&b.len()) => Ok(Secret::new(b.clone())),
        _ => Err("TAN binary"),
    }
}

/// Reads a sensitive scalar when present.
fn string(body: &Body, n: usize, max: usize) -> Result<Option<Secret<String>>> {
    scalar(body, n)?
        .map(|v| text(v, max).map(|s| Secret::new(s.to_owned())))
        .transpose()
}

/// Reads a flag without accepting alternative boolean spellings.
fn flag(body: &Body, n: usize) -> Result<Option<bool>> {
    scalar(body, n)?
        .map(|v| match text(v, 1)? {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err("TAN flag"),
        })
        .transpose()
}

/// Reads a positional text field that permits holes.
fn parameter(v: &Element) -> Result<Option<Secret<String>>> {
    match v {
        Element::Omitted => Ok(None),
        v => Ok(Some(Secret::new(text(v, 999)?.to_owned()))),
    }
}

/// Reads a populated international or domestic account group.
fn account(body: &Body, n: usize) -> Result<Option<Account>> {
    body.0
        .get(n)
        .filter(|g| !g.0.is_empty())
        .map(Account::from_group)
        .transpose()
        .map_err(|_| "kti")
}

/// Extracts the required TAN step.
pub(crate) fn process(body: &Body) -> Result<Process> {
    match text(scalar(body, 0)?.ok_or("TAN process")?, 1)? {
        "1" => Ok(Process::Hash),
        "2" => Ok(Process::Submit),
        "3" => Ok(Process::Additional),
        "4" => Ok(Process::Start),
        "S" => Ok(Process::Status),
        _ => Err("TAN process"),
    }
}

impl OrderDetails {
    /// Decodes request groups without interpreting their original bytes again.
    pub(crate) fn from_value(b: &Body) -> Result<Self> {
        let class = scalar(b, 8)?
            .map(|v| {
                let s = text(v, 2)?;
                if !s.bytes().all(|c| c.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0')) {
                    return Err("challenge class");
                }
                s.parse().map_err(|_| "challenge class")
            })
            .transpose()?;
        let parameters = fields(b, 9);
        if parameters.len() > 9 {
            return Err("challenge parameters");
        }
        let reader_response = match fields(b, 11) {
            [] => None,
            [atc, cryptogram, ef_id, cvr, version] => Some(ReaderResponse {
                atc: Secret::new(text(atc, 5)?.to_owned()),
                data: [
                    binary(cryptogram, 256)?,
                    binary(ef_id, 256)?,
                    binary(cvr, 256)?,
                    binary(version, 256)?,
                ],
            }),
            _ => return Err("reader response"),
        };
        Ok(Self {
            order_type: scalar(b, 1)?
                .map(|v| text(v, 6).map(str::to_owned))
                .transpose()?,
            account: account(b, 2)?,
            order_hash: scalar(b, 3)?.map(|v| binary(v, 256)).transpose()?,
            order_reference: string(b, 4, 35)?,
            further_tan: flag(b, 5)?,
            cancel: flag(b, 6)?,
            sms_account: account(b, 7)?,
            challenge_class: class,
            parameters: parameters.iter().map(parameter).collect::<Result<_>>()?,
            medium: string(b, 10, 32)?,
            reader_response,
        })
    }
}

impl ChallengeDetails {
    /// Decodes response groups, preserving the bank-local expiry time.
    pub(crate) fn from_value(b: &Body) -> Result<Self> {
        let expires = match fields(b, 5) {
            [] => None,
            [date, time] => {
                let (d, t) = (text(date, 8)?, text(time, 6)?);
                if d.len() != 8
                    || t.len() != 6
                    || !d.bytes().chain(t.bytes()).all(|v| v.is_ascii_digit())
                    || &t[4..] > "59"
                {
                    return Err("challenge expiry");
                }
                Some(
                    DateTime::strptime("%Y%m%d%H%M%S", format!("{d}{t}"))
                        .map_err(|_| "challenge expiry")?,
                )
            }
            _ => return Err("challenge expiry"),
        };
        Ok(Self {
            order_hash: scalar(b, 1)?.map(|v| binary(v, 256)).transpose()?,
            order_reference: string(b, 2, 35)?,
            challenge: string(b, 3, 2048)?,
            hhd_uc: scalar(b, 4)?
                .map(|v| binary(v, MAX_BINARY_LENGTH))
                .transpose()?,
            expires,
            medium: string(b, 6, 32)?,
        })
    }
}
