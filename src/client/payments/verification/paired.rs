//! Single-signature PIN/TAN payee verification (VOP E.8.1).

use super::matching;
use crate::{
    client::{
        Client, Error, auth::AuthFlow, banking_now, payments::transfers::single::Single,
        session::Submission,
    },
    dialog::{MessageBuilder, Responses, request::ResponseSegments},
    field::{extensions::Expiry, security::tan::Process},
    segments::{
        SegmentPayload,
        hi::{Hitan6, Hitan7, Hivpas1, Hivpp1},
        hk::{Hkvpa1, Hkvpp1},
    },
    transport::Transport,
};

/// The exact order and bank token retained after invalidation of the first TAN.
pub(in crate::client::payments) struct Verified {
    /// Original XML and debtor account, never regenerated.
    pub(in crate::client::payments) payment: Single,
    /// Bank-issued approval token.
    confirmation: Hkvpa1,
    /// Expiration in German bank time.
    expiry: Option<Expiry>,
    /// Bank text requiring customer review.
    pub(in crate::client::payments) disclosure: Option<String>,
}

/// The bank either continued with the initial challenge or invalidated it.
pub(in crate::client::payments) enum Checked {
    /// Business feedback still requiring receipt validation.
    Submitted(ResponseSegments),
    /// Only a new authorization paired with `HKVPA` may proceed.
    Review(Box<Verified>),
}

/// Keeps the builder-assigned references with the exact submitted message.
struct Pair {
    /// Payment type bound to this challenge.
    job: &'static str,
    /// Companion order reference.
    companion: u16,
    /// Payment order reference.
    payment: u16,
    /// Authorization reference.
    tan: u16,
    /// Pinned method for this challenge.
    flow: AuthFlow,
    /// Full reply until both orders have been validated.
    reply: Responses,
}

impl Pair {
    /// Checks `3945` against this TAN, not the payment or the message.
    fn invalidated(&self) -> bool {
        let mut invalidated = false;
        for (reference, code) in self.reply.feedback() {
            match (reference, code.message.code()) {
                (None, "0010" | "3060") => (),
                (Some(n), "3945") if n == self.tan && !invalidated => invalidated = true,
                _ => return false,
            }
        }
        invalidated
            && self.reply.raw().iter().all(|s| {
                matches!(
                    s.seg_type(),
                    "HIRMG" | "HIRMS" | "HNSHK" | "HNSHA" | "HITAN"
                )
            })
            && (!self.reply.raw().iter().any(|s| s.seg_type() == "HITAN") || self.dummy())
    }

    /// Requires one inert process-4 response, never a live order reference.
    fn dummy(&self) -> bool {
        let mut replies = self.reply.raw().iter().filter(|s| s.seg_type() == "HITAN");
        let Some(s) = replies.next() else {
            return false;
        };
        if replies.next().is_some()
            || s.reference() != Some(self.tan)
            || s.version() != self.flow.version
        {
            return false;
        }
        let Ok((Process::Start, details)) = (match s.version() {
            6 => s.decode_as::<Hitan6>().map(|h| (h.process, h.details)),
            _ => s.decode_as::<Hitan7>().map(|h| (h.process, h.details)),
        }) else {
            return false;
        };
        details.hhd_uc.is_none()
            && details
                .order_reference
                .is_some_and(|s| s.reveal() == "noref")
            && details
                .challenge
                .is_some_and(|s| s.reveal() == "nochallenge")
    }

    /// Removes only the expected companion and its own status codes.
    fn take(&mut self, data: Option<&str>) -> Result<ResponseSegments, Error> {
        if self.reply.raw().iter().any(|s| {
            (s.seg_type() == "HIVPP" && s.reference() != Some(self.companion))
                || (s.reference() == Some(self.companion)
                    && s.seg_type() != "HIRMS"
                    && Some(s.seg_type()) != data)
        }) {
            return Err(Error::Protocol("misdirected payee verification response"));
        }
        Ok(self.reply.take_companion(self.companion))
    }

    /// Only the payment's own terminal status can confirm its submission.
    async fn finish<T: Transport>(self, client: &mut Client<T>) -> Result<ResponseSegments, Error> {
        client
            .finish_authorization(self.job, self.flow, self.payment, self.tan, self.reply)
            .await
    }
}

