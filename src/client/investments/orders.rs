//! Securities instructions and their bank disclosures.

use jiff::civil::Date;

use super::order_reads::{OrderReference, OrderState};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
    },
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        NationalAccount,
        schema::layouts::{ReferenzAufWichtigeInformationenV2, WichtigeInformationenV2},
    },
    segments::{
        SegmentPayload,
        hi::{Hiwph3, Hiwphs3, Hiwps3, Hiwpss3},
        hk::{Hkwph3, Hkwps3},
    },
    transport::Transport,
};

pub mod amend;
pub mod mt502;
pub mod placement;
pub mod subscription;

/// Resolves the selected depot and negotiates the highest permitted layout.
fn order_context<T: Transport>(
    client: &Client<T>,
    id: &AccountId,
    job: &'static str,
    parameter: &'static str,
    versions: &[u16],
) -> Result<(NationalAccount, u16), Error> {
    client.ensure_active()?;
    let caps = client.capabilities();
    let version = caps.negotiate(id, job, parameter, versions)?;
    let depot = caps
        .account(id)?
        .account
        .clone()
        .ok_or(Error::Unsupported("depot lacks a national identifier"))?;
    Ok((depot, version))
}

/// Reads the bank's version-specific constraints for a negotiated layout.
fn params<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported("missing securities order parameters"))?
        .decode_as::<P>()
        .map_err(Error::Decode)
}

/// Identifies a revision of one bank's general or category-specific notice.
/// Never reuse cached revisions across banks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoticeVersion {
    /// Security category, or `None` for a general notice.
    pub category: Option<String>,
    /// Publication date.
    pub date: Date,
    /// Version within the publication date.
    pub version: u64,
}

impl NoticeVersion {
    /// Encodes the notice kind consistently with its category.
    fn wire(&self) -> ReferenzAufWichtigeInformationenV2 {
        ReferenzAufWichtigeInformationenV2 {
            art_der_wichtigen_informationen: if self.category.is_some() { "2" } else { "1" }.into(),
            kategorie_der_wichtigen_informationen: self.category.clone(),
            datum: self.date,
            versionsnummer: self.version,
        }
    }
}

/// A bank disclosure requiring explicit customer review.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notice {
    /// Revision to acknowledge only after displaying the text.
    pub revision: NoticeVersion,
    /// Disclosure text.
    pub text: String,
}

impl TryFrom<WichtigeInformationenV2> for Notice {
    type Error = Error;

    fn try_from(value: WichtigeInformationenV2) -> Result<Self, Error> {
        let category = value.kategorie_der_wichtigen_informationen;
        if !matches!(
            (value.art_der_wichtigen_informationen.as_str(), &category),
            ("1", None) | ("2", Some(_))
        ) {
            return Err(Error::Protocol(
                "notice category does not match notice kind",
            ));
        }
        Ok(Self {
            revision: NoticeVersion {
                category,
                date: value.datum,
                version: value.versionsnummer,
            },
            text: value.wertpapierhinweis,
        })
    }
}

/// Rejects duplicate categories rather than acknowledging conflicting revisions.
fn check_revisions(revisions: &[NoticeVersion]) -> Result<(), Error> {
    if revisions.len() > 99
        || revisions.iter().enumerate().any(|(i, entry)| {
            entry.version > 999
                || entry
                    .category
                    .as_ref()
                    .is_some_and(|c| c.trim().is_empty() || c.chars().count() > 30)
                || revisions[..i]
                    .iter()
                    .any(|old| old.category == entry.category)
        })
    {
        return Err(Error::Protocol("invalid or conflicting notice revisions"));
    }
    Ok(())
}

/// Only a routine securities warning can accompany an explicit resubmission.
/// Unknown feedback, partial fills and acknowledgements require reconciliation.
fn review_feedback(codes: &[ResponseCode]) -> bool {
    codes.iter().all(|c| c.message.code() == "3060")
}

/// The bank's response to a cancellation instruction, not a promise of execution.
#[derive(Debug)]
pub struct CancellationReceipt {
    /// Bank's resend flag, not authorization to repeat the cancellation.
    /// Check the order status if execution or delivery is uncertain.
    pub bank_requests_resubmission: bool,
    /// Bank's instruction reference.
    pub instruction_id: Option<String>,
    /// Bank's order number.
    pub order_number: Option<String>,
    /// Bank's securities order status; an accepted instruction can still race
    /// with execution of the original order.
    pub status: Option<OrderState>,
    /// Instructions or caveats, including intervening fills.
    pub information: Option<String>,
    /// Disclosures to display before taking further action.
    pub notices: Vec<Notice>,
    /// Referenced feedback; acceptance alone does not mean cancellation.
    pub feedback: Vec<ResponseCode>,
}

