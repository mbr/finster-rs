//! Bank parameters for two-step authorization (Security PIN/TAN B.5 and D).

use super::{SecurityError, groups, number, read_job, shape, text};
use crate::{
    field::job::JobParameters,
    wire::{
        ParsedSegment,
        writer::{DegWriter, MessageWriter, WireText, WriteError},
    },
};

/// Describes a versioned HITANS advertisement, not a customer's authorization.
pub enum Params {
    /// PSD2-capable TAN parameters.
    V6(Advertisement),
    /// TAN and decoupled authorization parameters.
    V7(Advertisement),
}

/// Groups methods with the bank-wide limits in a single advertisement.
pub struct Advertisement {
    /// Per-order parameter prefix.
    pub header: JobParameters,
    /// Whether the one-step procedure is allowed.
    pub one_step: bool,
    /// Whether multiple TAN-requiring orders may appear in a message.
    pub multiple_orders: bool,
    /// Order hash algorithm code (0: none, 1: RIPEMD-160, 2: SHA-1).
    pub hash_algorithm: u16,
    /// Methods in bank-specified order.
    pub methods: Vec<Method>,
}

/// Describes one authorization method advertised by the bank.
pub struct Method {
    /// Three-digit security function.
    pub function: u16,
    /// Process variant 1 or 2.
    pub process: u16,
    /// Internal method identifier assigned by the bank.
    pub technical_id: String,
    /// Standard ZKA or DK method designation.
    pub scheme: Option<String>,
    /// Version of the standardized method.
    pub scheme_version: Option<String>,
    /// Display name of the method.
    pub name: String,
    /// TAN input constraints, absent for decoupled authorization.
    pub input: Option<TanInput>,
    /// Label for the bank's return value.
    pub return_label: String,
    /// Maximum return value length.
    pub return_length: u16,
    /// Whether the order permits multiple TANs.
    pub multiple_tans: bool,
    /// Timing and dialog scope code for multiple signatures.
    pub dialog_scope: u16,
    /// Whether an order can be cancelled.
    pub cancellation: bool,
    /// SMS billing account requirement code.
    pub sms_account: u16,
    /// Originating account requirement code.
    pub order_account: u16,
    /// Whether a challenge class is required.
    pub challenge_class: bool,
    /// Whether the challenge is structured.
    pub structured: bool,
    /// Initialization mode (wire codes `00`, `01`, `02`).
    pub initialization: u16,
    /// TAN medium designation requirement code.
    pub medium_name: u16,
    /// Whether an HHD_UC answer is required.
    pub hhd_answer: bool,
    /// Number of supported active media, if advertised.
    pub active_media: Option<u16>,
    /// Polling parameters, required only for the `Decoupled` DK method.
    pub polling: Option<Polling>,
}

/// Describes the expected TAN entry.
pub struct TanInput {
    /// Maximum input length.
    pub length: u16,
    /// Format code (1: numeric, 2: alphanumeric).
    pub format: u16,
}

/// Describes decoupled status query limits in version 7.
pub struct Polling {
    /// Maximum status queries, zero for unlimited.
    pub limit: u16,
    /// Delay in seconds before the first status query.
    pub initial_delay: u16,
    /// Delay in seconds between status queries.
    pub retry_delay: u16,
    /// Whether manual confirmation is possible.
    pub manual: Option<bool>,
    /// Whether automated polling is allowed.
    pub automated: Option<bool>,
}

/// Checks whether a placeholder is genuinely absent, not a binary element.
fn present(s: &ParsedSegment, i: usize) -> bool {
    s.is_binary(3, i) || s.de(3, i).is_some_and(|b| !b.is_empty())
}

/// Reads an explicit yes/no code.
fn flag(s: &ParsedSegment, i: usize) -> Result<bool, SecurityError> {
    match text(s, 3, i, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("yes/no")),
    }
}

