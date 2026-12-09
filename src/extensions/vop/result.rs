//! Verification results returned by the bank (`HIVPP`, version 1).

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use super::{an, binary, group, member, opt_member, write_binary};
use crate::{
    extensions::{
        Binary, BinaryRef, Expiry, OptionalText, end, latin1, optional_scalar, validated,
    },
    field::Iban,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{DegWriter, SegmentWriter, WriteError},
    },
};

/// Status of the payee identity check for one transfer.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub enum ResultCode {
    /// Payee identity matched.
    Match,
    /// A similar identity was found.
    CloseMatch,
    /// Payee identity did not match.
    NoMatch,
    /// Verification could not be performed.
    NotApplicable,
    /// The receiving bank has not yet responded.
    Pending,
}

impl ResultCode {
    /// Reads the single-transaction code (distinct from a report's XML status).
    fn read(code: &[u8]) -> Result<Self, WriteError> {
        match code {
            b"RCVC" => Ok(Self::Match),
            b"RVMC" => Ok(Self::CloseMatch),
            b"RVNM" => Ok(Self::NoMatch),
            b"RVNA" => Ok(Self::NotApplicable),
            b"PDNG" => Ok(Self::Pending),
            _ => Err(WriteError::InvalidField("VOP result code")),
        }
    }

    /// Returns the four-byte FinTS code.
    fn wire(self) -> &'static str {
        match self {
            Self::Match => "RCVC",
            Self::CloseMatch => "RVMC",
            Self::NoMatch => "RVNM",
            Self::NotApplicable => "RVNA",
            Self::Pending => "PDNG",
        }
    }
}

impl TryFrom<String> for ResultCode {
    type Error = WriteError;

    fn try_from(code: String) -> Result<Self, WriteError> {
        Self::read(code.as_bytes())
    }
}

impl Serialize for ResultCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.wire())
    }
}

/// Result for an individual transfer, in lieu of a payment status report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SingleResult {
    /// Recipient account submitted for verification.
    pub iban: Iban,
    /// Additional recipient account information.
    pub iban_details: Option<String>,
    /// Suggested recipient name for a close match by name.
    pub differing_name: Option<String>,
    /// Alternative identifier used instead of the name.
    pub other_identifier: Option<String>,
    /// Outcome of verification.
    pub code: ResultCode,
    /// Explanation supplied when verification was not applicable.
    pub reason: Option<String>,
}

/// Describes the positional widths independently of the status relationships.
#[derive(Deserialize, Serialize)]
#[serde(remote = "SingleResult")]
struct SingleFields {
    /// Recipient account.
    iban: Iban,
    /// Supplementary account details.
    #[serde(with = "OptionalText::<140>")]
    iban_details: Option<String>,
    /// Close-match name.
    #[serde(with = "OptionalText::<140>")]
    differing_name: Option<String>,
    /// Alternative verification identifier.
    #[serde(with = "OptionalText::<256>")]
    other_identifier: Option<String>,
    /// Outcome of the verification.
    code: ResultCode,
    /// Reason verification was not applicable.
    #[serde(with = "OptionalText::<256>")]
    reason: Option<String>,
}

impl SingleResult {
    /// Reads the positional single-transfer result group.
    fn read(seg: &ParsedSegment) -> Result<Self, WriteError> {
        group(seg, 5, 5, 6)?;
        let text = |i| opt_member(seg, 5, i).map(|v| v.map(latin1));
        Ok(Self {
            iban: latin1(member(seg, 5, 0)?)
                .parse()
                .map_err(|_| WriteError::InvalidField("recipient IBAN"))?,
            iban_details: text(1)?,
            differing_name: text(2)?,
            other_identifier: text(3)?,
            code: ResultCode::read(member(seg, 5, 4)?)?,
            reason: text(5)?,
        })
    }

    /// Checks relationships between the status and its conditional details.
    fn check_status(&self) -> Result<(), WriteError> {
        if self.differing_name.is_some()
            != (self.code == ResultCode::CloseMatch && self.other_identifier.is_none())
        {
            return Err(WriteError::InvalidField("differing recipient name"));
        }
        if self.reason.is_some() && self.code != ResultCode::NotApplicable {
            return Err(WriteError::InvalidField("RVNA reason"));
        }
        Ok(())
    }

