//! Certificate transmission policy advertised by the bank (`HICERS:1`).

use super::require;
use crate::{
    field::job::JobParameters,
    security::{SecurityError, groups, number, read_job, shape},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Certificate-capable procedures and the versions covered by this policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Procedure {
    /// RAH-7.
    Rah,
    /// One or more RDH versions (6 or 7).
    Rdh(Vec<u16>),
}

/// Certificate-control parameters from the bank parameter data.
#[derive(Clone, Debug)]
pub struct CertificatePolicy {
    /// Segment number in the bank message.
    pub number: u16,
    /// Reference to the customer's processing preparation segment.
    pub reference: u16,
    /// Common parameter limits.
    pub header: JobParameters,
    /// Overrides the business operation's security class.
    pub priority: bool,
    /// Requires client-side validation and use of bank certificates.
    pub processing_required: bool,
    /// Restricts certificate types, in D, S, V order.
    pub kinds: Option<[bool; 3]>,
    /// Restricts the policy to these procedures; empty means unrestricted.
    pub procedures: Vec<Procedure>,
}

/// Decodes an exact one-byte yes/no field.
fn yes(s: &ParsedSegment, d: usize) -> Result<bool, SecurityError> {
    require(!s.is_binary(3, d), "certificate flag")?;
    match s.de(3, d) {
        Some(b"J") => Ok(true),
        Some(b"N") => Ok(false),
        _ => Err(SecurityError::Field("certificate flag")),
    }
}

/// Decodes the flattened certificate-policy group, including repeated profiles.
pub(super) fn decode(s: &ParsedSegment) -> Result<CertificatePolicy, SecurityError> {
    groups(s, 4, 4)?;
    shape(s, 3, 2, 95)?;
    let priority = number(s, 3, 0, 1)?;
    require(priority <= 1, "certificate priority")?;
    let processing_required = yes(s, 1)?;
    let kinds = if s.de(3, 2).is_some_and(|v| !v.is_empty()) {
        Some([yes(s, 2)?, yes(s, 3)?, yes(s, 4)?])
    } else {
        for d in 2..5 {
            require(
                s.de(3, d).is_none_or(|v| v.is_empty()) && !s.is_binary(3, d),
                "certificate types",
            )?;
        }
        None
    };
    let mut d = 5;
    let mut procedures = Vec::new();
    while let Some(method) = s.de(3, d) {
        require(
            !s.is_binary(3, d) && procedures.len() < 9,
            "certificate procedures",
        )?;
        d += 1;
        let proc = match method {
            b"RAH" => {
                require(number(s, 3, d, 1)? == 7, "certificate profile")?;
                d += 1;
                Procedure::Rah
            }
            b"RDH" => {
                let mut versions = Vec::new();
                while matches!(s.de(3, d), Some(b"6" | b"7")) {
                    require(versions.len() < 9, "certificate profile versions")?;
                    versions.push(number(s, 3, d, 1)? as u16);
                    d += 1;
                }
                require(!versions.is_empty(), "certificate profile versions")?;
                Procedure::Rdh(versions)
            }
            _ => return Err(SecurityError::Field("certificate procedure")),
        };
        procedures.push(proc);
    }
    Ok(CertificatePolicy {
        number: s.seg_num(),
        reference: s
            .reference()
            .ok_or(SecurityError::Field("bank reference"))?,
        header: read_job(s)?,
        priority: priority == 1,
        processing_required,
        kinds,
        procedures,
    })
}

impl CertificatePolicy {
    /// Appends validated certificate-control parameters to a message.
    pub fn write_to(&self, w: &mut MessageWriter<'_>) -> Result<(), SecurityError> {
        require(
            self.procedures.len() <= 9
                && self.procedures.iter().all(|p| match p {
                    Procedure::Rah => true,
                    Procedure::Rdh(versions) => {
                        (1..=9).contains(&versions.len())
                            && versions.iter().all(|v| matches!(v, 6 | 7))
                    }
                }),
            "certificate procedures",
        )?;
        w.append_with_reference("HICERS", self.number, 1, Some(self.reference), |s| {
            self.header.write(s);
            let mut g = s.deg();
            let flag = |v: bool| if v { b"J".as_slice() } else { b"N".as_slice() };
            g.de(u16::from(self.priority))
                .de(flag(self.processing_required));
            if let Some(kinds) = self.kinds {
                for kind in kinds {
                    g.de(flag(kind));
                }
            } else if !self.procedures.is_empty() {
                for _ in 0..3 {
                    g.de(b"".as_slice());
                }
            }
            for p in &self.procedures {
                match p {
                    Procedure::Rah => {
                        g.de(b"RAH".as_slice()).de(7u16);
                    }
                    Procedure::Rdh(versions) => {
                        g.de(b"RDH".as_slice());
                        for version in versions {
                            g.de(*version);
                        }
                    }
                }
            }
            Ok(())
        })
        .map_err(SecurityError::Write)
    }
}
