//! Records wire exchanges without exposing payloads in ordinary diagnostics.

use std::{collections::HashSet, ffi::OsStr};

use base64::{display::Base64Display, engine::general_purpose::STANDARD};

use crate::transport::Transport;

/// Tracks nonstandard informational codes already reported in one dialog.
#[derive(Default)]
pub(crate) struct FeedbackWarnings(HashSet<String>);

impl FeedbackWarnings {
    /// Reports each four-digit class-1 code once, without any bank-provided prose.
    pub(crate) fn observe(&mut self, code: &str) {
        if code.starts_with('1') && !self.0.contains(code) {
            self.0.insert(code.to_owned());
            tracing::warn!(
                code,
                "Received a FinTS 4 informational code class in a FinTS 3.0 reply; not an acknowledgment"
            );
        }
    }
}

/// Exchanges a complete message, recording replies before any protocol parsing.
pub(crate) async fn exchange<T: Transport>(
    transport: &T,
    request: &[u8],
) -> Result<Vec<u8>, T::Error> {
    record("request", request);
    let reply = transport.exchange(request).await?;
    record("response", &reply);
    Ok(reply)
}

/// Emits exact, reversible bytes only with both the sensitive target and opt-in.
fn record(direction: &'static str, bytes: &[u8]) {
    tracing::debug!(direction, wire_bytes = bytes.len(), "FinTS wire exchange");
    if tracing::enabled!(target: "finster::raw", tracing::Level::TRACE)
        && std::env::var_os("FINSTER_TRACE_RAW").as_deref() == Some(OsStr::new("1"))
    {
        tracing::trace!(target: "finster::raw", direction, wire_bytes = bytes.len(),
            wire_base64 = %Base64Display::new(bytes, &STANDARD), "raw FinTS message");
    }
}