    /// Writes the positional result group after checking conditional fields.
    fn write(&self, out: &mut DegWriter) -> Result<(), WriteError> {
        self.check_status()?;
        out.de(an(self.iban.as_str(), 34, "recipient IBAN")?);
        for (value, max, field) in [
            (&self.iban_details, 140, "IBAN information"),
            (&self.differing_name, 140, "differing recipient name"),
            (&self.other_identifier, 256, "other identifier"),
        ] {
            if let Some(text) = value {
                out.de(an(text, max, field)?);
            } else {
                out.de(b"".as_slice());
            }
        }
        out.de(self.code.wire().as_bytes());
        if let Some(reason) = &self.reason {
            out.de(an(reason, 256, "RVNA reason")?);
        }
        Ok(())
    }
}

impl Serialize for SingleResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.check_status().map_err(S::Error::custom)?;
        SingleFields::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for SingleResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let result = SingleFields::deserialize(deserializer)?;
        result.check_status().map_err(D::Error::custom)?;
        Ok(result)
    }
}

/// Mutually exclusive result representations.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "ResultSlots")]
pub enum VerificationResult {
    /// A possibly partial payment status report in the indicated format.
    Report {
        /// Format descriptor negotiated with the bank.
        descriptor: String,
        /// Opaque report bytes for this delivery.
        data: Vec<u8>,
    },
    /// A structured response for an individual transfer.
    Single(SingleResult),
}

/// Adjacent descriptor, report, and single-result groups on the wire.
#[derive(Deserialize, Serialize)]
struct ResultSlots<T = String, B = Binary, S = SingleResult>(Option<T>, Option<B>, Option<S>);

/// Borrowed result groups used during encoding.
type BorrowedResult<'a> = ResultSlots<&'a str, BinaryRef<'a>, &'a SingleResult>;

impl ResultSlots {
    /// Interprets an absent result or exactly one complete representation.
    fn into_result(self) -> Result<Option<VerificationResult>, WriteError> {
        match self {
            Self(Some(descriptor), Some(Binary(data)), None) => {
                an(&descriptor, 256, "report descriptor")?;
                Ok(Some(VerificationResult::Report { descriptor, data }))
            }
            Self(None, None, single) => Ok(single.map(VerificationResult::Single)),
            _ => Err(WriteError::InvalidField("VOP result representation")),
        }
    }
}

impl TryFrom<ResultSlots> for VerificationResult {
    type Error = WriteError;

    fn try_from(slots: ResultSlots) -> Result<Self, WriteError> {
        slots
            .into_result()?
            .ok_or(WriteError::InvalidField("missing VOP result"))
    }
}

impl VerificationResult {
    /// Places the active representation in its positional groups.
    fn slots(&self) -> Result<BorrowedResult<'_>, WriteError> {
        Ok(match self {
            Self::Report { descriptor, data } => {
                an(descriptor, 256, "report descriptor")?;
                ResultSlots(Some(descriptor), Some(BinaryRef(data)), None)
            }
            Self::Single(single) => ResultSlots(None, None, Some(single)),
        })
    }
}

impl Serialize for VerificationResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.slots()
            .map_err(S::Error::custom)?
            .serialize(serializer)
    }
}

/// Bank response to a verification request or continuation poll.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(try_from = "ResponseSlots")]
pub struct Hivpp1 {
    /// Identifier released on completion, for use in subsequent authorization.
    /// Report completeness across deliveries is a dialog-level condition.
    pub vop_id: Option<Vec<u8>>,
    /// Optional validity limit for the identifier.
    pub expiry: Option<Expiry>,
    /// Opaque identifier to return in the next poll.
    pub polling_id: Option<Vec<u8>>,
    /// Verification data, when available.
    pub result: Option<VerificationResult>,
    /// Disclosure to display before authorization despite a discrepancy.
    pub disclosure: Option<String>,
    /// Delay in seconds before requesting the next delivery.
    pub wait_seconds: Option<u8>,
}

/// Flat positional layout; result alternatives occupy separate groups.
#[derive(Deserialize, Serialize)]
struct ResponseSlots<T = String, B = Binary, S = SingleResult> {
    /// Completed identifier.
    id: Option<B>,
    /// Identifier validity deadline.
    expiry: Option<Expiry>,
    /// Continuation identifier.
    poll: Option<B>,
    /// Report format.
    descriptor: Option<T>,
    /// Report payload.
    report: Option<B>,
    /// Structured verification outcome.
    single: Option<S>,
    /// Authorization notice.
    disclosure: Option<T>,
    /// Polling interval.
    wait: Option<u8>,
}

