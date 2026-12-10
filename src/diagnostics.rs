//! Records wire exchanges without exposing payloads in ordinary diagnostics.

use std::ffi::OsStr;

use base64::{display::Base64Display, engine::general_purpose::STANDARD};

use crate::transport::Transport;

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
