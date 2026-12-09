//! Maps the versioned flat method records to positional Serde values.

use super::{Method, Polling, SecurityError, TanInput};
use crate::{
    field::job::JobParameters,
    security::pins::job,
    serde::value::{Body, Element, Group},
};

/// Separates the three scalar job groups from the repeated method group.
pub(super) fn split(body: &Body) -> Result<(JobParameters, &[Element]), SecurityError> {
    let [_, _, _, params] = body.0.as_slice() else {
        return Err(SecurityError::Field("group count"));
    };
    Ok((job::decode(&body.0[..3])?, &params.0))
}

/// Reads consecutive elements without consuming slots of the following record.
pub(super) struct Fields<'a>(&'a [Element]);

impl<'a> Fields<'a> {
    /// Starts at the beginning of a group or record.
    pub(super) fn new(elements: &'a [Element]) -> Self {
        Self(elements)
    }

    /// Reads an optional text slot, distinguishing omission from binary framing.
    fn optional(&mut self) -> Result<Option<&'a str>, SecurityError> {
        match self.0.split_off_first() {
            None | Some(Element::Omitted) => Ok(None),
            Some(Element::Text(s)) => Ok(Some(s)),
            Some(Element::Binary(_)) => Err(SecurityError::Field("method text")),
        }
    }

    /// Reads a mandatory text slot.
    fn text(&mut self) -> Result<&'a str, SecurityError> {
        self.optional()?
            .ok_or(SecurityError::Field("missing method field"))
    }

    /// Parses canonical decimals; domain validation further bounds each width.
    fn decimal(s: &str) -> Result<u16, SecurityError> {
        if !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0')) {
            return Err(SecurityError::Field("number"));
        }
        s.parse().map_err(|_| SecurityError::Field("number"))
    }

    /// Reads a mandatory decimal.
    pub(super) fn number(&mut self) -> Result<u16, SecurityError> {
        Self::decimal(self.text()?)
    }

    /// Parses an explicit boolean.
    fn boolean(s: &str) -> Result<bool, SecurityError> {
        match s {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(SecurityError::Field("yes/no")),
        }
    }

    /// Reads a mandatory boolean.
    pub(super) fn flag(&mut self) -> Result<bool, SecurityError> {
        Self::boolean(self.text()?)
    }

    /// Chunks the repeated fields, allowing only the final record to be short.
    pub(super) fn methods(self, v7: bool) -> Result<Vec<Method>, SecurityError> {
        let width = if v7 { 26 } else { 21 };
        if !(20..=98 * width).contains(&self.0.len()) {
            return Err(SecurityError::Field("method count"));
        }
        self.0
            .chunks(width)
            .map(|record| Self(record).method(v7))
            .collect()
    }

    /// Reads the common fields and any conditional polling suffix.
    fn method(mut self, v7: bool) -> Result<Method, SecurityError> {
        let function = self.number()?;
        let process = self.number()?;
        let technical_id = self.text()?.to_owned();
        let scheme = self.optional()?.map(str::to_owned);
        let scheme_version = self.optional()?.map(str::to_owned);
        let name = self.text()?.to_owned();
        let input = match (self.optional()?, self.optional()?) {
            (None, None) => None,
            (Some(l), Some(f)) => Some(TanInput {
                length: Self::decimal(l)?,
                format: Self::decimal(f)?,
            }),
            _ => return Err(SecurityError::Field("TAN input")),
        };
        Ok(Method {
            function,
            process,
            technical_id,
            scheme,
            scheme_version,
            name,
            input,
            return_label: self.text()?.to_owned(),
            return_length: self.number()?,
            multiple_tans: self.flag()?,
            dialog_scope: self.number()?,
            cancellation: self.flag()?,
            sms_account: self.number()?,
            order_account: self.number()?,
            challenge_class: self.flag()?,
            structured: self.flag()?,
            initialization: match self.text()? {
                "00" => 0,
                "01" => 1,
                "02" => 2,
                _ => return Err(SecurityError::Field("initialization mode")),
            },
            medium_name: self.number()?,
            hhd_answer: self.flag()?,
            active_media: self.optional()?.map(Self::decimal).transpose()?,
            polling: if v7 && self.0.iter().any(|e| !matches!(e, Element::Omitted)) {
                Some(Polling {
                    limit: self.number()?,
                    initial_delay: self.number()?,
                    retry_delay: self.number()?,
                    manual: self.optional()?.map(Self::boolean).transpose()?,
                    automated: self.optional()?.map(Self::boolean).transpose()?,
                })
            } else {
                None
            },
        })
    }
}

/// Constructs a text element with its domain-specific lexical representation.
fn text(v: impl ToString) -> Element {
    Element::Text(v.to_string())
}

/// Constructs a FinTS boolean element.
fn flag(v: bool) -> Element {
    text(if v { "J" } else { "N" })
}

/// Emits full-width interior records and removes only trailing absent slots.
pub(super) fn body(
    header: JobParameters,
    one_step: bool,
    multiple_orders: bool,
    hash_algorithm: u16,
    methods: &[Method],
    v7: bool,
) -> Body {
    let mut groups = Vec::from(job::encode(header));
    let mut e = vec![flag(one_step), flag(multiple_orders), text(hash_algorithm)];
    for m in methods {
        e.extend([
            text(m.function),
            text(m.process),
            text(&m.technical_id),
            m.scheme.as_ref().map_or(Element::Omitted, text),
            m.scheme_version.as_ref().map_or(Element::Omitted, text),
            text(&m.name),
            m.input
                .as_ref()
                .map_or(Element::Omitted, |i| text(i.length)),
            m.input
                .as_ref()
                .map_or(Element::Omitted, |i| text(i.format)),
            text(&m.return_label),
            text(m.return_length),
            flag(m.multiple_tans),
            text(m.dialog_scope),
            flag(m.cancellation),
            text(m.sms_account),
            text(m.order_account),
            flag(m.challenge_class),
            flag(m.structured),
            text(format!("{:02}", m.initialization)),
            text(m.medium_name),
            flag(m.hhd_answer),
            m.active_media.map_or(Element::Omitted, text),
        ]);
        if v7 {
            let p = m.polling.as_ref();
            e.extend([
                p.map_or(Element::Omitted, |p| text(p.limit)),
                p.map_or(Element::Omitted, |p| text(p.initial_delay)),
                p.map_or(Element::Omitted, |p| text(p.retry_delay)),
                p.and_then(|p| p.manual).map_or(Element::Omitted, flag),
                p.and_then(|p| p.automated).map_or(Element::Omitted, flag),
            ]);
        }
    }
    while matches!(e.last(), Some(Element::Omitted)) {
        e.pop();
    }
    groups.push(Group(e));
    Body(groups)
}
