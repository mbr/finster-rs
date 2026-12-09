//! Exchanges complete FinTS wire messages without interpreting their segments.

use std::future::Future;

#[cfg(feature = "https")]
pub mod https;

/// Exchanges a single request with a configured endpoint.
pub trait Transport {
    /// Describes failures at this transport's boundary.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Sends raw wire bytes once and returns the raw reply, without framing.
    ///
    /// An error does not imply the bank failed to process the request.
    fn exchange(&self, request: &[u8])
    -> impl Future<Output = Result<Vec<u8>, Self::Error>> + Send;
}
