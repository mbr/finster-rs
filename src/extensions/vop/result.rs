//! Verification results returned by the bank (`HIVPP`, version 1).

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use crate::{
    extensions::{Binary, BinaryRef, Expiry, OptionalText},
    field::Iban,
    wire::writer::{WireText, WriteError},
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

impl TryFrom<String> for ResultCode {
    type Error = WriteError;

    fn try_from(code: String) -> Result<Self, WriteError> {
        match code.as_str() {
            "RCVC" => Ok(Self::Match),
            "RVMC" => Ok(Self::CloseMatch),
            "RVNM" => Ok(Self::NoMatch),
            "RVNA" => Ok(Self::NotApplicable),
            "PDNG" => Ok(Self::Pending),
            _ => Err(WriteError::InvalidField("VOP result code")),
        }
    }
}

impl Serialize for ResultCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match self {
            Self::Match => "RCVC",
            Self::CloseMatch => "RVMC",
            Self::NoMatch => "RVNM",
            Self::NotApplicable => "RVNA",
            Self::Pending => "PDNG",
        })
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
                WireText::an_required(&descriptor, 256, "report descriptor")?;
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
                WireText::an_required(descriptor, 256, "report descriptor")?;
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
            WireText::an_required(text, 65535, "VOP disclosure")?;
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

extension_payload!(Hivpp1, "HIVPP");
