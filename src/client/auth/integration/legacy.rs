//! Restricted pre-SCA access (Security PIN/TAN B.4.3.1, B.8.2 and E.1.1).
//!
//! A two-step dialog must select a function even without TAN orders.
//! Integrated login challenges start at `HKTAN:6`. Do not opt out when
//! the bank advertises that capability or invent a modern method from v1.

use super::{AuthError, Authorization, Binding, TwoStep};
use crate::{client::capabilities::Capabilities, segments::hi::Hitans1};

/// The supported bilateral function in the archived layout.
const FUNCTION: u16 = 900;

/// Restricts negotiation to banks advertising only pre-SCA layouts.
pub(in crate::client::auth) fn only(bank: &Capabilities) -> bool {
    let mut parameters = bank.parameters("HITANS").peekable();
    parameters.peek().is_some() && parameters.all(|s| (1..=5).contains(&s.version()))
}

/// Requires a unique supported method, including across separate segments.
fn select(bank: &Capabilities) -> Result<Hitans1, AuthError> {
    let mut selected = None;
    for seg in bank.parameters("HITANS") {
        if seg.version() != 1 {
            return Err(AuthError::Unsupported(
                "legacy PIN-only login requires HITANS v1 alone",
            ));
        }
        let params = seg.decode_as::<Hitans1>().map_err(AuthError::Decode)?;
        let mut methods = params.methods.iter().filter(|m| m.id.function == FUNCTION);
        let Some(method) = methods.next() else {
            continue;
        };
        if selected.is_some() || methods.next().is_some() {
            return Err(AuthError::Unexpected("ambiguous legacy TAN method"));
        }
        if params.header.max_orders() == 0
            || params.header.min_signatures() > 1
            || method.id.process != 2
        {
            return Err(AuthError::Unsupported(
                "legacy PIN-only login requires single-signature process variant 2",
            ));
        }
        selected = Some(params);
    }
    selected.ok_or(AuthError::NoMethod)
}

impl Authorization {
    /// Whether this dialog is bound to the legacy subset without `HKTAN`.
    pub(in crate::client::auth) fn legacy_pin_only(&self) -> bool {
        matches!(
            self.two_step.as_ref().and_then(|s| s.selected.as_ref()),
            Some(Binding::Legacy(_))
        )
    }

    /// Pins or revalidates the permitted function without changing preferences.
    pub(super) fn bind_legacy(
        &mut self,
        bank: &Capabilities,
        user: &Capabilities,
    ) -> Result<(), AuthError> {
        let allowed = user.allowed_functions().ok_or(AuthError::NoMethod)?;
        if self
            .requested_function()
            .is_some_and(|f| !allowed.contains(&f))
        {
            return Err(AuthError::NoMethod);
        }
        if !allowed.contains(&FUNCTION) || self.requested_function().is_some_and(|f| f != FUNCTION)
        {
            return Err(AuthError::Unsupported(
                "legacy PIN-only login requires security function 900",
            ));
        }
        if self.preferred_medium.is_some() {
            return Err(AuthError::Unsupported(
                "legacy method cannot select a device",
            ));
        }
        let binding = Binding::Legacy(select(bank)?);
        if let Some(old) = self.two_step.as_ref().and_then(|s| s.selected.as_ref())
            && old != &binding
        {
            return Err(AuthError::Unexpected(
                "changed legacy TAN method during initialization",
            ));
        }
        self.two_step = Some(TwoStep {
            function: FUNCTION,
            selected: Some(binding),
            sole_automatic: false,
        });
        Ok(())
    }
}

/// Allows only balance, period turnover and supporting account enquiries.
pub(super) fn check_job(job: &str, required: bool) -> Result<(), AuthError> {
    if required {
        return Err(AuthError::Unsupported(
            "legacy TAN submission is not supported",
        ));
    }
    if !matches!(job, "HKSAL" | "HKCAZ" | "HKKAZ" | "HKSPA" | "HKVMK") {
        return Err(AuthError::Unsupported(
            "not a supported legacy read-only enquiry",
        ));
    }
    Ok(())
}