impl Hivpp1 {
    /// Checks relationships between result, identifiers and polling fields.
    fn check_fields(&self) -> Result<(), WriteError> {
        if self.expiry.is_some() && self.vop_id.is_none() {
            return Err(WriteError::InvalidField("expiry without VOP ID"));
        }
        if let Some(VerificationResult::Single(single)) = &self.result
            && self.vop_id.is_some() == (single.code == ResultCode::Pending)
        {
            return Err(WriteError::InvalidField("VOP ID for single result"));
        }
        if let Some(text) = &self.disclosure {
            an(text, 65535, "VOP disclosure")?;
        }
        if self.wait_seconds.is_some_and(|wait| wait > 9) {
            return Err(WriteError::InvalidField("VOP polling delay"));
        }
        Ok(())
    }
}

impl TryFrom<ResponseSlots> for Hivpp1 {
    type Error = WriteError;

    fn try_from(slots: ResponseSlots) -> Result<Self, WriteError> {
        let value = Self {
            vop_id: slots.id.map(|v| v.0),
            expiry: slots.expiry,
            polling_id: slots.poll.map(|v| v.0),
            result: ResultSlots(slots.descriptor, slots.report, slots.single).into_result()?,
            disclosure: slots.disclosure,
            wait_seconds: slots.wait,
        };
        value.check_fields()?;
        Ok(value)
    }
}

impl Serialize for Hivpp1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.check_fields().map_err(S::Error::custom)?;
        let ResultSlots(descriptor, report, single) = self
            .result
            .as_ref()
            .map(VerificationResult::slots)
            .transpose()
            .map_err(S::Error::custom)?
            .unwrap_or(ResultSlots(None, None, None));
        ResponseSlots {
            id: self.vop_id.as_deref().map(BinaryRef),
            expiry: self.expiry,
            poll: self.polling_id.as_deref().map(BinaryRef),
            descriptor,
            report,
            single,
            disclosure: self.disclosure.as_deref(),
            wait: self.wait_seconds,
        }
        .serialize(serializer)
    }
}

impl SegmentPayload for Hivpp1 {
    const TYPE: &'static str = "HIVPP";
    const VERSION: u16 = 1;

    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }

    fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
        let mut next = 0;
        let mut advance = |out: &mut SegmentWriter, index| {
            for _ in next..index {
                out.deg();
            }
            next = index + 1;
        };
        if let Some(id) = &self.vop_id {
            advance(out, 0);
            write_binary(out, id)?;
        }
        if let Some(expiry) = self.expiry {
            if self.vop_id.is_none() {
                return Err(WriteError::InvalidField("expiry without VOP ID"));
            }
            advance(out, 1);
            expiry.write(&mut out.deg())?;
        }
        if let Some(id) = &self.polling_id {
            advance(out, 2);
            write_binary(out, id)?;
        }
        match &self.result {
            Some(VerificationResult::Report { descriptor, data }) => {
                advance(out, 3);
                out.deg().de(an(descriptor, 256, "report descriptor")?);
                advance(out, 4);
                write_binary(out, data)?;
            }
            Some(VerificationResult::Single(single)) => {
                if self.vop_id.is_some() == (single.code == ResultCode::Pending) {
                    return Err(WriteError::InvalidField("VOP ID for single result"));
                }
                advance(out, 5);
                single.write(&mut out.deg())?;
            }
            None => (),
        }
        if let Some(disclosure) = &self.disclosure {
            advance(out, 6);
            out.deg().de(an(disclosure, 65535, "VOP disclosure")?);
        }
        if let Some(wait) = self.wait_seconds {
            if wait > 9 {
                return Err(WriteError::InvalidField("VOP polling delay"));
            }
            advance(out, 7);
            out.deg().de(u16::from(wait));
        }
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 8)?;
            let expiry = Expiry::read(seg, 1)?;
            let has_single = seg.deg(5).is_some_and(|g| !g.0.is_empty());
            let result = match (optional_scalar(seg, 3)?, binary(seg, 4)?, has_single) {
                (Some(desc), Some(data), false) => Some(VerificationResult::Report {
                    descriptor: latin1(desc),
                    data,
                }),
                (None, None, true) => Some(VerificationResult::Single(SingleResult::read(seg)?)),
                (None, None, false) => None,
                _ => return Err(WriteError::InvalidField("VOP result representation")),
            };
            let wait_seconds = optional_scalar(seg, 7)?
                .map(|v| match v {
                    [b] if b.is_ascii_digit() => Ok(b - b'0'),
                    _ => Err(WriteError::InvalidField("VOP polling delay")),
                })
                .transpose()?;
            Ok(Self {
                vop_id: binary(seg, 0)?,
                expiry,
                polling_id: binary(seg, 2)?,
                result,
                disclosure: optional_scalar(seg, 6)?.map(latin1),
                wait_seconds,
            })
        })
    }
}
