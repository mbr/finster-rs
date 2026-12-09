//! Maps flattened method fields to typed Serde elements.

use std::{iter::Peekable, vec::IntoIter};

use crate::{
    serde::value::Element,
    wire::writer::{WireText, WriteError},
};

/// A canonical numeric range.
pub(super) struct Num<const MIN: u16, const MAX: u16>;

/// A bounded Latin-1 text element.
pub(super) struct An<const MAX: usize>;

/// A positional optional field, possibly truncated at end of group.
pub(super) struct Opt<C>(std::marker::PhantomData<C>);

/// A FinTS yes/no flag.
pub(super) struct Flag;

/// A coded value whose middle digit is reserved.
pub(crate) struct ZeroOrTwo;

/// A two-digit initialization mode.
pub(super) struct Mode;

/// Remaining fields, with lookahead for optional positional elements.
pub(crate) type Slots = Peekable<IntoIter<Element>>;

/// Converts a fixed layout independently of the segment reader and writer.
pub(crate) trait Elements {
    /// Typed domain value occupying the slots.
    type Value;
    /// Consumes the value's slots.
    fn take(slots: &mut Slots) -> Result<Self::Value, WriteError>;
    /// Appends the value's slots, including placeholders.
    fn put(value: &Self::Value, slots: &mut Vec<Element>) -> Result<(), WriteError>;
}

/// Consumes a mandatory text slot, rejecting binary framing and omission.
fn text(slots: &mut Slots) -> Result<String, WriteError> {
    match slots.next() {
        Some(Element::Text(s)) => Ok(s),
        _ => Err(WriteError::InvalidField("parameter text")),
    }
}

/// Checks the unpadded Latin-1 text repertoire and scalar length.
fn check_text(s: &str, max: usize) -> Result<(), WriteError> {
    if s.trim_matches(' ') != s {
        return Err(WriteError::InvalidField("parameter text"));
    }
    WireText::an_required(s, max, "parameter text").map(|_| ())
}

impl<const MAX: usize> Elements for An<MAX> {
    type Value = String;
    fn take(slots: &mut Slots) -> Result<String, WriteError> {
        let s = text(slots)?;
        check_text(&s, MAX)?;
        Ok(s)
    }
    fn put(value: &String, slots: &mut Vec<Element>) -> Result<(), WriteError> {
        check_text(value, MAX)?;
        slots.push(Element::Text(value.clone()));
        Ok(())
    }
}

impl<const MIN: u16, const MAX: u16> Elements for Num<MIN, MAX> {
    type Value = u16;
    fn take(slots: &mut Slots) -> Result<u16, WriteError> {
        let s = text(slots)?;
        s.parse::<u16>()
            .ok()
            .filter(|n| (MIN..=MAX).contains(n) && n.to_string() == s)
            .ok_or(WriteError::InvalidField("parameter number"))
    }
    fn put(value: &u16, slots: &mut Vec<Element>) -> Result<(), WriteError> {
        if !(MIN..=MAX).contains(value) {
            return Err(WriteError::InvalidField("parameter number"));
        }
        slots.push(Element::Text(value.to_string()));
        Ok(())
    }
}

impl<C: Elements> Elements for Opt<C> {
    type Value = Option<C::Value>;
    fn take(slots: &mut Slots) -> Result<Self::Value, WriteError> {
        if matches!(slots.peek(), None | Some(Element::Omitted)) {
            slots.next();
            Ok(None)
        } else {
            C::take(slots).map(Some)
        }
    }
    fn put(value: &Self::Value, slots: &mut Vec<Element>) -> Result<(), WriteError> {
        if let Some(value) = value {
            C::put(value, slots)
        } else {
            slots.push(Element::Omitted);
            Ok(())
        }
    }
}

/// Maps a closed set of scalar codes without accepting alternate spellings.
macro_rules! codes {
    ($codec:ty, $value:ty, $($num:literal => $wire:literal),+) => {
        impl Elements for $codec {
            type Value = $value;
            fn take(slots: &mut Slots) -> Result<$value, WriteError> {
                match text(slots)?.as_str() {
                    $($wire => Ok($num),)+
                    _ => Err(WriteError::InvalidField("parameter code")),
                }
            }
            fn put(value: &$value, slots: &mut Vec<Element>) -> Result<(), WriteError> {
                let code = [$(($num, $wire)),+].into_iter()
                    .find_map(|(n, s)| (n == *value).then_some(s))
                    .ok_or(WriteError::InvalidField("parameter code"))?;
                slots.push(Element::Text(code.into()));
                Ok(())
            }
        }
    };
}
codes!(Flag, bool, true => "J", false => "N");
codes!(ZeroOrTwo, u16, 0 => "0", 2 => "2");
codes!(Mode, u16, 0 => "00", 1 => "01", 2 => "02");
