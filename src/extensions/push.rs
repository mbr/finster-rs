//! Registration and management of real-time push services (FinTS 3.0, B.2.3).
//!
//! Bank-advertised permissions, continuation points and token lifetime depend on
//! dialog state; the payload codecs validate only segment-local constraints.

mod codec;

use sec::Secret;

use super::{Expiry, end, latin1, optional_scalar, scalar, validated};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Identifies a registered product and its installation.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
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

/// Writes a required bounded text element as its own group.
fn text(
    seg: &mut SegmentWriter,
    value: &str,
    max: usize,
    field: &'static str,
) -> Result<(), WriteError> {
    seg.deg().de(WireText::an_required(value, max, field)?);
    Ok(())
}

impl Product {
    /// Reads the four product fields preceding an optional registration list.
    fn read(seg: &ParsedSegment) -> Result<Self, WriteError> {
        Ok(Self {
            name: latin1(scalar(seg, 0)?),
            version: latin1(scalar(seg, 1)?),
            manufacturer: latin1(scalar(seg, 2)?),
            system_name: latin1(scalar(seg, 3)?),
        })
    }

    /// Writes each identifying field as a separate group.
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        text(seg, &self.name, 25, "product name")?;
        text(seg, &self.version, 5, "product version")?;
        text(seg, &self.manufacturer, 35, "manufacturer")?;
        text(seg, &self.system_name, 32, "system name")
    }
}

/// Validates a service code (including `INFO`, excluding automatic `HKTAN`).
fn service(code: &str) -> Result<WireText<'_>, WriteError> {
    if code.trim_matches(' ') == "HKTAN" {
        return Err(WriteError::InvalidField("automatic push service"));
    }
    WireText::an_required(code, 5, "push service")
}

/// Checks the common repetition bound for registered services.
fn count(services: &[String], min: usize) -> Result<(), WriteError> {
    if (min..=99).contains(&services.len()) {
        Ok(())
    } else {
        Err(WriteError::InvalidField("service count"))
    }
}

/// Reads the repeated scalar groups at the end of a payload.
fn read_services(seg: &ParsedSegment, start: usize) -> Result<Vec<String>, WriteError> {
    end(seg, start + 99)?;
    let fields = (start..).take_while(|&i| seg.deg(i).is_some());
    service_list(fields.map(|i| optional_scalar(seg, i)))
}

/// Writes each registered service as a separate scalar group.
fn write_services(seg: &mut SegmentWriter, codes: &[String], min: usize) -> Result<(), WriteError> {
    count(codes, min)?;
    for code in codes {
        seg.deg().de(service(code)?);
    }
    Ok(())
}

/// Accepts optional unshortened service tails but not holes in a list.
fn service_list<'a>(
    fields: impl Iterator<Item = Result<Option<&'a [u8]>, WriteError>>,
) -> Result<Vec<String>, WriteError> {
    let mut codes = Vec::new();
    let mut omitted = false;
    for field in fields {
        match field? {
            None => omitted = true,
            Some(_) if omitted => return Err(WriteError::InvalidField("gap in push services")),
            Some(code) => codes.push(latin1(code)),
        }
    }
    Ok(codes)
}

/// Reads a non-binary, nonempty component of a compound group.
fn component(seg: &ParsedSegment, group: usize, index: usize) -> Result<&[u8], WriteError> {
    seg.de(group, index)
        .filter(|b| !b.is_empty() && !seg.is_binary(group, index))
        .ok_or(WriteError::InvalidField("push group component"))
}

/// Requests registration of an installation for one or more services.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkpur1 {
    /// Product to register.
    pub product: Product,
    /// Requested service codes.
    pub services: Vec<String>,
}

