//! Bank parameters for two-step authorization (Security PIN/TAN B.5 and D).

pub(crate) mod representation;

use super::SecurityError;
use crate::wire::writer::WireText;

/// Describes one authorization method advertised by the bank.
#[derive(Debug, Eq, PartialEq)]
pub struct Method {
    /// Three-digit security function.
    pub function: u16,
    /// Process variant 1 or 2.
    pub process: u16,
    /// Internal method identifier assigned by the bank.
    pub technical_id: String,
    /// ZKA or DK designation, including unrecognized bank extensions.
    pub scheme: Option<String>,
    /// Version of the standardized method.
    pub scheme_version: Option<String>,
    /// Display name of the method.
    pub name: String,
    /// TAN input constraints, absent for decoupled authorization.
    pub input: Option<TanInput>,
    /// Label for the bank's return value.
    pub return_label: String,
    /// Maximum return value length.
    pub return_length: u16,
    /// Whether the order permits multiple TANs.
    pub multiple_tans: bool,
    /// Timing and dialog scope code for multiple signatures.
    pub dialog_scope: u16,
    /// Whether an order can be cancelled.
    pub cancellation: bool,
    /// SMS billing account requirement code.
    pub sms_account: u16,
    /// Originating account requirement code.
    pub order_account: u16,
    /// Whether a challenge class is required.
    pub challenge_class: bool,
    /// Whether the challenge is structured.
    pub structured: bool,
    /// Initialization mode (wire codes `00`, `01`, `02`).
    pub initialization: u16,
    /// TAN medium designation requirement code.
    pub medium_name: u16,
    /// Whether an HHD_UC answer is required.
    pub hhd_answer: bool,
    /// Number of supported active media, if advertised.
    pub active_media: Option<u16>,
    /// Polling parameters, required only for the `Decoupled` DK method.
    pub polling: Option<Polling>,
}

/// Describes the expected TAN entry.
#[derive(Debug, Eq, PartialEq)]
pub struct TanInput {
    /// Maximum input length.
    pub length: u16,
    /// Format code (1: numeric, 2: alphanumeric).
    pub format: u16,
}

/// Describes decoupled status query limits in version 7.
#[derive(Debug, Eq, PartialEq)]
pub struct Polling {
    /// Maximum status queries, zero for unlimited.
    pub limit: u16,
    /// Delay in seconds before the first status query.
    pub initial_delay: u16,
    /// Delay in seconds between status queries.
    pub retry_delay: u16,
    /// Whether manual confirmation is possible.
    pub manual: Option<bool>,
    /// Whether automated polling is allowed.
    pub automated: Option<bool>,
}

/// Checks a required AN field before any bytes are emitted.
fn an(value: &str, max: usize) -> Result<(), SecurityError> {
    if value.trim_matches(' ') != value || !(1..=max).contains(&value.chars().count()) {
        return Err(SecurityError::Field("method text"));
    }
    WireText::an(value)?;
    Ok(())
}

/// Checks field domains and dependencies for both codec directions.
pub(crate) fn validate(
    hash_algorithm: u16,
    methods: &[Method],
    v7: bool,
) -> Result<(), SecurityError> {
    if hash_algorithm > 2 || !(1..=98).contains(&methods.len()) {
        return Err(SecurityError::Field("parameter limits"));
    }
    let mut seen = [false; 98];
    for m in methods {
        if !(900..=997).contains(&m.function)
            || std::mem::replace(&mut seen[usize::from(m.function - 900)], true)
        {
            return Err(SecurityError::Field("security function"));
        }
        if !(1..=2).contains(&m.process)
            || !(1..=2048).contains(&m.return_length)
            || !(1..=4).contains(&m.dialog_scope)
            || m.sms_account > 2
            || !matches!(m.order_account, 0 | 2)
            || m.initialization > 2
            || m.medium_name > 2
            || m.active_media.is_some_and(|v| v > 9)
        {
            return Err(SecurityError::Field("method limits"));
        }
        if m.process == 1 && (hash_algorithm == 0 || m.dialog_scope != 4 || m.cancellation) {
            return Err(SecurityError::Field("process variant"));
        }
        an(&m.technical_id, 30)?;
        an(&m.name, 30)?;
        an(&m.return_label, 30)?;
        let scheme = m.scheme.as_deref();
        if let Some(scheme) = scheme {
            an(scheme, 32)?;
            if !v7 && matches!(scheme, "App" | "Decoupled" | "DecoupledPush") {
                return Err(SecurityError::Field("standard method"));
            }
        }
        if let Some(version) = &m.scheme_version {
            an(version, 10)?;
        } else if matches!(scheme, Some("HHD" | "HHDOPT1")) {
            return Err(SecurityError::Field("method version"));
        }
        let decoupled = matches!(scheme, Some("Decoupled" | "DecoupledPush"));
        if decoupled && m.process != 2 {
            return Err(SecurityError::Field("decoupled process"));
        }
        if m.input.is_some() == decoupled
            || m.input
                .as_ref()
                .is_some_and(|v| v.length > 99 || !(1..=2).contains(&v.format))
        {
            return Err(SecurityError::Field("TAN input"));
        }
        if m.polling.is_some() != (scheme == Some("Decoupled"))
            || m.polling
                .as_ref()
                .is_some_and(|p| p.limit > 999 || p.initial_delay > 999 || p.retry_delay > 999)
        {
            return Err(SecurityError::Field("polling"));
        }
    }
    Ok(())
}
