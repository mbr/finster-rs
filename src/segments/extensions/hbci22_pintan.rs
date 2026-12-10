//! HBCI 2.2 PIN/TAN management payloads (SIZ/GAD v1.01, VI.6).
//!
//! These layouts describe individual segments, not a dialog or a security
//! procedure. Reference validation checks presence, not the referenced job.

/// Binds a version-one payload to its wire prefix's reference policy.
macro_rules! layout {
    ($name:ident, $id:literal, $referenced:literal) => {
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 1;

            fn accepts_reference(reference: Option<u16>) -> bool {
                reference.is_some() == $referenced
            }
        }
    };
}

pub mod di;
pub mod dk;
