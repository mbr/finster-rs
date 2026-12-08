//! Traverses segment positions and the flattened component stream inside a DEG.

use super::Error;
use crate::wire::ParsedSegment;

/// Shares cursor machinery across the non-capturing readers for each value type.
type Reader<'a, T> = fn(&mut Cursor<'a>) -> Result<T, Error>;

/// Tracks either `+` positions or `:` positions, never inferring empty fields.
pub(super) struct Cursor<'a> {
    segment: &'a ParsedSegment,
    group: Option<usize>,
    next: usize,
}

impl<'a> Cursor<'a> {
    /// Starts immediately after the common header.
    pub(super) fn new(segment: &'a ParsedSegment) -> Self {
        Self {
            segment,
            group: None,
            next: 0,
        }
    }

    /// Tests for another transmitted position, including an explicit omission.
    fn more(&self) -> bool {
        match self.group {
            None => self.segment.deg(self.next).is_some(),
            Some(g) => self.segment.de(g, self.next).is_some(),
        }
    }

    /// Rejects unconsumed delimiters as well as unconsumed values.
    pub(super) fn finish(&self) -> Result<(), Error> {
        if self.more() {
            Err(Error("extra position"))
        } else {
            Ok(())
        }
    }

    /// Tests the entire nested group span rather than only its first component.
    fn present(&self, width: usize) -> bool {
        match self.group {
            None => self
                .segment
                .deg(self.next)
                .is_some_and(|group| !group.0.is_empty()),
            Some(g) => (self.next
                ..self
                    .next
                    .saturating_add(width)
                    .min(self.segment.deg(g).map_or(0, |v| v.0.len())))
                .any(|i| {
                    self.segment.de(g, i).is_some_and(|v| !v.is_empty())
                        || self.segment.is_binary(g, i)
                }),
        }
    }

    /// Confines a top-level field to one wire group; nested fields share a cursor.
    pub(super) fn required<T>(&mut self, width: usize, read: Reader<'a, T>) -> Result<T, Error> {
        if !self.present(width) {
            return Err(Error("missing mandatory field"));
        }
        if let Some(g) = self.group {
            if width != usize::MAX && self.segment.de(g, self.next + width - 1).is_none() {
                return Err(Error("shortened nested group"));
            }
            return read(self);
        }
        let mut group = Self {
            segment: self.segment,
            group: Some(self.next),
            next: 0,
        };
        self.next += 1;
        if !group.present(usize::MAX) {
            return Err(Error("empty group"));
        }
        let value = read(&mut group)?;
        group.finish()?;
        Ok(value)
    }

    /// Consumes transmitted or truncated optional positions.
    pub(super) fn optional<T>(
        &mut self,
        width: usize,
        read: Reader<'a, T>,
    ) -> Result<Option<T>, Error> {
        if self.present(width) {
            return self.required(width, read).map(Some);
        }
        self.next = self
            .next
            .saturating_add(if self.group.is_some() { width } else { 1 });
        Ok(None)
    }

    /// Consumes the full capacity before a following field (Formals H.1.2).
    pub(super) fn slots<T>(
        &mut self,
        width: usize,
        min: usize,
        max: usize,
        read: Reader<'a, T>,
    ) -> Result<Vec<T>, Error> {
        self.sequence(width, min, max, read, true)
    }

    /// Reads a bounded trailing list in the current syntactic unit.
    pub(super) fn list<T>(
        &mut self,
        width: usize,
        min: usize,
        max: usize,
        read: Reader<'a, T>,
    ) -> Result<Vec<T>, Error> {
        self.sequence(width, min, max, read, false)
    }

    /// Counts physical slots independently of the number of present values.
    fn sequence<T>(
        &mut self,
        width: usize,
        min: usize,
        max: usize,
        read: Reader<'a, T>,
        interior: bool,
    ) -> Result<Vec<T>, Error> {
        let mut items = Vec::new();
        for _ in 0..max {
            if !interior && !self.more() {
                break;
            }
            if let Some(item) = self.optional(width, read)? {
                items.push(item);
            }
        }
        if items.len() < min {
            return Err(Error("too few repetitions"));
        }
        Ok(items)
    }

    /// Consumes one framed or text DE inside the current group.
    pub(super) fn bytes(&mut self, binary: bool) -> Result<&'a [u8], Error> {
        let g = self.group.ok_or(Error("expected group"))?;
        let i = self.next;
        self.next += 1;
        if self.segment.is_binary(g, i) != binary {
            return Err(Error("incorrect binary framing"));
        }
        self.segment.de(g, i).ok_or(Error("missing component"))
    }
}
