//! Verification results returned by the bank (`HIVPP`, version 1).

use super::{an, binary, group, member, opt_member, write_binary};
use crate::{
    extensions::{DecodePayload, Expiry, end, latin1, optional_scalar},
    field::Iban,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{DegWriter, SegmentWriter, WriteError},
    },
};

/// Status of the payee identity check for one transfer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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
    fn wire(self) -> &'static [u8] {
        match self {
            Self::Match => b"RCVC",
            Self::CloseMatch => b"RVMC",
            Self::NoMatch => b"RVNM",
            Self::NotApplicable => b"RVNA",
            Self::Pending => b"PDNG",
        }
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

    /// Checks the conditional result details and writes the group.
    fn write(&self, out: &mut DegWriter) -> Result<(), WriteError> {
        if self.differing_name.is_some()
            != (self.code == ResultCode::CloseMatch && self.other_identifier.is_none())
        {
            return Err(WriteError::InvalidField("differing recipient name"));
        }
        if self.reason.is_some() && self.code != ResultCode::NotApplicable {
            return Err(WriteError::InvalidField("RVNA reason"));
        }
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
        out.de(self.code.wire());
        if let Some(reason) = &self.reason {
            out.de(an(reason, 256, "RVNA reason")?);
        }
        Ok(())
    }
}

/// Mutually exclusive result representations.
#[derive(Clone, Debug, Eq, PartialEq)]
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

/// Bank response to a verification request or continuation poll.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Hivpp {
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

impl SegmentPayload for Hivpp {
    const TYPE: &'static str = "HIVPP";
    const VERSION: u16 = 1;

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
}

impl DecodePayload for Hivpp {
    fn decode_body(seg: &ParsedSegment) -> Result<Self, WriteError> {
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
    }
}

#[cfg(test)]
mod tests {
    use super::{Hivpp, ResultCode, VerificationResult};
    use crate::{extensions::decode, segments::Segment, wire::writer::MessageWriter};

    /// Compares the canonical output to an independently constructed fixture.
    fn round_trip(wire: &[u8]) -> Hivpp {
        let payload = decode::<Hivpp>(wire).expect("valid HIVPP fixture");
        let mut bytes = Vec::new();
        Segment::new(4, payload.clone())
            .write_to(&mut MessageWriter::new(&mut bytes))
            .expect("serializable fixture");
        assert_eq!(bytes, wire);
        payload
    }

    /// Covers the complete close-match response with binary and Latin-1 data.
    #[test]
    fn close_match_with_expiry_and_disclosure() {
        let result = round_trip(b"HIVPP:4:1+@3@+\x00'+20280229:230105++++DE123::M\xfcller?+Co::RVMC+Confirm?: mismatch'");
        assert_eq!(result.vop_id.as_deref(), Some(b"+\x00'".as_slice()));
        let expiry = result.expiry.expect("expiration date and time");
        assert_eq!(expiry.date.to_string(), "2028-02-29");
        assert_eq!(
            expiry.time.expect("expiration time").to_string(),
            "23:01:05"
        );
        let Some(VerificationResult::Single(single)) = result.result else {
            panic!("expected single transaction")
        };
        assert_eq!(single.code, ResultCode::CloseMatch);
        assert_eq!(single.differing_name.as_deref(), Some("M\u{fc}ller+Co"));
        assert_eq!(result.disclosure.as_deref(), Some("Confirm: mismatch"));
    }

    /// Distinguishes interim reports, pending responses and date-only expiry.
    #[test]
    fn report_delivery_and_omissions() {
        let result = round_trip(b"HIVPP:4:1+++@1@p+pain.002+@4@'?:@+++0'");
        assert_eq!(result.wait_seconds, Some(0));
        assert_eq!(
            result.result,
            Some(VerificationResult::Report {
                descriptor: "pain.002".into(),
                data: b"'?:@".to_vec()
            })
        );
        round_trip(b"HIVPP:4:1++++++DE123::::PDNG'");
        let result = round_trip(b"HIVPP:4:1+@1@x+20250101++++DE123:::LEI:RVMC'");
        assert_eq!(result.expiry.expect("date only").time, None);
        round_trip(b"HIVPP:4:1+@1@x+++++DE123::::RVNA:timeout'");
    }

    /// Rejects inconsistent status details, wrong field framing and bad dates.
    #[test]
    fn invalid_bodies() {
        for wire in [
            "HIVPP:4:1+plain'",
            "HIVPP:4:1+@0@'",
            "HIVPP:4:1++20280101'",
            "HIVPP:4:1+@1@x+20270229'",
            "HIVPP:4:1+@1@x+20281231:125960'",
            "HIVPP:4:1+@1@x+20281231:12345'",
            "HIVPP:4:1+@1@x+20281231:@6@000000'",
            "HIVPP:4:1++++pain.002'",
            "HIVPP:4:1+++++@1@x'",
            "HIVPP:4:1++++pain.002+text'",
            "HIVPP:4:1++++pain.002+@1@x+DE::::PDNG'",
            "HIVPP:4:1++++++DE::::PNDG'",
            "HIVPP:4:1++++++DE::::RCVC'",
            "HIVPP:4:1+@1@x+++++DE::::PDNG'",
            "HIVPP:4:1+@1@x+++++DE::::RVMC'",
            "HIVPP:4:1+@1@x+++++DE::N:ID:RVMC'",
            "HIVPP:4:1+@1@x+++++DE::N::RCVC'",
            "HIVPP:4:1+@1@x+++++DE::::RVNM:reason'",
            "HIVPP:4:1++++++DE::::@4@PDNG'",
            "HIVPP:4:1++++++DE::::PDNG::extra'",
            "HIVPP:4:1++++++++01'",
            "HIVPP:4:1++++++++1+'",
        ] {
            assert!(decode::<Hivpp>(wire.as_bytes()).is_err(), "accepted {wire}");
        }
    }
}
