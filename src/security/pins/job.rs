//! Job parameter prefix shared by security BPD body adapters.

use crate::{
    field::job::JobParameters,
    serde::value::{Element, Group},
    wire::writer::WriteError,
};

/// Maps the three independent prefix fields to scalar groups.
pub(crate) fn encode(job: JobParameters) -> [Group; 3] {
    [
        job.max_orders().to_string(),
        job.min_signatures().to_string(),
        job.security_class.to_string(),
    ]
    .map(|s| Group(vec![Element::Text(s)]))
}

/// Reads an unsigned decimal field, rejecting padding and noncanonical zeroes.
pub(super) fn decimal(s: &str, width: usize) -> Result<u16, WriteError> {
    let error = WriteError::InvalidField("unsigned decimal");
    if !(1..=width).contains(&s.len())
        || (s.len() > 1 && s.starts_with('0'))
        || !s.bytes().all(|c| c.is_ascii_digit())
    {
        return Err(error);
    }
    s.parse().map_err(|_| error)
}

/// Validates the scalar shape and domain limits of a job parameter prefix.
pub(crate) fn decode(groups: &[Group]) -> Result<JobParameters, WriteError> {
    let error = WriteError::InvalidField("job parameters");
    let [max, signatures, class] = groups else {
        return Err(error);
    };
    fn scalar(group: &Group) -> Result<&str, WriteError> {
        match &group.0[..] {
            [Element::Text(s)] => Ok(s),
            _ => Err(WriteError::InvalidField("job parameter scalar")),
        }
    }
    JobParameters::new(
        decimal(scalar(max)?, 3)?,
        decimal(scalar(signatures)?, 1)? as u8,
        scalar(class)?.parse()?,
    )
}
