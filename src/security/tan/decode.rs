//! Reads versioned TAN segments with their original binary framing.

use jiff::civil::DateTime;
use sec::Secret;

use super::{Account, Hitan, Hktan, Process, ReaderResponse, Tan, Version};
use crate::{
    security::{SecurityError, binary, groups, number, shape, text},
    wire::{MAX_BINARY_LENGTH, ParsedSegment},
};

/// Dispatches only the two supported wire layouts.
pub(super) fn payload(s: &ParsedSegment) -> Result<Tan, SecurityError> {
    let version = match s.version() {
        6 => Version::V6,
        7 => Version::V7,
        _ => return Err(SecurityError::Unsupported),
    };
    match s.seg_type() {
        "HKTAN" => {
            if s.reference().is_some() {
                return Err(SecurityError::Field("request header reference"));
            }
            groups(s, 1, 12)?;
            request(s, version).map(Box::new).map(Tan::Request)
        }
        "HITAN" => {
            if s.reference().is_none() {
                return Err(SecurityError::Field("response header reference"));
            }
            groups(s, 1, 7)?;
            response(s, version).map(Tan::Response)
        }
        _ => Err(SecurityError::Unsupported),
    }
}

/// Reads the version-specific process code.
fn process(s: &ParsedSegment, version: Version) -> Result<Process, SecurityError> {
    shape(s, 0, 1, 1)?;
    match text(s, 0, 0, 1)?.as_str() {
        "1" => Ok(Process::Hash),
        "2" => Ok(Process::Submit),
        "3" => Ok(Process::Additional),
        "4" => Ok(Process::Start),
        "S" if version == Version::V7 => Ok(Process::Status),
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

/// Reads ordering, challenge and reader data.
fn request(s: &ParsedSegment, version: Version) -> Result<Hktan, SecurityError> {
    let mut r = Hktan::new(version, process(s, version)?);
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
    r.validate()?;
    Ok(r)
}

/// Reads the full challenge without interpreting structured markup or HHD_UC.
fn response(s: &ParsedSegment, version: Version) -> Result<Hitan, SecurityError> {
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
    let r = Hitan {
        version,
        process: process(s, version)?,
        order_hash: bytes(s, 1, 256)?,
        order_reference: string(s, 2, 35)?,
        challenge: string(s, 3, 2048)?,
        hhd_uc: bytes(s, 4, MAX_BINARY_LENGTH)?,
        expires,
        medium: string(s, 6, 32)?,
    };
    r.validate()?;
    Ok(r)
}
