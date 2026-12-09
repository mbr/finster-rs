//! Bank parameters for mobile medium management.

use super::{
    super::{SecurityError, groups, read_job, shape},
    flag, yes_no,
};
use crate::{
    field::job::JobParameters,
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Requirements specific to registering or changing a connection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Requirements {
    /// Whether an SMS debit account must be supplied.
    pub debit_account_required: bool,
    /// Whether the order must include a contact consent decision.
    pub contact_consent_supported: bool,
}

/// Bank parameters discriminated by their associated order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    /// Parameters for registering a medium.
    Register(Requirements),
    /// Parameters for changing a medium.
    Change(Requirements),
    /// Parameters for activating a medium.
    Activate,
    /// Parameters for deactivating or deleting a medium.
    Remove,
}

/// Describes the order constraints published by the bank.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parameters {
    /// Segment number of the customer's `HKVVB` request.
    pub reference: u16,
    /// Common order limits.
    pub header: JobParameters,
    /// Operation-specific parameters.
    pub operation: Operation,
}

impl Parameters {
    /// Reads the parameter prefix and any mandatory operation-specific flags.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        let flags = || -> Result<Requirements, SecurityError> {
            groups(s, 4, 4)?;
            shape(s, 3, 2, 2)?;
            Ok(Requirements {
                debit_account_required: flag(s, 3, 0)?,
                contact_consent_supported: flag(s, 3, 1)?,
            })
        };
        let operation = match (s.seg_type(), s.version()) {
            ("HIMTRS", 3) => Operation::Register(flags()?),
            ("HIMTAS", 3) => Operation::Change(flags()?),
            ("HIMTFS", 3) => {
                groups(s, 3, 3)?;
                Operation::Activate
            }
            ("HITMLS", 2) => {
                groups(s, 3, 3)?;
                Operation::Remove
            }
            _ => return Err(SecurityError::Unsupported),
        };
        Ok(Self {
            reference: s
                .reference()
                .ok_or(SecurityError::Field("HKVVB reference"))?,
            header: read_job(s)?,
            operation,
        })
    }

    /// Writes checked parameters with the mandatory `HKVVB` reference.
    pub(super) fn write(
        &self,
        out: &mut MessageWriter<'_>,
        number: u16,
    ) -> Result<(), SecurityError> {
        let (kind, version, flags) = match self.operation {
            Operation::Register(flags) => ("HIMTRS", 3, Some(flags)),
            Operation::Change(flags) => ("HIMTAS", 3, Some(flags)),
            Operation::Activate => ("HIMTFS", 3, None),
            Operation::Remove => ("HITMLS", 2, None),
        };
        out.append_with_reference(kind, number, version, Some(self.reference), |segment| {
            self.header.write(segment);
            if let Some(flags) = flags {
                segment
                    .deg()
                    .de(yes_no(flags.debit_account_required))
                    .de(yes_no(flags.contact_consent_supported));
            }
            Ok(())
        })?;
        Ok(())
    }
}
