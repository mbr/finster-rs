//! Traverses and builds the physical positions of schema-driven layouts.

use super::Error;
use crate::serde::value::{self, Body, Element};

/// The two delimiter levels of a FinTS body.
#[derive(Clone, Copy)]
enum Positions<'a> {
    /// A top-level field occupies one group.
    Groups(&'a [value::Group]),
    /// Nested fields share the enclosing group's elements.
    Elements(&'a [Element]),
}

/// Reads positions within a single delimiter level.
pub(super) struct Cursor<'a> {
    /// Positions available at this level.
    positions: Positions<'a>,
    /// Index of the first unconsumed position.
    next: usize,
}

/// Reads one generated record or scalar.
type Reader<'a, T> = fn(&mut Cursor<'a>) -> Result<T, Error>;

impl<'a> Cursor<'a> {
    /// Starts at the first body group.
    pub(super) fn new(body: &'a Body) -> Self {
        Self {
            positions: Positions::Groups(&body.0),
            next: 0,
        }
    }

    /// Starts at the first component of a group.
    pub(super) fn group(group: &'a value::Group) -> Self {
        Self {
            positions: Positions::Elements(&group.0),
            next: 0,
        }
    }

    /// Tests for transmitted positions, including omissions.
    fn more(&self) -> bool {
        self.next
            < match self.positions {
                Positions::Groups(g) => g.len(),
                Positions::Elements(e) => e.len(),
            }
    }

    /// Rejects unconsumed values and trailing delimiters.
    pub(super) fn finish(&self) -> Result<(), Error> {
        if self.more() {
            Err(Error("extra position"))
        } else {
            Ok(())
        }
    }

    /// Distinguishes an omitted span from a group with leading empty fields.
    fn present(&self, width: usize) -> bool {
        match self.positions {
            Positions::Groups(g) => g.get(self.next).is_some_and(|g| !g.0.is_empty()),
            Positions::Elements(e) => e.get(self.next..).is_some_and(|tail| {
                tail.iter()
                    .take(width)
                    .any(|e| !matches!(e, Element::Omitted))
            }),
        }
    }

    /// Confines top-level fields to one group and checks nested physical widths.
    pub(super) fn required<T>(&mut self, width: usize, read: Reader<'a, T>) -> Result<T, Error> {
        if !self.present(width) {
            return Err(Error("missing mandatory field"));
        }
        match self.positions {
            Positions::Groups(groups) => {
                let mut g = Self::group(&groups[self.next]);
                self.next += 1;
                if !g.present(usize::MAX) {
                    return Err(Error("empty group"));
                }
                let item = read(&mut g)?;
                g.finish()?;
                Ok(item)
            }
            Positions::Elements(e) => {
                if width != usize::MAX && width > e.len() - self.next {
                    return Err(Error("shortened nested group"));
                }
                read(self)
            }
        }
    }

    /// Advances across the full declared width of an absent interior field.
    pub(super) fn optional<T>(
        &mut self,
        width: usize,
        read: Reader<'a, T>,
    ) -> Result<Option<T>, Error> {
        if self.present(width) {
            return self.required(width, read).map(Some);
        }
        let span = match self.positions {
            Positions::Groups(_) => 1,
            Positions::Elements(_) => width,
        };
        self.next = self.next.saturating_add(span);
        Ok(None)
    }

    /// Consumes physical slots, counting only present values toward the minimum.
    pub(super) fn slots<T>(
        &mut self,
        width: usize,
        min: usize,
        max: usize,
        read: Reader<'a, T>,
    ) -> Result<Vec<T>, Error> {
        // After the transmitted tail there can be no later field to misalign.
        self.list(width, min, max, read)
    }

