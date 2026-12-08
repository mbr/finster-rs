//! Writes canonical positional TAN payloads, omitting unused trailing groups.

use sec::Secret;

use super::{Account, Hitan, Hktan, Process};
use crate::{
    security::SecurityError,
    wire::{
        MAX_BINARY_LENGTH,
        writer::{MessageWriter, SegmentWriter, WireText, WriteError},
    },
};

/// Emits a group at its schema position, inserting any omitted predecessors.
struct Body<'a, 'b> {
    /// Target after the common header.
    out: &'a mut SegmentWriter<'b>,
    /// Index of the next unused group.
    next: usize,
}

impl<'b> Body<'_, 'b> {
    /// Positions the writer immediately before a single populated group.
    fn at(&mut self, n: usize) -> &mut SegmentWriter<'b> {
        debug_assert!(n >= self.next);
        for _ in self.next..n {
            self.out.deg();
        }
        self.next = n + 1;
        self.out
    }

    /// Writes a sensitive text field if supplied.
    fn string(
        &mut self,
        n: usize,
        value: &Option<Secret<String>>,
        max: usize,
    ) -> Result<(), WriteError> {
        if let Some(value) = value {
            self.at(n)
                .deg()
                .de(WireText::an_required(value.reveal(), max, "TAN text")?);
        }
        Ok(())
    }

    /// Writes a nonempty binary field if supplied.
    fn bytes(
        &mut self,
        n: usize,
        value: &Option<Secret<Vec<u8>>>,
        max: usize,
    ) -> Result<(), WriteError> {
        if let Some(value) = value {
            self.at(n).deg().de_binary(checked_bytes(value, max)?);
        }
        Ok(())
    }

    /// Writes an optional international account group.
    fn account(&mut self, n: usize, value: &Option<Account>) -> Result<(), WriteError> {
        if let Some(value) = value {
            value
                .write(self.at(n))
                .map_err(|_| WriteError::InvalidField("kti"))?;
        }
        Ok(())
    }

    /// Writes an optional yes/no indicator.
    fn flag(&mut self, n: usize, value: Option<bool>) {
        if let Some(value) = value {
            self.at(n).deg().de(if value {
                b"J".as_slice()
            } else {
                b"N".as_slice()
            });
        }
    }
}

/// Borrows binary contents only after enforcing the applicable bound.
fn checked_bytes(value: &Secret<Vec<u8>>, max: usize) -> Result<&[u8], WriteError> {
    if !(1..=max).contains(&value.reveal().len()) {
        return Err(WriteError::InvalidField("TAN binary"));
    }
    Ok(value.reveal())
}

impl Process {
    /// Returns the single-character wire representation.
    fn code(self) -> &'static [u8] {
        match self {
            Self::Hash => b"1",
            Self::Submit => b"2",
            Self::Additional => b"3",
            Self::Start => b"4",
            Self::Status => b"S",
        }
    }
}

impl Hktan {
    /// Appends a request, rolling back the whole segment on error.
    pub fn write_to(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), SecurityError> {
        self.validate()?;
        out.append_segment("HKTAN", number, self.version as u16, |seg| {
            let mut body = Body { out: seg, next: 0 };
            body.at(0).deg().de(self.process.code());
            if let Some(kind) = &self.order_type {
                body.at(1)
                    .deg()
                    .de(WireText::an_required(kind, 6, "order type")?);
            }
            body.account(2, &self.account)?;
            body.bytes(3, &self.order_hash, 256)?;
            body.string(4, &self.order_reference, 35)?;
            body.flag(5, self.further_tan);
            body.flag(6, self.cancel);
            body.account(7, &self.sms_account)?;
            if let Some(class) = self.challenge_class {
                if class > 99 {
                    return Err(WriteError::InvalidField("challenge class"));
                }
                body.at(8).deg().de(class);
            }
            if !self.parameters.is_empty() {
                let mut g = body.at(9).deg();
                for parameter in &self.parameters {
                    if let Some(parameter) = parameter {
                        g.de(WireText::an_required(
                            parameter.reveal(),
                            999,
                            "challenge parameter",
                        )?);
                    } else {
                        g.de(b"".as_slice());
                    }
                }
            }
            body.string(10, &self.medium, 32)?;
            if let Some(reader) = &self.reader_response {
                let mut group = body.at(11).deg();
                group.de(WireText::an_required(reader.atc.reveal(), 5, "ATC")?);
                for bin in &reader.data {
                    group.de_binary(checked_bytes(bin, 256)?);
                }
            }
            Ok(())
        })?;
        Ok(())
    }
}

impl Hitan {
    /// Appends a response with the required reference to the `HKTAN` segment.
    pub fn write_to(
        &self,
        out: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), SecurityError> {
        self.validate()?;
        if reference.is_none() {
            return Err(SecurityError::Field("response header reference"));
        }
        out.append_with_reference("HITAN", number, self.version as u16, reference, |seg| {
            let mut body = Body { out: seg, next: 0 };
            body.at(0).deg().de(self.process.code());
            body.bytes(1, &self.order_hash, 256)?;
            body.string(2, &self.order_reference, 35)?;
            body.string(3, &self.challenge, 2048)?;
            body.bytes(4, &self.hhd_uc, MAX_BINARY_LENGTH)?;
            if let Some(time) = self.expires {
                if time.year() < 0 || time.subsec_nanosecond() != 0 {
                    return Err(WriteError::InvalidField("challenge expiry"));
                }
                let mut g = body.at(5).deg();
                g.de(time.strftime("%Y%m%d").to_string().as_bytes());
                g.de(time.strftime("%H%M%S").to_string().as_bytes());
            }
            body.string(6, &self.medium, 32)?;
            Ok(())
        })?;
        Ok(())
    }
}