/// Reads one method from the flattened parameter group.
fn method(s: &ParsedSegment, base: usize, v7: bool) -> Result<Method, SecurityError> {
    let n = |i: usize, digits| number(s, 3, base + i, digits).map(|v| v as u16);
    let t = |i: usize, max| text(s, 3, base + i, max);
    let p = |i: usize| present(s, base + i);
    let b = |i: usize| flag(s, base + i);
    let opt = |i, max| p(i).then(|| t(i, max)).transpose();
    let polling = if v7 && (21..26).any(p) {
        Some(Polling {
            limit: n(21, 3)?,
            initial_delay: n(22, 3)?,
            retry_delay: n(23, 3)?,
            manual: p(24).then(|| b(24)).transpose()?,
            automated: p(25).then(|| b(25)).transpose()?,
        })
    } else {
        None
    };
    let m = Method {
        function: n(0, 3)?,
        process: n(1, 1)?,
        technical_id: t(2, 30)?,
        scheme: opt(3, 32)?,
        scheme_version: opt(4, 10)?,
        name: t(5, 30)?,
        input: if p(6) || p(7) {
            Some(TanInput {
                length: n(6, 2)?,
                format: n(7, 1)?,
            })
        } else {
            None
        },
        return_label: t(8, 30)?,
        return_length: n(9, 4)?,
        multiple_tans: b(10)?,
        dialog_scope: n(11, 1)?,
        cancellation: b(12)?,
        sms_account: n(13, 1)?,
        order_account: n(14, 1)?,
        challenge_class: b(15)?,
        structured: b(16)?,
        initialization: match t(17, 2)?.as_str() {
            "00" => 0,
            "01" => 1,
            "02" => 2,
            _ => return Err(SecurityError::Field("initialization mode")),
        },
        medium_name: n(18, 1)?,
        hhd_answer: b(19)?,
        active_media: p(20).then(|| n(20, 1)).transpose()?,
        polling,
    };
    Ok(m)
}

/// Decodes the four body groups of HITANS versions 6 and 7.
pub fn decode(s: &ParsedSegment) -> Result<Params, SecurityError> {
    let v7 = match (s.seg_type(), s.version()) {
        ("HITANS", 6) => false,
        ("HITANS", 7) => true,
        _ => return Err(SecurityError::Unsupported),
    };
    s.reference()
        .ok_or(SecurityError::Field("segment reference"))?;
    groups(s, 4, 4)?;
    let width = if v7 { 26 } else { 21 };
    shape(s, 3, 3 + 20, 3 + 98 * width)?;
    let len = s.deg(3).ok_or(SecurityError::Field("parameters"))?.0.len();
    let ad = Advertisement {
        header: read_job(s)?,
        one_step: flag(s, 0)?,
        multiple_orders: flag(s, 1)?,
        hash_algorithm: number(s, 3, 2, 1)? as u16,
        methods: (3..len)
            .step_by(width)
            .map(|base| method(s, base, v7))
            .collect::<Result<_, _>>()?,
    };
    ad.validate(v7)?;
    Ok(if v7 { Params::V7(ad) } else { Params::V6(ad) })
}

/// Checks a required AN field before any bytes are emitted.
fn an(value: &str, max: usize) -> Result<(), SecurityError> {
    if value.trim_matches(' ') != value || !(1..=max).contains(&value.chars().count()) {
        return Err(SecurityError::Field("method text"));
    }
    WireText::an(value)?;
    Ok(())
}