impl<T: Transport> Client<T> {
    /// Pairs the payee job, payment and first authorization in one message.
    async fn paired_payment(
        &mut self,
        companion: impl SegmentPayload,
        payment: &Single,
    ) -> Result<Pair, Error> {
        let (job, version) = payment.identity();
        let flow = self.authorization_flow(job)?.ok_or(Error::Unsupported(
            "payee check requires two-step authorization",
        ))?;
        let mut builder = MessageBuilder::new();
        let companion = builder.push(companion)?;
        let payment = payment.push(&mut builder)?;
        let tan = flow.start(&mut builder, job)?;
        let reply = self
            .send(
                builder,
                &self.auth.function(),
                Submission::Job(job, version),
                &[companion, payment, tan],
            )
            .await?;
        Ok(Pair {
            job,
            companion,
            payment,
            tan,
            flow,
            reply,
        })
    }

    /// Requires an exact match and the corresponding bank-directed control flow.
    pub(in crate::client::payments) async fn check_payment(
        &mut self,
        check: Hkvpp1,
        payment: Single,
    ) -> Result<Checked, Error> {
        let mut pair = self.paired_payment(check, &payment).await?;
        let companion = pair.take(Some("HIVPP"))?;
        let [segment] = companion.data.as_slice() else {
            return Err(Error::Protocol(
                "missing or ambiguous payee verification result",
            ));
        };
        let mut result = segment.decode_as::<Hivpp1>()?;
        let disclosure = result.disclosure.take();
        let document = payment.document()?;
        let matched = matching::check(&result, document);
        if matched.as_ref().is_ok_and(|notices| !notices.is_empty()) {
            return Err(Error::Unsupported("payee report requires customer review"));
        }
        let mut control = None;
        for code in &companion.codes {
            match code.message.code() {
                "0010" | "0020" | "0025" => (),
                c @ ("3090" | "3091") if control.is_none() => control = Some(c),
                _ => return Err(Error::Protocol("conflicting payee verification feedback")),
            }
        }
        if matched.is_ok() && control == Some("3090") && pair.invalidated() {
            let caps = self.capabilities();
            let v = caps.negotiate_bank("HIVPAS", &[1])?;
            caps.parameter("HIVPAS", v)
                .ok_or(Error::Unsupported("missing payee confirmation parameters"))?
                .decode_as::<Hivpas1>()?;
            if caps.tan_required("HKVPA")? != Some(false) {
                return Err(Error::Unsupported("unsupported payee confirmation policy"));
            }
            let confirmation = Hkvpa1 {
                vop_id: result
                    .vop_id
                    .ok_or(Error::Protocol("missing payee verification ID"))?,
            };
            return Ok(Checked::Review(Box::new(Verified {
                payment,
                confirmation,
                expiry: result.expiry,
                disclosure,
            })));
        }
        if disclosure.is_some() || control == Some("3090") {
            return Err(Error::PayeeReview {
                status: matching::review_status(&result),
                disclosure: disclosure.map(sec::Secret::new),
            });
        }
        matched?;
        if control != Some("3091") {
            return Err(Error::Unsupported(
                "bank requires further payee verification or confirmation",
            ));
        }
        Ok(Checked::Submitted(pair.finish(self).await?))
    }

    /// Sends the frozen payment and its matching VOP-ID once after review.
    pub(in crate::client::payments) async fn confirm_payment(
        &mut self,
        verified: Verified,
    ) -> Result<ResponseSegments, Error> {
        if let Some(expiry) = verified.expiry {
            let now = banking_now()?;
            if now.date() > expiry.date
                || (now.date() == expiry.date && expiry.time.is_some_and(|t| now.time() >= t))
            {
                return Err(Error::Unsupported("payee verification expired"));
            }
        }
        let mut pair = self
            .paired_payment(verified.confirmation, &verified.payment)
            .await?;
        let confirmation = pair.take(None)?;
        if confirmation.codes.is_empty()
            || confirmation
                .codes
                .iter()
                .any(|c| !matches!(c.message.code(), "0010" | "0020"))
        {
            return Err(Error::Protocol(
                "missing or conflicting payee confirmation acknowledgment",
            ));
        }
        pair.finish(self).await
    }
}
