//! Reads versioned TAN segments with their original binary framing.

use jiff::civil::DateTime;
use sec::Secret;

use super::{Account, ChallengeDetails, OrderDetails, Process, ReaderResponse};
use crate::{
    security::{SecurityError, binary, number, shape, text},
    wire::{MAX_BINARY_LENGTH, ParsedSegment},
};

/// Reads the process code independently of version negotiation.
pub(super) fn process(s: &ParsedSegment) -> Result<Process, SecurityError> {
    shape(s, 0, 1, 1)?;
    match text(s, 0, 0, 1)?.as_str() {
        "1" => Ok(Process::Hash),
        "2" => Ok(Process::Submit),
        "3" => Ok(Process::Additional),
        "4" => Ok(Process::Start),
        "S" => Ok(Process::Status),
        _ => Err(SecurityError::Field("TAN process")),
    }
}

/// Checks that any populated scalar occupies one field, never a partial DEG.
fn scalar(s: &ParsedSegment, g: usize) -> Result<bool, SecurityError> {
    if s.de(g, 0).is_none() {
        Ok(false)
    } else {
        shape(s, g, 1, 1)?;
        Ok(true)
    }
}

/// Reads a sensitive optional alphanumeric scalar.
fn string(
    s: &ParsedSegment,
    g: usize,
    max: usize,
) -> Result<Option<Secret<String>>, SecurityError> {
    if scalar(s, g)? {
        Ok(Some(Secret::new(text(s, g, 0, max)?)))
    } else {
        Ok(None)
    }
}

/// Reads a sensitive optional binary scalar.
fn bytes(
    s: &ParsedSegment,
    g: usize,
    max: usize,
) -> Result<Option<Secret<Vec<u8>>>, SecurityError> {
    if scalar(s, g)? {
        Ok(Some(Secret::new(binary(s, g, 0, max)?.to_vec())))
    } else {
        Ok(None)
    }
}

/// Reads an optional yes/no scalar.
fn flag(s: &ParsedSegment, g: usize) -> Result<Option<bool>, SecurityError> {
    if !scalar(s, g)? {
        return Ok(None);
    }
    match text(s, g, 0, 1)?.as_str() {
        "J" => Ok(Some(true)),
        "N" => Ok(Some(false)),
        _ => Err(SecurityError::Field("yes/no")),
    }
}

impl OrderDetails {
    /// Reads ordering, challenge and reader data.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        let mut r = Self::default();
        if scalar(s, 1)? {
            r.order_type = Some(text(s, 1, 0, 6)?);
        }
        r.account = Account::decode(s, 2)?;
        r.order_hash = bytes(s, 3, 256)?;
        r.order_reference = string(s, 4, 35)?;
        r.further_tan = flag(s, 5)?;
        r.cancel = flag(s, 6)?;
        r.sms_account = Account::decode(s, 7)?;
        if scalar(s, 8)? {
            r.challenge_class = Some(number(s, 8, 0, 2)?);
        }
        if let Some(group) = s.deg(9) {
            shape(s, 9, 0, 9)?;
            for (i, v) in group.0.iter().enumerate() {
                r.parameters.push(if v.0.is_empty() && !s.is_binary(9, i) {
                    None
                } else {
                    Some(Secret::new(text(s, 9, i, 999)?))
                });
            }
        }
        r.medium = string(s, 10, 32)?;
        if s.de(11, 0).is_some() {
            shape(s, 11, 5, 5)?;
            let component = |i| binary(s, 11, i, 256).map(|v| Secret::new(v.to_vec()));
            r.reader_response = Some(ReaderResponse {
                atc: Secret::new(text(s, 11, 0, 5)?),
                data: [component(1)?, component(2)?, component(3)?, component(4)?],
            });
        }
        Ok(r)
    }
}

impl ChallengeDetails {
    /// Reads the full challenge without interpreting structured markup or HHD_UC.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        let expires = if s.de(5, 0).is_some() {
            shape(s, 5, 2, 2)?;
            let date = text(s, 5, 0, 8)?;
            let time = text(s, 5, 1, 6)?;
            let error = SecurityError::Field("challenge expiry");
            if date.len() != 8
                || time.len() != 6
                || !date.bytes().chain(time.bytes()).all(|b| b.is_ascii_digit())
                || &time[4..] > "59"
            {
                return Err(error);
            }
            Some(DateTime::strptime("%Y%m%d%H%M%S", format!("{date}{time}")).map_err(|_| error)?)
        } else {
            None
        };
        Ok(Self {
            order_hash: bytes(s, 1, 256)?,
            order_reference: string(s, 2, 35)?,
            challenge: string(s, 3, 2048)?,
            hhd_uc: bytes(s, 4, MAX_BINARY_LENGTH)?,
            expires,
            medium: string(s, 6, 32)?,
        })
    }
}