impl SegmentPayload for Hkpur1 {
    const TYPE: &'static str = "HKPUR";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.product.write(seg)?;
        write_services(seg, &self.services, 1)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            Ok(Self {
                product: Product::read(seg)?,
                services: read_services(seg, 4)?,
            })
        })
    }
}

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
impl SegmentPayload for Hipur1 {
    const TYPE: &'static str = "HIPUR";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        text(seg, self.token.reveal(), 80, "push token")?;
        if let Some(expiry) = &self.expiry {
            expiry.write(&mut seg.deg())?;
        } else {
            seg.deg();
        }
        write_services(seg, &self.services, 1)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || Self::read(seg))
    }
}
impl Hipur1 {
    /// Reads the registration fields common to new and updated registrations.
    fn read(seg: &ParsedSegment) -> Result<Self, WriteError> {
        Ok(Self {
            token: Secret::new(latin1(scalar(seg, 0)?)),
            expiry: Expiry::read(seg, 1)?,
            services: read_services(seg, 2)?,
        })
    }
}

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
impl SegmentPayload for Hkpua1 {
    const TYPE: &'static str = "HKPUA";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        text(seg, self.token.reveal(), 80, "push token")?;
        for (val, max, label) in [
            (&self.name, 25, "product name"),
            (&self.version, 5, "product version"),
            (&self.manufacturer, 35, "manufacturer"),
        ] {
            if let Some(value) = val {
                text(seg, value, max, label)?
            } else {
                seg.deg();
            }
        }
        text(seg, &self.system_name, 32, "system name")?;
        write_services(seg, &self.services, 0)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            Ok(Self {
                token: Secret::new(latin1(scalar(seg, 0)?)),
                name: optional_scalar(seg, 1)?.map(latin1),
                version: optional_scalar(seg, 2)?.map(latin1),
                manufacturer: optional_scalar(seg, 3)?.map(latin1),
                system_name: latin1(scalar(seg, 4)?),
                services: read_services(seg, 5)?,
            })
        })
    }
}

/// Reports the resulting registration after an update.
#[derive(Clone, Debug)]
pub enum Hipua1 {
    /// The installation has no remaining registrations and no token.
    Deregistered,
    /// Updated token and the nonempty set of registered services.
    Registered(Hipur1),
}
impl SegmentPayload for Hipua1 {
    const TYPE: &'static str = "HIPUA";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        match self {
            Self::Deregistered => Ok(()),
            Self::Registered(value) => value.write(seg),
        }
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            if optional_scalar(seg, 0)?.is_none() {
                if Expiry::read(seg, 1)?.is_some() || !read_services(seg, 2)?.is_empty() {
                    return Err(WriteError::InvalidField("registration without token"));
                }
                Ok(Self::Deregistered)
            } else {
                Hipur1::read(seg).map(Self::Registered)
            }
        })
    }
}

/// Reads a positive canonical FinTS `num` bounded by its wire width.
fn positive(bytes: &[u8], width: usize) -> Result<u16, WriteError> {
    if bytes.is_empty()
        || bytes.len() > width
        || bytes[0] == b'0'
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(WriteError::InvalidField("push quantity"));
    }
    Ok(bytes.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')))
}

/// Requests a page of registered products.
#[derive(Clone, Debug, Default, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkprb1 {
    /// Maximum entries, only if the bank permits this request parameter.
    #[serde(with = "super::PageSize")]
    pub max_entries: Option<u16>,
    /// Continuation point previously returned by the bank.
    #[serde(with = "super::OptionalText::<35>")]
    pub continuation: Option<String>,
}
impl SegmentPayload for Hkprb1 {
    const TYPE: &'static str = "HKPRB";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if let Some(n) = self.max_entries {
            if !(1..=9999).contains(&n) {
                return Err(WriteError::InvalidField("max entries"));
            }
            seg.deg().de(n);
        } else if self.continuation.is_some() {
            seg.deg();
        }
        if let Some(c) = &self.continuation {
            text(seg, c, 35, "continuation")?
        }
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 2)?;
            Ok(Self {
                max_entries: optional_scalar(seg, 0)?
                    .map(|b| positive(b, 4))
                    .transpose()?,
                continuation: optional_scalar(seg, 1)?.map(latin1),
            })
        })
    }
}

/// Reports one registered product in a listing.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hiprb1 {
    /// Product information from the registry.
    pub product: Product,
}
impl SegmentPayload for Hiprb1 {
    const TYPE: &'static str = "HIPRB";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.product.write(seg)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 4)?;
            Ok(Self {
                product: Product::read(seg)?,
            })
        })
    }
}

