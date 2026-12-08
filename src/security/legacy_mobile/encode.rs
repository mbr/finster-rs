//! Writes archived mobile management layouts.

use sec::Secret;

use super::{Action, Body, Mobile, Options, Parameters, Target, Version, phone_valid};
use crate::{
    security::SecurityError,
    wire::writer::{MessageWriter, SegmentWriter, WireText, WriteError},
};

/// Writes a required text group without normalizing secret values.
fn field(s: &mut SegmentWriter<'_>, value: &Secret<String>, max: usize) -> Result<(), WriteError> {
    let v = value.reveal();
    if v.trim_matches(' ') != v {
        return Err(WriteError::InvalidField("mobile text"));
    }
    s.deg().de(WireText::an_required(v, max, "mobile text")?);
    Ok(())
}

/// Encodes a national phone number.
fn phone(s: &mut SegmentWriter<'_>, p: &Secret<String>) -> Result<(), WriteError> {
    if !phone_valid(p.reveal()) {
        return Err(WriteError::InvalidField("phone"));
    }
    field(s, p, 35)
}

/// Returns the wire representation of a FinTS boolean.
fn flag(value: bool) -> &'static [u8] {
    if value { b"J" } else { b"N" }
}

/// Writes only the optional groups required to preserve field positions.
fn options(s: &mut SegmentWriter<'_>, v: Version, o: &Options) -> Result<(), WriteError> {
    if o.consent.is_some() && v == Version::V1 {
        return Err(WriteError::InvalidField("consent version"));
    }
    if let Some(a) = &o.debit_account {
        a.write(s).map_err(|_| WriteError::InvalidField("kti"))?
    } else if o.consent.is_some() {
        s.deg();
    }
    if let Some(c) = o.consent {
        s.deg().de(flag(c));
    }
    Ok(())
}

impl Mobile {
    /// Appends a checked segment, retaining the reference for bank parameters.
    pub fn write(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), SecurityError> {
        let (kind, reference) = match &self.body {
            Body::Register { alternate, .. } => (if *alternate { "HKMTS" } else { "HKMTR" }, None),
            Body::Change { alternate, .. } => (if *alternate { "HKMTB" } else { "HKMTA" }, None),
            Body::Activate { .. } => ("HKMTF", None),
            Body::Remove(..) if self.version == Version::V1 => ("HKTML", None),
            Body::Parameters {
                parameters,
                reference,
                ..
            } => (
                match parameters {
                    Parameters::Register(_) => "HIMTRS",
                    Parameters::Change(_) => "HIMTAS",
                    Parameters::Activate => "HIMTFS",
                    Parameters::Remove if self.version == Version::V1 => "HITMLS",
                    _ => return Err(SecurityError::Unsupported),
                },
                Some(*reference),
            ),
            _ => return Err(SecurityError::Unsupported),
        };
        out.append_with_reference(kind, number, self.version as u16, reference, |s| {
            self.write_body(s)
        })?;
        Ok(())
    }

    /// Writes the body inside the writer's rollback boundary.
    fn write_body(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        match &self.body {
            Body::Register {
                phone: p,
                name,
                options: o,
                ..
            } => {
                phone(s, p)?;
                field(s, name, 32)?;
                options(s, self.version, o)?
            }
            Body::Change {
                phone: p,
                old_name,
                new_name,
                options: o,
                ..
            } => {
                if let Some(p) = p {
                    phone(s, p)?
                } else {
                    s.deg();
                }
                field(s, old_name, 32)?;
                field(s, new_name, 32)?;
                options(s, self.version, o)?
            }
            Body::Activate { name, code } => {
                field(s, name, 32)?;
                field(s, code, self.version.code_limit())?
            }
            Body::Remove(target, action) => {
                match target {
                    Target::List(id) => {
                        s.deg().de(b"L".as_slice());
                        field(s, id, 20)?;
                        s.deg();
                    }
                    Target::Mobile(name) => {
                        s.deg().de(b"M".as_slice());
                        s.deg();
                        field(s, name, 32)?;
                    }
                    Target::Generator => {
                        s.deg().de(b"G".as_slice());
                        s.deg();
                        s.deg();
                    }
                }
                s.deg().de(match action {
                    Action::Delete => b"L",
                    Action::Deactivate => b"D",
                }
                .as_slice());
            }
            Body::Parameters {
                header, parameters, ..
            } => {
                header.write(s)?;
                if let Parameters::Register(r) | Parameters::Change(r) = parameters {
                    if r.consent_supported.is_some() != (self.version == Version::V2) {
                        return Err(WriteError::InvalidField("parameter version"));
                    }
                    let mut g = s.deg();
                    g.de(flag(r.debit_account_required));
                    if let Some(c) = r.consent_supported {
                        g.de(flag(c));
                    }
                }
            }
        }
        Ok(())
    }
}
