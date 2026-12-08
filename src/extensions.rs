//! FinTS 3.0 verification-of-payee and push-registration segment bodies.
//!
//! Use [`decode`] for a single wire segment, or [`decode_parsed`] when reading
//! a message and retaining its segment number and reference. Encode a payload
//! with [`crate::segments::Segment`] or a referenced bank response header.
//!
//! The 4.1 *Messages - Finanzdatenformate* volume (sections A-C) describes
//! embedded DTAUS, DTAZV and SWIFT MT records, not additional 3.0 segments.

use jiff::civil::{Date, Time};

use crate::{
    segments::SegmentPayload,
    wire::{
        ParseError, ParsedSegment,
        writer::{DegWriter, MessageWriter, SegmentWriter, WriteError},
    },
};

pub mod push;
pub mod vop;

/// Maps segment headers to their concrete extension payload types.
macro_rules! extension_types {
    ($($name:ident($ty:path)),+ $(,)?) => {
        /// A recognized FinTS extension payload, selected by its wire header.
        pub enum Extension {
            $(#[doc = concat!("Holds a [`", stringify!($ty), "`] payload.")]
            $name($ty)),+
        }

        impl std::fmt::Debug for Extension {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(Self::$name(_) => f.write_str(<$ty>::TYPE),)+
                }
            }
        }

        impl Extension {
            /// Selects and validates the typed payload of a parsed segment.
            ///
            /// Returns `Ok(None)` if the identifier or version is unknown.
            pub fn decode(seg: &ParsedSegment) -> Result<Option<Self>, DecodeError> {
                match (seg.seg_type(), seg.version()) {
                    $((<$ty>::TYPE, <$ty>::VERSION) => decode_parsed(seg).map(Self::$name).map(Some),)+
                    _ => Ok(None),
                }
            }
        }
    };
}

extension_types! {
    Hkvpp(vop::Hkvpp),
    Hivpp(vop::result::Hivpp),
    Hivpps(vop::parameters::Hivpps),
    Hkvpa(vop::Hkvpa),
    Hivpas(vop::parameters::Hivpas),
    Hkvoo(vop::Hkvoo),
    Hivoo(vop::Hivoo),
    Hivoos(vop::parameters::Hivoos),
    Hkpur(push::Hkpur),
    Hipur(push::Hipur),
    Hipurs(push::Hipurs),
    Hkpua(push::Hkpua),
    Hipua(push::Hipua),
    Hipuas(push::Hipuas),
    Hkprb(push::Hkprb),
    Hiprb(push::Hiprb),
    Hiprbs(push::Hiprbs),
    Hkprl(push::Hkprl),
    Hiprls(push::Hiprls),
}

/// Errors reading a typed extension payload. Values are not logged.
#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    /// The message is not valid FinTS wire data.
    #[error("invalid FinTS wire data")]
    Wire(#[source] ParseError),
    /// The single-segment API received a message of a different size.
    #[error("expected exactly one FinTS segment")]
    SegmentCount,
    /// The header does not select the requested payload definition.
    #[error("unexpected segment type or version")]
    WrongSchema,
    /// The segment does not conform to the selected definition.
    #[error("invalid extension segment body: {0}")]
    Body(#[source] WriteError),
}

/// Reads the fields of a versioned extension segment.
///
/// Call [`decode_parsed`] rather than decoding a body without its header.
pub trait DecodePayload: SegmentPayload + Sized {
    /// Extracts the fields before common header and value validation completes.
    #[doc(hidden)]
    fn decode_body(seg: &ParsedSegment) -> Result<Self, WriteError>;
}

/// Reads exactly one typed payload from original FinTS wire bytes.
pub fn decode<T: DecodePayload>(input: &[u8]) -> Result<T, DecodeError> {
    let segments = crate::parse_message(input).map_err(DecodeError::Wire)?;
    let [seg] = segments.as_slice() else {
        return Err(DecodeError::SegmentCount);
    };
    decode_parsed(seg)
}

/// Decodes a payload from a segment produced by [`crate::parse_message`].
///
/// A segment constructed from raw elements lacks original binary tags and
/// cannot be used to verify the transmitted representation.
pub fn decode_parsed<T: DecodePayload>(seg: &ParsedSegment) -> Result<T, DecodeError> {
    if seg.seg_type() != T::TYPE || seg.version() != T::VERSION {
        return Err(DecodeError::WrongSchema);
    }
    let mut group_index = 0;
    while let Some(group) = seg.deg(group_index) {
        for (index, de) in group.0.iter().enumerate() {
            if (de.0.first() == Some(&b' ') || de.0.last() == Some(&b' '))
                && !seg.is_binary(group_index, index)
            {
                return Err(DecodeError::Body(WriteError::InvalidField("padded text")));
            }
        }
        group_index += 1;
    }
    let payload = T::decode_body(seg).map_err(DecodeError::Body)?;
    let mut scratch = Vec::new();
    MessageWriter::new(&mut scratch)
        .append_segment(T::TYPE, seg.seg_num(), T::VERSION, |out| payload.write(out))
        .map_err(DecodeError::Body)?;
    Ok(payload)
}

/// A bank-local validity deadline in FinTS `tsp` format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Expiry {
    /// Date on which the identifier expires.
    pub date: Date,
    /// Local time when the bank provides a more precise deadline.
    pub time: Option<Time>,
}

