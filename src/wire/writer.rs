//! Type-safe writers for constructing FinTS wire format messages.

/// Trait for types that can be written as a data element.
pub trait WriteDe {
    /// Writes this value as a data element to the output buffer.
    ///
    /// The implementation should write escaped content (no `@NNN@` prefix).
    fn write_de(&self, out: &mut Vec<u8>);
}

/// Trait for types that can be written as a data element group.
pub trait WriteDeg {
    /// Writes this value as a DEG using the provided writer.
    fn write_deg(&self, deg: &mut DegWriter);
}

impl WriteDe for u16 {
    fn write_de(&self, out: &mut Vec<u8>) {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*self).as_bytes());
    }
}

impl WriteDe for u32 {
    fn write_de(&self, out: &mut Vec<u8>) {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*self).as_bytes());
    }
}

impl WriteDe for str {
    fn write_de(&self, out: &mut Vec<u8>) {
        write_escaped(self.as_bytes(), out);
    }
}

impl WriteDe for String {
    fn write_de(&self, out: &mut Vec<u8>) {
        write_escaped(self.as_bytes(), out);
    }
}

impl WriteDe for [u8] {
    fn write_de(&self, out: &mut Vec<u8>) {
        write_escaped(self, out);
    }
}

impl<T: WriteDe + ?Sized> WriteDe for &T {
    fn write_de(&self, out: &mut Vec<u8>) {
        (*self).write_de(out);
    }
}

/// Writes bytes with escaping for `+`, `:`, `'`, and `?`.
fn write_escaped(data: &[u8], out: &mut Vec<u8>) {
    for &b in data {
        match b {
            b'+' | b':' | b'\'' | b'?' => {
                out.push(b'?');
                out.push(b);
            }
            _ => out.push(b),
        }
    }
}

/// Writes bytes with `@NNN@` binary prefix (no escaping).
fn write_binary(data: &[u8], out: &mut Vec<u8>) {
    out.push(b'@');
    let mut buf = itoa::Buffer::new();
    out.extend_from_slice(buf.format(data.len()).as_bytes());
    out.push(b'@');
    out.extend_from_slice(data);
}

/// Writer for constructing FinTS messages.
///
/// Provides a type-safe API for writing segments. Obtain a [`SegmentWriter`] via
/// [`MessageWriter::segment()`], then write DEGs via [`SegmentWriter::deg()`].
pub struct MessageWriter<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> MessageWriter<'a> {
    /// Creates a new message writer.
    pub fn new(out: &'a mut Vec<u8>) -> Self {
        Self { out }
    }

    /// Starts a new segment with the given header.
    ///
    /// The segment is terminated automatically when the returned [`SegmentWriter`] is dropped.
    pub fn segment(&mut self, seg_type: &str, seg_num: u16, version: u16) -> SegmentWriter<'_> {
        self.out.extend_from_slice(seg_type.as_bytes());
        self.out.push(b':');
        let mut buf = itoa::Buffer::new();
        self.out.extend_from_slice(buf.format(seg_num).as_bytes());
        self.out.push(b':');
        self.out.extend_from_slice(buf.format(version).as_bytes());
        SegmentWriter { out: self.out }
    }

    /// Returns the underlying buffer.
    pub fn into_inner(self) -> &'a mut Vec<u8> {
        self.out
    }
}

/// Writer for a single segment.
///
/// Obtained from [`MessageWriter::segment()`]. Automatically writes the segment terminator
/// (`'`) when dropped.
pub struct SegmentWriter<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> SegmentWriter<'a> {
    /// Starts a new data element group.
    ///
    /// Write data elements via the returned [`DegWriter`].
    pub fn deg(&mut self) -> DegWriter<'_> {
        self.out.push(b'+');
        DegWriter {
            out: self.out,
            de_count: 0,
        }
    }

    /// Writes a complete DEG using a [`WriteDeg`] implementor.
    pub fn write_deg<T: WriteDeg>(&mut self, value: &T) {
        value.write_deg(&mut self.deg());
    }
}

impl Drop for SegmentWriter<'_> {
    fn drop(&mut self) {
        self.out.push(b'\'');
    }
}

/// Writer for a data element group.
///
/// Obtained from [`SegmentWriter::deg()`]. Handles `:` separators between data elements
/// automatically.
pub struct DegWriter<'a> {
    out: &'a mut Vec<u8>,
    de_count: usize,
}

impl<'a> DegWriter<'a> {
    /// Writes a data element using the [`WriteDe`] trait.
    pub fn de<T: WriteDe>(&mut self, value: T) -> &mut Self {
        if self.de_count > 0 {
            self.out.push(b':');
        }
        value.write_de(self.out);
        self.de_count += 1;
        self
    }

    /// Writes a data element in binary format (`@NNN@...`).
    pub fn de_binary(&mut self, data: &[u8]) -> &mut Self {
        if self.de_count > 0 {
            self.out.push(b':');
        }
        write_binary(data, self.out);
        self.de_count += 1;
        self
    }
}
