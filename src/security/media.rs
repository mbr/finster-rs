//! Encodes and decodes TAN media inventories and reader information (C.3.1).

use super::{ParameterHeader, SecurityError, groups, number, shape, text};
use crate::wire::{ParsedSegment, writer::MessageWriter};

pub mod medium;
pub mod reader;

/// Selection by activation state, independent of the wire version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection {
    /// All media.
    All,
    /// Currently active media.
    Active,
    /// Media available for activation.
    Available,
}

impl Selection {
    /// Returns the code from the applicable element version.
    fn code(self, version: u16) -> u16 {
        match (self, version <= 2) {
            (Self::All, _) => 0,
            (Self::Active, true) | (Self::Available, false) => 2,
            (Self::Available, true) => 3,
            (Self::Active, false) => 1,
        }
    }
}

/// Returns the permitted inventory filters for this segment version.
fn classes(version: u16) -> &'static str {
    if version == 5 { "ALGMSB" } else { "ALGMS" }
}

/// A customer request, bank reply, or bank parameter segment for media management.
pub enum Media {
    /// Selects media by activation state and, from version four, class.
    Request {
        /// Segment version.
        version: u16,
        /// Activation state filter.
        selection: Selection,
        /// Single class code, including `A` for all classes.
        class: Option<char>,
    },
    /// Advertises limits for inventory requests.
    Parameters {
        /// Segment version.
        version: u16,
        /// Common business parameter fields.
        header: ParameterHeader,
    },
    /// Returns the parallel-use policy and matching media.
    Inventory {
        /// Segment version.
        version: u16,
        /// Parallel-use code from the TAN-Einsatzoption dictionary entry.
        usage: u16,
        /// Zero to 99 media in wire order.
        entries: Vec<medium::Medium>,
    },
    /// Reader feature exchange.
    Reader(reader::Reader),
}

/// Decodes a single inventory or reader segment.
pub fn decode(s: &ParsedSegment) -> Result<Media, SecurityError> {
    let version = s.version();
    if matches!(s.seg_type(), "HKHSI" | "HIHSI" | "HIHSIS") {
        return reader::decode(s).map(Media::Reader);
    }
    if !(1..=5).contains(&version) {
        return Err(SecurityError::Unsupported);
    }
    check_reference(s.seg_type(), s.reference())?;
    match s.seg_type() {
        "HKTAB" => {
            let count = if version >= 4 { 2 } else { 1 };
            groups(s, count, count)?;
            shape(s, 0, 1, 1)?;
            let code = number(s, 0, 0, 1)?;
            let selection = [Selection::All, Selection::Active, Selection::Available]
                .into_iter()
                .find(|sel| u32::from(sel.code(version)) == code)
                .ok_or(SecurityError::Field("media selection"))?;
            let class = if version >= 4 {
                shape(s, 1, 1, 1)?;
                Some(
                    text(s, 1, 0, 1)?
                        .chars()
                        .next()
                        .filter(|c| classes(version).contains(*c))
                        .ok_or(SecurityError::Field("media class"))?,
                )
            } else {
                None
            };
            Ok(Media::Request {
                version,
                selection,
                class,
            })
        }
        "HITABS" => {
            groups(s, 3, 3)?;
            Ok(Media::Parameters {
                version,
                header: ParameterHeader::decode(s)?,
            })
        }
        "HITAB" => {
            groups(s, 1, 100)?;
            shape(s, 0, 1, 1)?;
            let usage = number(s, 0, 0, 1)?;
            if usage > 2 {
                return Err(SecurityError::Field("media usage"));
            }
            let entries = (1..100)
                .take_while(|&g| s.deg(g).is_some())
                .map(|g| medium::decode(s, g))
                .collect::<Result<_, _>>()?;
            Ok(Media::Inventory {
                version,
                usage: usage as u16,
                entries,
            })
        }
        _ => Err(SecurityError::Unsupported),
    }
}

/// Enforces the direction-specific reference without assuming dialog context.
fn check_reference(kind: &str, reference: Option<u16>) -> Result<(), SecurityError> {
    match (kind, reference) {
        ("HKTAB", Some(_)) | ("HITABS" | "HITAB", None) => {
            Err(SecurityError::Field("segment reference"))
        }
        _ => Ok(()),
    }
}

impl Media {
    /// Appends a media segment using the supplied sequence number and reference.
    pub fn write(
        &self,
        w: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), SecurityError> {
        let (kind, version) = match self {
            Self::Reader(r) => return r.write(w, number, reference),
            Self::Request { version, .. } => ("HKTAB", *version),
            Self::Parameters { version, .. } => ("HITABS", *version),
            Self::Inventory { version, .. } => ("HITAB", *version),
        };
        if !(1..=5).contains(&version) {
            return Err(SecurityError::Unsupported);
        }
        check_reference(kind, reference)?;
        match self {
            Self::Request { class, .. } => {
                let valid = match class {
                    None => version <= 3,
                    Some(c) => version >= 4 && classes(version).contains(*c),
                };
                if !valid {
                    return Err(SecurityError::Field("media class"));
                }
            }
            Self::Inventory { usage, entries, .. } => {
                if *usage > 2 || entries.len() > 99 {
                    return Err(SecurityError::Field("media inventory"));
                }
                for entry in entries {
                    entry.validate(version)?;
                }
            }
            Self::Parameters { header, .. } => header.validate().map_err(SecurityError::Write)?,
            _ => {}
        }
        let mut s = match reference {
            Some(r) => w.segment_with_reference(kind, number, version, r),
            None => w.segment(kind, number, version),
        }
        .map_err(SecurityError::Write)?;
        match self {
            Self::Request {
                selection, class, ..
            } => {
                s.deg().de(selection.code(version));
                if let Some(c) = class {
                    s.deg().de([*c as u8].as_slice());
                }
            }
            Self::Inventory { usage, entries, .. } => {
                s.deg().de(*usage);
                for entry in entries {
                    entry.write(version, &mut s.deg())?;
                }
            }
            Self::Parameters { header, .. } => {
                header.write(&mut s).map_err(SecurityError::Write)?
            }
            Self::Reader(_) => unreachable!(),
        }
        Ok(())
    }
}