/// Requests removal of a named installation.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkprl1 {
    /// Name of the registered customer system to remove.
    #[serde(with = "super::Bounded::<32>")]
    pub system_name: String,
}
impl SegmentPayload for Hkprl1 {
    const TYPE: &'static str = "HKPRL";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        text(seg, &self.system_name, 32, "system name")
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 1)?;
            Ok(Self {
                system_name: latin1(scalar(seg, 0)?),
            })
        })
    }
}

/// Advertises push connection details and registrable services.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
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

/// Checks the transport scheme and presence of an authority without resolving it.
fn endpoint(url: &str) -> Result<WireText<'_>, WriteError> {
    let value = WireText::an_required(url, 256, "push URL")?;
    let (scheme, address) = url
        .trim_matches(' ')
        .split_once("://")
        .ok_or(WriteError::InvalidField("push URL"))?;
    if !(scheme.eq_ignore_ascii_case("wss") || scheme.eq_ignore_ascii_case("https"))
        || address
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default()
            .is_empty()
        || address.contains(' ')
    {
        return Err(WriteError::InvalidField("push URL"));
    }
    Ok(value)
}

/// Decodes the two wire values of a FinTS `jn`.
fn yes_no(b: &[u8]) -> Result<bool, WriteError> {
    match b {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(WriteError::InvalidField("push flag")),
    }
}

/// Encodes a boolean using FinTS `jn`.
fn flag(value: bool) -> &'static [u8] {
    if value { b"J" } else { b"N" }
}

impl SegmentPayload for Hipurs1 {
    const TYPE: &'static str = "HIPURS";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(seg);
        if !(1..=99).contains(&self.polling_delay) {
            return Err(WriteError::InvalidField("polling delay"));
        }
        count(&self.services, 0)?;
        let mut group = seg.deg();
        group
            .de(endpoint(&self.websocket_url)?)
            .de(u16::from(self.polling_delay))
            .de(flag(self.use_user_id));
        for code in &self.services {
            group.de(service(code)?);
        }
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 4)?;
            let g = seg
                .deg(3)
                .ok_or(WriteError::InvalidField("registration parameters"))?;
            if !(3..=102).contains(&g.0.len()) {
                return Err(WriteError::InvalidField("registration parameters"));
            }
            Ok(Self {
                job: JobParameters::read(seg)?,
                websocket_url: latin1(component(seg, 3, 0)?),
                polling_delay: positive(component(seg, 3, 1)?, 2)? as u8,
                use_user_id: yes_no(component(seg, 3, 2)?)?,
                services: service_list(g.0.iter().enumerate().skip(3).map(|(i, de)| {
                    if seg.is_binary(3, i) {
                        return Err(WriteError::InvalidField("push service"));
                    }
                    Ok((!de.0.is_empty()).then_some(de.0.as_slice()))
                }))?,
            })
        })
    }
}

/// Advertises listing constraints, including whether page size can be chosen.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(into = "super::Bpd<bool>", try_from = "super::Bpd<bool>")]
pub struct Hiprbs1 {
    /// Common bank job constraints.
    pub job: JobParameters,
    /// Whether the client may specify the maximum entries per page.
    pub allow_max_entries: bool,
}
impl SegmentPayload for Hiprbs1 {
    const TYPE: &'static str = "HIPRBS";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.job.write(seg);
        seg.deg().de(flag(self.allow_max_entries));
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 4)?;
            Ok(Self {
                job: JobParameters::read(seg)?,
                allow_max_entries: yes_no(scalar(seg, 3)?)?,
            })
        })
    }
}

/// Defines a push BPD payload containing only the common bank parameters.
macro_rules! common_bpd {
    ($name:ident, $id:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common bank job constraints.
            pub job: JobParameters,
        }
        impl SegmentPayload for $name {
            const TYPE: &'static str = $id;
            fn accepts_reference(_: Option<u16>) -> bool {
                true
            }
            const VERSION: u16 = 1;
            fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
                self.job.write(seg);
                Ok(())
            }

            type DecodeError = WriteError;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                validated(seg, || {
                    end(seg, 3)?;
                    Ok(Self {
                        job: JobParameters::read(seg)?,
                    })
                })
            }
        }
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
