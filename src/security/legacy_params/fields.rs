//! Reads and writes elements in the flattened parameter group.

use super::SecurityError;
use crate::{
    security::{number, text},
    wire::{
        ParsedSegment,
        writer::{DegWriter, WireText, WriteError},
    },
};

/// Tracks the next element within the parameter DEG.
pub(super) struct Input<'a> {
    /// Original framing and values.
    pub segment: &'a ParsedSegment,
    /// Next element index.
    pub index: usize,
}

/// Defers empty elements until a subsequent value requires their delimiters.
pub(super) struct Output<'a, 'b> {
    /// Destination parameter group.
    pub group: &'a mut DegWriter<'b>,
    /// Pending positional placeholders.
    pub empty: usize,
}
impl Output<'_, '_> {
    /// Writes placeholders before a present element.
    fn next(&mut self) {
        for _ in 0..self.empty {
            self.group.de(b"".as_slice());
        }
        self.empty = 0;
    }
}

/// Describes one field or fixed sequence of fields.
pub(super) trait Codec {
    /// Public representation of the element.
    type Value;
    /// Advances the input cursor over the element.
    fn read(input: &mut Input) -> Result<Self::Value, SecurityError>;
    /// Emits the element under the same schema.
    fn write(value: &Self::Value, out: &mut Output) -> Result<(), WriteError>;
}
/// A canonical numeric range.
pub(super) struct Num<const MIN: u16, const MAX: u16>;
impl<const MIN: u16, const MAX: u16> Codec for Num<MIN, MAX> {
    type Value = u16;
    fn read(i: &mut Input) -> Result<u16, SecurityError> {
        let n = number(i.segment, 3, i.index, MAX.ilog10() as usize + 1)?;
        i.index += 1;
        u16::try_from(n)
            .ok()
            .filter(|n| (MIN..=MAX).contains(n))
            .ok_or(SecurityError::Field("parameter number"))
    }
    fn write(n: &u16, o: &mut Output) -> Result<(), WriteError> {
        if !(MIN..=MAX).contains(n) {
            return Err(WriteError::InvalidField("parameter number"));
        }
        o.next();
        o.group.de(*n);
        Ok(())
    }
}
/// A bounded Latin-1 text element.
pub(super) struct An<const MAX: usize>;
impl<const MAX: usize> Codec for An<MAX> {
    type Value = String;
    fn read(i: &mut Input) -> Result<String, SecurityError> {
        let v = text(i.segment, 3, i.index, MAX)?;
        i.index += 1;
        Ok(v)
    }
    fn write(v: &String, o: &mut Output) -> Result<(), WriteError> {
        if v.trim_matches(' ') != v {
            return Err(WriteError::InvalidField("parameter text"));
        }
        let t = WireText::an_required(v, MAX, "parameter text")?;
        o.next();
        o.group.de(t);
        Ok(())
    }
}
/// A positional optional field, possibly truncated at end of group.
pub(super) struct Opt<C>(std::marker::PhantomData<C>);
impl<C: Codec> Codec for Opt<C> {
    type Value = Option<C::Value>;
    fn read(i: &mut Input) -> Result<Self::Value, SecurityError> {
        if !i.segment.is_binary(3, i.index) && i.segment.de(3, i.index).is_none_or(<[u8]>::is_empty)
        {
            i.index += 1;
            Ok(None)
        } else {
            C::read(i).map(Some)
        }
    }
    fn write(v: &Self::Value, o: &mut Output) -> Result<(), WriteError> {
        if let Some(v) = v {
            C::write(v, o)
        } else {
            o.empty += 1;
            Ok(())
        }
    }
}
/// A FinTS yes/no flag.
pub(super) struct Flag;
impl Codec for Flag {
    type Value = bool;
    fn read(i: &mut Input) -> Result<bool, SecurityError> {
        match An::<1>::read(i)?.as_str() {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(SecurityError::Field("parameter flag")),
        }
    }
    fn write(v: &bool, o: &mut Output) -> Result<(), WriteError> {
        o.next();
        o.group.de(if *v { b"J" } else { b"N" }.as_slice());
        Ok(())
    }
}
/// A coded value whose middle digit is reserved.
pub(super) struct ZeroOrTwo;
impl Codec for ZeroOrTwo {
    type Value = u16;
    fn read(i: &mut Input) -> Result<u16, SecurityError> {
        match Num::<0, 2>::read(i)? {
            1 => Err(SecurityError::Field("parameter code")),
            n => Ok(n),
        }
    }
    fn write(n: &u16, o: &mut Output) -> Result<(), WriteError> {
        if *n == 1 {
            return Err(WriteError::InvalidField("parameter code"));
        }
        Num::<0, 2>::write(n, o)
    }
}
/// A two-digit initialization mode.
pub(super) struct Mode;
impl Codec for Mode {
    type Value = u16;
    fn read(i: &mut Input) -> Result<u16, SecurityError> {
        match An::<2>::read(i)?.as_str() {
            "00" => Ok(0),
            "01" => Ok(1),
            "02" => Ok(2),
            _ => Err(SecurityError::Field("initialization mode")),
        }
    }
    fn write(v: &u16, o: &mut Output) -> Result<(), WriteError> {
        let code = [b"00", b"01", b"02"]
            .get(usize::from(*v))
            .ok_or(WriteError::InvalidField("initialization mode"))?;
        o.next();
        o.group.de(code.as_slice());
        Ok(())
    }
}
