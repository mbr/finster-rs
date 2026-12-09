//! Registration and management of real-time push services (FinTS 3.0, B.2.3).
//!
//! Bank-advertised permissions, continuation points and token lifetime depend on
//! dialog state; the payload codecs validate only segment-local constraints.

mod codec;

use sec::Secret;
use serde::{Deserialize, Serialize};

use super::Expiry;
use crate::field::job::JobParameters;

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

/// Requests registration of an installation for one or more services.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkpur1 {
    /// Product to register.
    pub product: Product,
    /// Requested service codes.
    pub services: Vec<String>,
}
extension_payload!(Hkpur1, "HKPUR");

/// Reports a successful registration with its bearer credential.
#[derive(Clone, Debug)]
pub struct Hipur1 {
    /// Password for the registered push connection.
    pub token: Secret<String>,
    /// Token expiry, absent for an unlimited lifetime.
    pub expiry: Option<Expiry>,
    /// Registered service codes.
    pub services: Vec<String>,
}
extension_payload!(Hipur1, "HIPUR");

/// Replaces a product's registrations or requests deregistration.
#[derive(Clone, Debug)]
pub struct Hkpua1 {
    /// Existing push token.
    pub token: Secret<String>,
    /// Updated product name.
    pub name: Option<String>,
    /// Updated version.
    pub version: Option<String>,
    /// Updated manufacturer.
    pub manufacturer: Option<String>,
    /// Installation to update.
    pub system_name: String,
    /// Complete replacement list; empty deregisters this installation.
    pub services: Vec<String>,
}
extension_payload!(Hkpua1, "HKPUA");

/// Reports the resulting registration after an update.
#[derive(Clone, Debug)]
pub enum Hipua1 {
    /// The installation has no remaining registrations and no token.
    Deregistered,
    /// Updated token and the nonempty set of registered services.
    Registered(Hipur1),
}
extension_payload!(Hipua1, "HIPUA");

/// Requests a page of registered products.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Hkprb1 {
    /// Maximum entries, only if the bank permits this request parameter.
    #[serde(with = "super::PageSize")]
    pub max_entries: Option<u16>,
    /// Continuation point previously returned by the bank.
    #[serde(with = "super::OptionalText::<35>")]
    pub continuation: Option<String>,
}
extension_payload!(Hkprb1, "HKPRB");

/// Reports one registered product in a listing.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Hiprb1 {
    /// Product information from the registry.
    pub product: Product,
}
extension_payload!(Hiprb1, "HIPRB");

/// Requests removal of a named installation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Hkprl1 {
    /// Name of the registered customer system to remove.
    #[serde(with = "super::Bounded::<32>")]
    pub system_name: String,
}
extension_payload!(Hkprl1, "HKPRL");

/// Advertises push connection details and registrable services.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "super::Bpd<crate::serde::value::Group>")]
pub struct Hipurs1 {
    /// Common bank job constraints.
    pub job: JobParameters,
    /// Service endpoint including the scheme.
    pub websocket_url: String,
    /// Delay in seconds before fallback polling is permitted.
    pub polling_delay: u8,
    /// Whether credentials include the FinTS user ID.
    pub use_user_id: bool,
    /// Service codes offered for explicit registration.
    pub services: Vec<String>,
}
extension_payload!(Hipurs1, "HIPURS");

/// Advertises listing constraints, including whether page size can be chosen.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(into = "super::Bpd<bool>", try_from = "super::Bpd<bool>")]
pub struct Hiprbs1 {
    /// Common bank job constraints.
    pub job: JobParameters,
    /// Whether the client may specify the maximum entries per page.
    pub allow_max_entries: bool,
}
extension_payload!(Hiprbs1, "HIPRBS");

/// Defines a push BPD payload containing only the common bank parameters.
macro_rules! common_bpd {
    ($name:ident, $id:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common bank job constraints.
            pub job: JobParameters,
        }
        extension_payload!($name, $id);
    };
}
common_bpd!(
    Hipuas1,
    "HIPUAS",
    "Advertises support for updating a push registration."
);
common_bpd!(
    Hiprls1,
    "HIPRLS",
    "Advertises support for removing a push registration."
);