impl Expiry {
    /// Decodes a date and optional time, retaining a missing time as such.
    fn read(seg: &ParsedSegment, index: usize) -> Result<Option<Self>, WriteError> {
        let error = WriteError::InvalidField("expiry timestamp");
        let Some(group) = seg.deg(index) else {
            return Ok(None);
        };
        if group.0.is_empty() {
            return Ok(None);
        }
        if group.0.len() > 2 || seg.is_binary(index, 0) || seg.is_binary(index, 1) {
            return Err(error);
        }
        let digits = |v: &[u8], n| v.len() == n && v.iter().all(u8::is_ascii_digit);
        let d = &group.0[0].0;
        if !digits(d, 8) {
            return Err(error);
        }
        let date = Date::strptime("%Y%m%d", d).map_err(|_| error)?;
        let time = seg
            .de(index, 1)
            .filter(|v| !v.is_empty())
            .map(|t| {
                if !digits(t, 6) || t[4] > b'5' {
                    return Err(error);
                }
                Time::strptime("%H%M%S", t).map_err(|_| error)
            })
            .transpose()?;
        Ok(Some(Self { date, time }))
    }

    /// Writes a timestamp without truncating subsecond precision.
    fn write(&self, out: &mut DegWriter) -> Result<(), WriteError> {
        if self.date.year() < 0 || self.time.is_some_and(|t| t.subsec_nanosecond() != 0) {
            return Err(WriteError::InvalidField("expiry timestamp"));
        }
        out.de(self.date.strftime("%Y%m%d").to_string().as_bytes());
        if let Some(time) = self.time {
            out.de(time.strftime("%H%M%S").to_string().as_bytes());
        }
        Ok(())
    }
}

/// The three common scalar fields of a business parameter segment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JobParameters {
    /// Maximum orders of this type per customer message.
    pub max_jobs: u16,
    /// Minimum number of signatures per order.
    pub min_signatures: u8,
    /// Security class required by the bank.
    pub security_class: u8,
}

impl JobParameters {
    /// Reads the common parameter prefix as three separate scalar groups.
    fn read(seg: &ParsedSegment) -> Result<Self, WriteError> {
        let digit = |index, maximum| match scalar(seg, index)? {
            [b] if (b'0'..=b'0' + maximum).contains(b) => Ok(*b - b'0'),
            _ => Err(WriteError::InvalidField("job parameters")),
        };
        let max = scalar(seg, 0)?;
        if max.len() > 3 || (max.len() > 1 && max[0] == b'0') || !max.iter().all(u8::is_ascii_digit)
        {
            return Err(WriteError::InvalidField("maximum orders"));
        }
        Ok(Self {
            max_jobs: max.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')),
            min_signatures: digit(1, 3)?,
            security_class: digit(2, 4)?,
        })
    }

    /// Writes and validates the parameter prefix.
    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.max_jobs > 999 || self.min_signatures > 3 || self.security_class > 4 {
            return Err(WriteError::InvalidField("job parameters"));
        }
        out.deg().de(self.max_jobs);
        out.deg().de(u16::from(self.min_signatures));
        out.deg().de(u16::from(self.security_class));
        Ok(())
    }
}

/// Reads a required scalar text group without losing the binary/text distinction.
fn scalar(seg: &ParsedSegment, index: usize) -> Result<&[u8], WriteError> {
    optional_scalar(seg, index)?.ok_or(WriteError::InvalidField("missing scalar"))
}

/// Reads an omitted or populated scalar text group, rejecting composites.
fn optional_scalar(seg: &ParsedSegment, index: usize) -> Result<Option<&[u8]>, WriteError> {
    match seg.deg(index).map(|g| g.0.as_slice()) {
        None | Some([]) => Ok(None),
        Some([value]) if !seg.is_binary(index, 0) && !value.0.is_empty() => Ok(Some(&value.0)),
        _ => Err(WriteError::InvalidField("scalar text element")),
    }
}

/// Maps ISO-8859-1 bytes one-to-one to Unicode.
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

/// Rejects trailing groups beyond a segment's schema.
fn end(seg: &ParsedSegment, max_groups: usize) -> Result<(), WriteError> {
    if seg.deg(max_groups).is_some() {
        return Err(WriteError::InvalidField("unexpected group"));
    }
    Ok(())
}
