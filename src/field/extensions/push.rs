//! Registration and management of real-time push services (FinTS 3.0, B.2.3).
//!
//! Bank-advertised permissions, continuation points and token lifetime depend on
//! dialog state; the payload codecs validate only segment-local constraints.

mod codec;

use serde::{Deserialize, Serialize};

/// Identifies a registered product and its installation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Product {
    /// User-facing product name (not a DK registration number).
    #[serde(with = "super::Bounded::<25>")]
    pub name: String,
    /// Installed product version.
    #[serde(with = "super::Bounded::<5>")]
    pub version: String,
    /// Product manufacturer's name.
    #[serde(with = "super::Bounded::<35>")]
    pub manufacturer: String,
    /// User-assigned installation name, unique within the customer's products.
    #[serde(with = "super::Bounded::<32>")]
    pub system_name: String,
}
