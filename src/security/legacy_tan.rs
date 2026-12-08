//! Archived two-step TAN messages from PIN/TAN E.1.1 through E.1.5.
//! These codecs do not evaluate requirements conditional on bank parameters.

use sec::Secret;

use super::{SecurityError, binary, groups, shape, text};
use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, WireText},
};

pub mod request;
pub mod response;

/// Archived TAN payload, independent of the enclosing message numbering.
#[derive(Debug)]
pub enum LegacyTan {
    /// A customer authorization request.
    Request(Box<request::Request>),
    /// A bank challenge or acknowledgment.
    Response(Box<response::Response>),
}

/// Decodes an archived TAN request or response with its own version layout.
pub fn decode(s: &ParsedSegment) -> Result<LegacyTan, SecurityError> {
    if !(1..=5).contains(&s.version()) {
        return Err(SecurityError::Unsupported);
    }
    match s.seg_type() {
        "HKTAN" if s.reference().is_some() => Err(SecurityError::Field("request header reference")),
        "HKTAN" => Ok(LegacyTan::Request(Box::new(request::Request::decode(s)?))),
        "HITAN" if s.reference().is_none() => {
            Err(SecurityError::Field("response header reference"))
        }
        "HITAN" => Ok(LegacyTan::Response(Box::new(response::Response::decode(
            s,
        )?))),
        _ => Err(SecurityError::Unsupported),
    }
}

impl LegacyTan {
    /// Appends one segment, omitting trailing unoccupied positions.
    /// A response must reference its `HKTAN` segment number; a request has no reference.
    pub fn write_to(
        &self,
        number: u16,
        reference: Option<u16>,
        msg: &mut MessageWriter<'_>,
    ) -> Result<(), SecurityError> {
        let (kind, version, mut body) = match self {
            Self::Request(_) if reference.is_some() => {
                return Err(SecurityError::Field("request header reference"));
            }
            Self::Request(r) => ("HKTAN", r.version, r.body()?),
            Self::Response(_) if reference.is_none() => {
                return Err(SecurityError::Field("response header reference"));
            }
            Self::Response(r) => ("HITAN", r.version, r.body()?),
        };
        trim_groups(&mut body);
        msg.append_with_reference(kind, number, version, reference, |s| {
            for group in body {
                let mut out = s.deg();
                for element in group {
                    match element {
                        Element::Text(v) => {
                            out.de(WireText::an(v.reveal())?);
                        }
                        Element::Binary(v) => {
                            out.de_binary(v.reveal());
                        }
                        Element::Empty => {
                            out.de(WireText::an("")?);
                        }
                    }
                }
            }
            Ok(())
        })?;
        Ok(())
    }
}

/// Holds a positional field without losing binary framing or leaking its value.
#[derive(Clone, Debug)]
enum Element {
    /// A populated Latin-1 field.
    Text(Secret<String>),
    /// A length-delimited binary field.
    Binary(Secret<Vec<u8>>),
    /// An omitted component inside a group.
    Empty,
}

/// A positional data element group; an empty vector denotes an omitted group.
type Group = Vec<Element>;

/// Removes optional trailing groups from the canonical representation.
fn trim_groups(body: &mut Vec<Group>) {
    while body.last().is_some_and(Vec::is_empty) {
        body.pop();
    }
}

/// Preserves field positions and rejects shapes larger than any E.1 group.
fn parse_groups(s: &ParsedSegment, max: usize) -> Result<Vec<Group>, SecurityError> {
    groups(s, 1, max)?;
    let mut body = Vec::new();
    for i in 0..max {
        let Some(g) = s.deg(i) else { break };
        shape(s, i, 0, 9)?;
        let mut group = Vec::new();
        for (j, raw) in g.0.iter().enumerate() {
            group.push(if s.is_binary(i, j) {
                let limit = if s.seg_type() == "HITAN" && s.version() >= 4 && i == 4 {
                    shape(s, i, 1, 1)?;
                    crate::wire::MAX_BINARY_LENGTH
                } else {
                    256
                };
                Element::Binary(Secret::new(binary(s, i, j, limit)?.to_vec()))
            } else if raw.0.is_empty() {
                Element::Empty
            } else {
                Element::Text(Secret::new(text(s, i, j, 2048)?))
            });
        }
        if matches!(group.as_slice(), [Element::Empty]) {
            group.clear();
        }
        body.push(group);
    }
    trim_groups(&mut body);
    Ok(body)
}

/// Extracts an optional single bounded `an` field.
fn scalar_text(
    body: &[Group],
    idx: usize,
    max: usize,
) -> Result<Option<Secret<String>>, SecurityError> {
    match body.get(idx).map(Vec::as_slice).unwrap_or_default() {
        [] => Ok(None),
        [Element::Text(v)]
            if v.reveal().trim_matches(' ') == v.reveal()
                && WireText::an_required(v.reveal(), max, "text").is_ok() =>
        {
            Ok(Some(v.clone()))
        }
        _ => Err(SecurityError::Field("text field")),
    }
}

/// Extracts an optional single binary field, enforcing its length.
fn scalar_binary(
    body: &[Group],
    idx: usize,
    max: usize,
) -> Result<Option<Secret<Vec<u8>>>, SecurityError> {
    match body.get(idx).map(Vec::as_slice).unwrap_or_default() {
        [] => Ok(None),
        [Element::Binary(v)] if (1..=max).contains(&v.reveal().len()) => Ok(Some(v.clone())),
        _ => Err(SecurityError::Field("binary field")),
    }
}

/// Reads the mandatory archived TAN process code.
fn process(body: &[Group]) -> Result<u16, SecurityError> {
    match scalar_text(body, 0, 1)?
        .as_ref()
        .map(|v| v.reveal().as_bytes())
    {
        Some([c @ b'1'..=b'4']) => Ok(u16::from(*c - b'0')),
        _ => Err(SecurityError::Field("TAN process")),
    }
}

/// Builds a scalar text group or an empty placeholder.
fn text_group(value: &Option<Secret<String>>) -> Group {
    value.iter().cloned().map(Element::Text).collect()
}

/// Builds a scalar binary group or an empty placeholder.
fn binary_group(value: &Option<Secret<Vec<u8>>>) -> Group {
    value.iter().cloned().map(Element::Binary).collect()
}
