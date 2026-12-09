//! Version-specific business bodies derived from the bundled FinTS 3.0 tables.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] on segments obtained from
//! [`crate::parse_message`] to preserve binary framing. Catalog decoders and
//! concrete encoders enforce the GV table's `Bezugssegment` declaration. They
//! check presence, not whether the number identifies the correct segment.

use thiserror::Error;

use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    serde::value::{Element, Group},
    wire::writer::MessageWriter,
};

/// Maps the common BPD prefix to its three separate groups.
fn job_groups(job: JobParameters) -> [Group; 3] {
    [
        job.max_orders().to_string(),
        job.min_signatures().to_string(),
        job.security_class.to_string(),
    ]
    .map(|s| Group(vec![Element::Text(s)]))
}

/// Reads the three scalar groups before a job-specific parameter group.
fn parse_job_groups(groups: &[Group]) -> Result<JobParameters, CatalogError> {
    let [max, signatures, class] = groups else {
        return Err(CatalogError);
    };
    fn scalar(group: &Group) -> Result<&str, CatalogError> {
        match &group.0[..] {
            [Element::Text(s)] => Ok(s),
            _ => Err(CatalogError),
        }
    }
    let max = scalar(max)?;
    if !(1..=3).contains(&max.len())
        || (max.len() > 1 && max.starts_with('0'))
        || !max.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(CatalogError);
    }
    let [sig @ b'0'..=b'3'] = scalar(signatures)?.as_bytes() else {
        return Err(CatalogError);
    };
    JobParameters::new(
        max.parse().map_err(|_| CatalogError)?,
        sig - b'0',
        scalar(class)?.parse().map_err(|_| CatalogError)?,
    )
    .map_err(|_| CatalogError)
}

mod bpd;
pub mod parameters;
pub mod retention;
pub mod sepa;
pub mod turnover;

/// Indicates that a known layout has invalid fields or framing.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("invalid business segment field or framing")]
pub struct CatalogError;

/// Frames a concrete catalog payload with the table's reference policy.
fn encode<P: SegmentPayload>(
    payload: &P,
    number: u16,
    reference: Option<u16>,
) -> Result<Vec<u8>, CatalogError> {
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(number, reference, payload)
        .map_err(|_| CatalogError)?;
    Ok(out)
}

/// Defines distinct wire identities for layouts sharing a body codec.
macro_rules! layouts {
    (reference = $required:literal; $($name:ident, $id:literal, $ver:literal, $body:ty;)+) => {
        $(#[doc = concat!("Payload for `", $id, "` version ", stringify!($ver), ".")]
        #[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name(#[doc = "Business fields in wire order."] pub $body);
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn accepts_reference(reference: Option<u16>) -> bool { reference.is_some() == $required }
        }
        impl $name {
            /// Encodes the body with its checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, CatalogError> {
                super::encode(self, number, reference)
            }
        })+
    };
}
use layouts;