impl<T: Transport> Client<T> {
    /// Retrieves changed bank notices for a depot, optionally for one order.
    /// Supply only this bank's cached revisions. An empty slice asks for all.
    pub fn order_notices(
        &mut self,
        depot: &AccountId,
        order: Option<&OrderReference>,
        known: &[NoticeVersion],
    ) -> Operation<impl Future<Output = Result<Vec<Notice>, Error>>> {
        self.steps.clone().run(async move {
            let (depot, _) = order_context(self, depot, "HKWPH", "HIWPHS", &[3])?;
            check_revisions(known)?;
            if let Some(order) = order {
                order.validate()?;
            }
            let p = params::<Hiwphs3>(self.capabilities())?.parameter_wichtige_informationen;
            let (instruction, number) = order.map(OrderReference::parts).unwrap_or_default();
            if (instruction.is_some() && !p.auftragsidentifikation_erlaubt)
                || (number.is_some() && !p.ordernummer_erlaubt)
                || known
                    .iter()
                    .filter_map(|v| v.category.as_ref())
                    .any(|c| !p.zulaessige_kategorien.contains(c))
            {
                return Err(Error::Unsupported("bank does not allow this notice filter"));
            }
            let result = self
                .exchange(Hkwph3 {
                    depot,
                    auftragsidentifikation: instruction,
                    ordernummer: number,
                    referenz_auf_wichtige_informationen: known
                        .iter()
                        .map(NoticeVersion::wire)
                        .collect(),
                })
                .await?;
            if result.codes.iter().any(|c| c.message.code() == "3040") {
                return Err(Error::Protocol(
                    "unexpected continuation for securities notices",
                ));
            }
            let [reply]: [Hiwph3; 1] = super::records(&result)?
                .try_into()
                .map_err(|_| Error::Protocol("expected one securities notices response"))?;
            let mut notices: Vec<_> = reply
                .wichtige_informationen
                .into_iter()
                .map(Notice::try_from)
                .collect::<Result<_, _>>()?;
            notices.retain(|n| !known.contains(&n.revision));
            Ok(notices)
        })
    }

    /// Requests cancellation once; acceptance is subject to intervening execution.
    /// Pass all currently held revisions explicitly acknowledged by the customer
    /// when the bank requires them. Never retry after an ambiguous response.
    pub fn cancel_order(
        &mut self,
        depot: &AccountId,
        order: &OrderReference,
        acknowledged: &[NoticeVersion],
    ) -> Operation<impl Future<Output = Result<CancellationReceipt, Error>>> {
        self.steps.clone().run(async move {
            let (depot, _) = order_context(self, depot, "HKWPS", "HIWPSS", &[3])?;
            order.validate()?;
            check_revisions(acknowledged)?;
            let p = params::<Hiwpss3>(self.capabilities())?;
            if !p.wichtige_informationen_verpflichtend && !acknowledged.is_empty() {
                return Err(Error::Unsupported(
                    "bank forbids notice references for cancellation",
                ));
            }
            let (instruction, number) = order.parts();
            let result = self
                .exchange(Hkwps3 {
                    depot: Some(depot),
                    auftragsidentifikation: instruction,
                    ordernummer: number,
                    referenz_auf_wichtige_informationen: acknowledged
                        .iter()
                        .map(NoticeVersion::wire)
                        .collect(),
                })
                .await?;
            cancellation_receipt(result)
        })
    }
}

/// Distinguishes a referenced bank decision from an incomplete submission.
fn cancellation_receipt(result: ResponseSegments) -> Result<CancellationReceipt, Error> {
    if result.codes.iter().any(|c| c.message.code() == "3040") {
        return Err(Error::Protocol(
            "unexpected cancellation continuation; check order status",
        ));
    }
    let [reply]: [Hiwps3; 1] = super::records(&result)?.try_into().map_err(|_| {
        Error::Protocol("missing or ambiguous cancellation response; check order status")
    })?;
    Ok(CancellationReceipt {
        bank_requests_resubmission: reply.erneutes_senden_erforderlich,
        instruction_id: reply.auftragsidentifikation,
        order_number: reply.ordernummer,
        status: reply
            .wertpapierorderstatus
            .as_deref()
            .map(OrderState::try_from)
            .transpose()?,
        information: reply.auftragsbezogene_informationen,
        notices: reply
            .wichtige_informationen
            .into_iter()
            .map(Notice::try_from)
            .collect::<Result<_, _>>()?,
        feedback: result.codes,
    })
}

#[cfg(test)]
mod tests {
    use super::{Notice, OrderState, cancellation_receipt, review_feedback};
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        segments::hi::Hiwph3,
        wire::parse_message,
    };

    #[test]
    fn accepted_cancellation_preserves_intervening_fill_and_disclosure() {
        let data = parse_message(b"HIWPS:4:3:3+J+mutation+original+7+Partially filled+2:Shares:20250102:4:Read before confirming'").expect("wire");
        let receipt = cancellation_receipt(ResponseSegments {
            data,
            codes: vec![ResponseCode::new("0010".into(), "Accepted".into())],
        })
        .expect("receipt");
        assert_eq!(receipt.status, Some(OrderState::PartiallyExecuted));
        assert!(receipt.bank_requests_resubmission);
        assert_eq!(
            receipt.notices[0].revision.category.as_deref(),
            Some("Shares")
        );
        assert_eq!(receipt.order_number.as_deref(), Some("original"));
    }

    #[test]
    fn receipt_or_partial_execution_feedback_blocks_resubmission() {
        let feedback = |code: &str| ResponseCode::new(code.to_owned(), String::from("fixture"));
        for code in ["0010", "0020", "3000", "3040", "3820", "3999"] {
            assert!(!review_feedback(&[feedback("3060"), feedback(code)]));
        }
        assert!(review_feedback(&[feedback("3060")]));
    }

    #[test]
    fn conflicting_notice_kind_cannot_be_acknowledged() {
        let data =
            parse_message(b"HIWPH:4:3:3+1:Shares:20250102:4:Incorrect category'").expect("wire");
        let reply = data[0].decode_as::<Hiwph3>().expect("codec");
        assert!(
            reply
                .wichtige_informationen
                .into_iter()
                .map(Notice::try_from)
                .any(|n| n.is_err())
        );
    }
}
