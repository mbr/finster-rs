//! Mailbox send parameters (`HIPKSS:1`, Messages C.9.10.7 and D).
//!
//! Both lists are mandatory. The optional repetition padding rule in Formals
//! H.1.2 does not apply. Each list item contains an index and label separated
//! by `;`, so a bare `J` or `N` cannot also be a list item.

use crate::{
    business::{Error, check_header, reject_binary},
    wire::{
        ParsedSegment, RawDe,
        writer::{MessageWriter, WireText},
    },
};

/// Verified mailbox parameter layouts.
pub const LAYOUTS: &[(&str, u16)] = &[("HIPKSS", 1)];

/// A bank-defined contact method or subject area.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Choice {
    /// Bank-assigned index from 1 through 99.
    pub index: u8,
    /// Display name, in at most twenty Latin-1 characters.
    pub label: String,
}

/// Bank parameters for sending a mailbox message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Body {
    /// Maximum orders per customer message.
    pub max_orders: u16,
    /// Minimum number of signatures.
    pub min_signatures: u8,
    /// Required signature security class.
    pub security_class: u8,
    /// Whether a contact method may be specified.
    pub permits_contact_method: bool,
    /// Whether formatting controls may be used in the conversation text.
    pub structured_text: bool,
    /// Contact methods advertised by the bank.
    pub contact_methods: Vec<Choice>,
    /// Whether a subject area may be specified.
    pub permits_subject_area: bool,
    /// Subject areas advertised by the bank.
    pub subject_areas: Vec<Choice>,
}

/// Reads canonical unsigned decimal values no wider than three digits.
fn num(bytes: &[u8], max: u16) -> Result<u16, Error> {
    if !(1..=3).contains(&bytes.len())
        || (bytes.len() > 1 && bytes[0] == b'0')
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(Error::Invalid("mailbox numeric syntax"));
    }
    let n = bytes.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0'));
    (n <= max)
        .then_some(n)
        .ok_or(Error::Invalid("mailbox numeric range"))
}

/// Reads a scalar parameter without ignoring group components.
fn scalar(seg: &ParsedSegment, at: usize, max: u16) -> Result<u16, Error> {
    match seg.deg(at).map(|d| d.0.as_slice()) {
        Some([de]) => num(&de.0, max),
        _ => Err(Error::Invalid("mailbox scalar group")),
    }
}

/// Reads a FinTS yes/no flag.
fn flag(de: &RawDe) -> Result<bool, Error> {
    match de.0.as_slice() {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(Error::Invalid("mailbox yes/no flag")),
    }
}

impl Choice {
    /// Checks the index and designation from the contact and subject DEGs.
    fn validate(&self) -> Result<(), Error> {
        if !(1..=99).contains(&self.index)
            || !(1..=20).contains(&self.label.chars().count())
            || self.label.trim_matches(' ') != self.label
            || WireText::an(&self.label).is_err()
        {
            return Err(Error::Invalid("mailbox choice"));
        }
        Ok(())
    }

    /// Reads the flattened `index;designation` data element.
    fn decode(de: &RawDe) -> Result<Self, Error> {
        if de.0.len() > 23 {
            return Err(Error::Invalid("mailbox choice length"));
        }
        let at =
            de.0.iter()
                .position(|b| *b == b';')
                .ok_or(Error::Invalid("missing mailbox index separator"))?;
        let choice = Self {
            index: num(&de.0[..at], 99)? as u8,
            label: de.0[at + 1..].iter().copied().map(char::from).collect(),
        };
        choice.validate()?;
        Ok(choice)
    }
}

/// Requires at least one entry on each side of the separating flag.
fn list_size(n: usize) -> Result<(), Error> {
    (1..=99)
        .contains(&n)
        .then_some(())
        .ok_or(Error::Invalid("mailbox choice count"))
}

impl Body {
    /// Reads the versioned segment and rejects missing or ambiguous boundaries.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        if !LAYOUTS.contains(&(seg.seg_type(), seg.version())) {
            return Err(Error::Unsupported);
        }
        check_header(seg.seg_type(), seg.seg_num(), seg.reference())?;
        reject_binary(seg)?;
        let Some([contact, structured, rest @ ..]) = seg.deg(3).map(|d| d.0.as_slice()) else {
            return Err(Error::Invalid("missing mailbox parameters"));
        };
        if seg.deg(4).is_some() || !(3..=199).contains(&rest.len()) {
            return Err(Error::Invalid("mailbox parameter shape"));
        }
        let at = rest
            .iter()
            .position(|de| flag(de).is_ok())
            .ok_or(Error::Invalid("missing subject permission"))?;
        let list = |des: &[RawDe]| {
            list_size(des.len())?;
            des.iter()
                .map(Choice::decode)
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(Self {
            max_orders: scalar(seg, 0, 999)?,
            min_signatures: scalar(seg, 1, 3)? as u8,
            security_class: scalar(seg, 2, 4)? as u8,
            permits_contact_method: flag(contact)?,
            structured_text: flag(structured)?,
            contact_methods: list(&rest[..at])?,
            permits_subject_area: flag(&rest[at])?,
            subject_areas: list(&rest[at + 1..])?,
        })
    }

    /// Writes a complete parameter segment referring to the customer request.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        check_header("HIPKSS", number, reference)?;
        if self.max_orders > 999 || self.min_signatures > 3 || self.security_class > 4 {
            return Err(Error::Invalid("mailbox order parameters"));
        }
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        let mut seg = writer
            .segment_with_reference(
                "HIPKSS",
                number,
                1,
                reference.ok_or(Error::Invalid("missing reference"))?,
            )
            .map_err(|_| Error::Invalid("mailbox header"))?;
        seg.deg().de(self.max_orders);
        seg.deg().de(u16::from(self.min_signatures));
        seg.deg().de(u16::from(self.security_class));
        let mut group = seg.deg();
        let yn = |b| if b { b"J".as_slice() } else { b"N".as_slice() };
        group.de(yn(self.permits_contact_method));
        for (flag, list) in [
            (self.structured_text, &self.contact_methods),
            (self.permits_subject_area, &self.subject_areas),
        ] {
            group.de(yn(flag));
            list_size(list.len())?;
            for choice in list {
                choice.validate()?;
                let text = format!("{};{}", choice.index, choice.label);
                group.de(WireText::an(&text).map_err(|_| Error::Invalid("mailbox choice text"))?);
            }
        }
        drop(seg);
        Ok(bytes)
    }
}