impl Advertisement {
    /// Checks field domains and dependencies for both codec directions.
    fn validate(&self, v7: bool) -> Result<(), SecurityError> {
        if self.hash_algorithm > 2 || !(1..=98).contains(&self.methods.len()) {
            return Err(SecurityError::Field("parameter limits"));
        }
        let mut seen = [false; 98];
        for m in &self.methods {
            if !(900..=997).contains(&m.function)
                || std::mem::replace(&mut seen[usize::from(m.function - 900)], true)
            {
                return Err(SecurityError::Field("security function"));
            }
            if !(1..=2).contains(&m.process)
                || !(1..=2048).contains(&m.return_length)
                || !(1..=4).contains(&m.dialog_scope)
                || m.sms_account > 2
                || !matches!(m.order_account, 0 | 2)
                || m.initialization > 2
                || m.medium_name > 2
                || m.active_media.is_some_and(|v| v > 9)
            {
                return Err(SecurityError::Field("method limits"));
            }
            if m.process == 1 && (self.hash_algorithm == 0 || m.dialog_scope != 4 || m.cancellation)
            {
                return Err(SecurityError::Field("process variant"));
            }
            an(&m.technical_id, 30)?;
            an(&m.name, 30)?;
            an(&m.return_label, 30)?;
            let scheme = m.scheme.as_deref();
            match scheme {
                None | Some("HHD" | "HHDUC" | "HHDOPT1" | "mobileTAN") => (),
                Some("App" | "Decoupled" | "DecoupledPush") if v7 => (),
                _ => return Err(SecurityError::Field("standard method")),
            }
            if let Some(version) = &m.scheme_version {
                an(version, 10)?;
            } else if matches!(scheme, Some("HHD" | "HHDOPT1")) {
                return Err(SecurityError::Field("method version"));
            }
            let decoupled = matches!(scheme, Some("Decoupled" | "DecoupledPush"));
            if decoupled && m.process != 2 {
                return Err(SecurityError::Field("decoupled process"));
            }
            if m.input.is_some() == decoupled
                || m.input
                    .as_ref()
                    .is_some_and(|v| v.length > 99 || !(1..=2).contains(&v.format))
            {
                return Err(SecurityError::Field("TAN input"));
            }
            if m.polling.is_some() != (scheme == Some("Decoupled"))
                || m.polling
                    .as_ref()
                    .is_some_and(|p| p.limit > 999 || p.initial_delay > 999 || p.retry_delay > 999)
            {
                return Err(SecurityError::Field("polling"));
            }
        }
        Ok(())
    }
}

/// Encodes a yes/no data element.
fn yn(v: bool) -> &'static [u8] {
    if v { b"J" } else { b"N" }
}

impl Params {
    /// Writes a bank parameter segment referencing the `HKVVB` request.
    pub fn write(
        &self,
        w: &mut MessageWriter<'_>,
        seq: u16,
        reference: Option<u16>,
    ) -> Result<(), SecurityError> {
        let (version, ad) = match self {
            Self::V6(ad) => (6, ad),
            Self::V7(ad) => (7, ad),
        };
        let reference = reference.ok_or(SecurityError::Field("segment reference"))?;
        ad.validate(version == 7)?;
        w.append_with_reference("HITANS", seq, version, Some(reference), |seg| {
            ad.header.write(seg);
            let mut g = seg.deg();
            g.de(yn(ad.one_step))
                .de(yn(ad.multiple_orders))
                .de(ad.hash_algorithm);
            for (i, m) in ad.methods.iter().enumerate() {
                m.write(&mut g, version == 7, i + 1 < ad.methods.len())?;
            }
            Ok(())
        })?;
        Ok(())
    }
}

impl Method {
    /// Pads interior method records to their full positional width.
    fn write(&self, g: &mut DegWriter<'_>, v7: bool, pad: bool) -> Result<(), WriteError> {
        g.de(self.function)
            .de(self.process)
            .de(WireText::an(&self.technical_id)?)
            .de(WireText::an(self.scheme.as_deref().unwrap_or_default())?)
            .de(WireText::an(
                self.scheme_version.as_deref().unwrap_or_default(),
            )?)
            .de(WireText::an(&self.name)?);
        let empty = &b""[..];
        if let Some(i) = &self.input {
            g.de(i.length).de(i.format);
        } else {
            g.de(empty).de(empty);
        }
        g.de(WireText::an(&self.return_label)?)
            .de(self.return_length)
            .de(yn(self.multiple_tans))
            .de(self.dialog_scope)
            .de(yn(self.cancellation))
            .de(self.sms_account)
            .de(self.order_account)
            .de(yn(self.challenge_class))
            .de(yn(self.structured))
            .de([b"00", b"01", b"02"][usize::from(self.initialization)].as_slice())
            .de(self.medium_name)
            .de(yn(self.hhd_answer));
        if let Some(v) = self.active_media {
            g.de(v);
        } else if pad || self.polling.is_some() {
            g.de(empty);
        }
        if let Some(p) = &self.polling {
            g.de(p.limit).de(p.initial_delay).de(p.retry_delay);
            if let Some(v) = p.manual {
                g.de(yn(v));
            } else if pad || p.automated.is_some() {
                g.de(empty);
            }
            if let Some(v) = p.automated {
                g.de(yn(v));
            } else if pad {
                g.de(empty);
            }
        } else if v7 && pad {
            for _ in 0..5 {
                g.de(empty);
            }
        }
        Ok(())
    }
}