    /// Reads up to the physical capacity or the end of the transmitted tail.
    pub(super) fn list<T>(
        &mut self,
        width: usize,
        min: usize,
        max: usize,
        read: Reader<'a, T>,
    ) -> Result<Vec<T>, Error> {
        let mut items = Vec::new();
        for _ in 0..max {
            if !self.more() {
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

    /// Consumes a scalar without changing its text or binary representation.
    pub(super) fn element(&mut self) -> Result<&'a Element, Error> {
        let Positions::Elements(e) = self.positions else {
            return Err(Error("expected group"));
        };
        let item = e.get(self.next).ok_or(Error("missing component"))?;
        self.next += 1;
        Ok(item)
    }
}

/// Checks encoded repetition counts against the table bounds.
pub(super) fn count(n: usize, min: usize, max: usize) -> Result<(), Error> {
    if (min..=max).contains(&n) {
        Ok(())
    } else {
        Err(Error("repetitions"))
    }
}

/// Builds a body while eliding trailing empty groups.
#[derive(Default)]
pub(super) struct Segment {
    /// Groups committed through the last present field.
    body: Body,
    /// Intervening group slots not yet materialized.
    pending: usize,
}

impl Segment {
    /// Defers empty groups until another value commits them.
    pub(super) fn skip(&mut self, width: usize) {
        self.pending += width;
    }

    /// Appends a populated group after its preceding empty slots.
    pub(super) fn put(
        &mut self,
        write: impl FnOnce(&mut Group) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut group = Group::default();
        group.put(write)?;
        self.body
            .0
            .extend(std::iter::repeat_with(value::Group::default).take(self.pending));
        self.pending = 0;
        self.body.0.push(group.finish());
        Ok(())
    }

    /// Returns the body without materializing trailing omissions.
    pub(super) fn finish(self) -> Body {
        self.body
    }
}

/// Builds the flat element stream shared by nested records.
#[derive(Default)]
pub(super) struct Group {
    /// Committed elements and required interior padding.
    elements: Vec<Element>,
    /// Omitted positions since the last committed element.
    pending: usize,
}

impl Group {
    /// Defers a finite span of absent elements.
    pub(super) fn skip(&mut self, width: usize) {
        if width != usize::MAX {
            self.pending += width;
        }
    }

    /// Writes a field that must contain a present scalar.
    pub(super) fn put(
        &mut self,
        write: impl FnOnce(&mut Self) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let before = self.elements.len();
        write(self)?;
        if self.elements.len() == before {
            return Err(Error("empty group"));
        }
        Ok(())
    }

    /// Commits trailing padding within a present nested record.
    pub(super) fn nested(
        &mut self,
        write: impl FnOnce(&mut Self) -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.put(write)?;
        self.flush();
        Ok(())
    }

    /// Materializes deferred element positions.
    fn flush(&mut self) {
        self.elements
            .extend(std::iter::repeat_n(Element::Omitted, self.pending));
        self.pending = 0;
    }

    /// Appends a scalar and the interior padding preceding it.
    pub(super) fn push(&mut self, item: Element) -> Result<(), Error> {
        if matches!(&item, Element::Omitted) || matches!(&item, Element::Text(s) if s.is_empty()) {
            return Err(Error("empty element"));
        }
        self.flush();
        self.elements.push(item);
        Ok(())
    }

    /// Returns the group without materializing its optional tail.
    pub(super) fn finish(self) -> value::Group {
        value::Group(self.elements)
    }
}

#[cfg(test)]
mod tests {
    use super::{Body, Cursor, Element, Error, Segment, value};

    /// Reads a scalar inside the field's delimiter level.
    fn scalar(c: &mut Cursor<'_>) -> Result<Element, Error> {
        c.element().cloned()
    }

    /// Checks deferred group holes, mandatory nested padding and elided tails.
    #[test]
    fn padding_respects_record_boundaries() -> Result<(), Error> {
        let mut segment = Segment::default();
        segment.skip(1);
        segment.put(|g| {
            g.skip(1);
            g.nested(|g| {
                g.push(Element::Binary(Vec::new()))?;
                g.skip(1);
                Ok(())
            })?;
            g.skip(2);
            Ok(())
        })?;
        segment.skip(1);
        let body = segment.finish();
        assert_eq!(
            body,
            Body(vec![
                value::Group(vec![]),
                value::Group(vec![
                    Element::Omitted,
                    Element::Binary(vec![]),
                    Element::Omitted
                ])
            ])
        );
        let mut c = Cursor::new(&body);
        assert_eq!(c.optional(1, scalar)?, None);
        c.required(1, |g| {
            assert_eq!(g.optional(1, scalar)?, None);
            g.required(2, |nested| {
                assert_eq!(nested.required(1, scalar)?, Element::Binary(vec![]));
                assert_eq!(nested.optional(1, scalar)?, None);
                Ok(())
            })
        })?;
        c.finish()
    }

    /// Physical omissions count toward slot capacity but not minimum occurrence.
    #[test]
    fn repeats_count_present_values_not_slots() -> Result<(), Error> {
        let g = value::Group(vec![
            Element::Omitted,
            Element::Text("X".into()),
            Element::Binary(vec![]),
        ]);
        let mut c = Cursor::group(&g);
        assert_eq!(c.slots(1, 1, 2, scalar)?, [Element::Text("X".into())]);
        assert!(c.finish().is_err());
        assert_eq!(c.required(1, scalar)?, Element::Binary(vec![]));
        assert!(Cursor::group(&g).slots(1, 2, 2, scalar).is_err());
        assert!(Cursor::group(&g).optional(4, scalar).is_err());
        c.finish()
    }
}
