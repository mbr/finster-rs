//! Single-signature PIN/TAN payee verification (VOP E.8.1).

use super::matching;
use crate::{
    client::{
        Client, Error, auth::AuthFlow, banking_now, payments::transfers::single::Single,
        session::Submission,
    },
    dialog::{MessageBuilder, Responses, request::ResponseSegments},
    field::security::tan::Process,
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
    /// Keep the original report through authorization (VOP C.10.7.1.1).
    pub(in crate::client::payments) result: Hivpp1,
    /// Legal notices in report order, including repeated entries.
    pub(in crate::client::payments) group_notices: Vec<String>,
}

/// Disposition of a paired verification and payment.
pub(in crate::client::payments) enum Checked {
    /// Business feedback still requiring receipt validation.
    Submitted(ResponseSegments),
    /// No payee result or challenge. Only the payment receipt can establish status.
    Waived(ResponseSegments),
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

    /// Requires independent payment feedback and a message-scoped exemption.
    fn direct_submission(&self) -> bool {
        let mut exempt = false;
        let mut accepted = false;
        let mut follow_up = false;
        for (reference, code) in self.reply.feedback() {
            match (reference, code.message.code()) {
                (None, "0010" | "3060") => (),
                (None, "3076") if !exempt => exempt = true,
                (Some(n), "0010" | "0020") if n == self.payment && !accepted => accepted = true,
                (Some(n), "3045" | "3046")
                    if n == self.payment && self.job == "HKIPZ" && !follow_up =>
                {
                    follow_up = true
                }
                (Some(n), "3070") if n == self.payment => (),
                _ => return false,
            }
        }
        exempt && (accepted || follow_up) && self.dummy()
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
    async fn paired_payment<C: SegmentPayload>(
        &mut self,
        companion: C,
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
        let message = self.dialog.message_number();
        let reply = self
            .send(
                builder,
                &self.auth.function(),
                Submission::Job(job, version),
                &[companion, payment, tan],
            )
            .await
            .map_err(|error| match error {
                // The session has already flattened feedback references. On
                // this frame 9210 may mean already executed (VOP C.10.7.1.2).
                Error::BankRejected { codes, .. }
                | Error::NotAllowed { codes }
                | Error::NotSupported { codes }
                | Error::Unconfirmed { codes }
                    if C::TYPE == Hkvpa1::TYPE && codes.iter().any(|c| c == "9210") =>
                {
                    Error::PayeeConfirmationUncertain {
                        codes,
                        dialog: sec::Secret::new(self.dialog.id().to_owned()),
                        message,
                        payment,
                    }
                }
                other => other,
            })?;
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
        let uncertain = || {
            let mut codes: Vec<_> = pair
                .reply
                .feedback()
                .map(|(_, code)| code)
                .chain(&companion.codes)
                .map(|c| c.message.code().to_owned())
                .collect();
            codes.sort();
            Error::Unconfirmed { codes }
        };
        let mut success = None;
        let mut control = None;
        for code in &companion.codes {
            match code.message.code() {
                c @ ("0010" | "0020" | "0025") if success.is_none() => success = Some(c),
                c @ ("3090" | "3091") if control.is_none() => control = Some(c),
                _ => return Err(uncertain()),
            }
        }
        let mut result = match companion.data.as_slice() {
            [] => Hivpp1::default(),
            [segment] => segment.decode_as::<Hivpp1>()?,
            _ => return Err(uncertain()),
        };
        if result.result.is_none() {
            // VOP E.8.1: both checks may be waived. Never run the challenge
            // driver or construct a confirmation without an actual result.
            if control != Some("3091") || result != Hivpp1::default() || !pair.direct_submission() {
                return Err(uncertain());
            }
            let response = pair.reply.into_job_segments(pair.payment, pair.job, None)?;
            return Ok(Checked::Waived(response));
        }
        let disclosure = result.disclosure.take();
        let matched = matching::check(&result, payment.document()?);
        result.disclosure = disclosure;
        let exempt = pair
            .reply
            .feedback()
            .any(|(_, c)| c.message.code() == "3076");
        if exempt
            && (control != Some("3091")
                || !pair.direct_submission()
                || result.disclosure.is_some()
                || !matches!(&matched, Ok(notices) if notices.is_empty()))
        {
            return Err(uncertain());
        }
        // 3945 alone invalidates the TAN. Without 3090 require an explicit
        // check acknowledgment as well as a complete, correlated RCVC.
        if (control == Some("3090") || (control.is_none() && success == Some("0025")))
            && pair.invalidated()
            && let Ok(group_notices) = matched
        {
            let caps = self.capabilities();
            let v = caps.negotiate_bank("HIVPAS", &[1])?;
            caps.parameter("HIVPAS", v)
                .ok_or(Error::Unsupported("missing payee confirmation parameters"))?
                .decode_as::<Hivpas1>()?;
            if caps.tan_required("HKVPA")? != Some(false) {
                return Err(Error::Unsupported("unsupported payee confirmation policy"));
            }
            return Ok(Checked::Review(Box::new(Verified {
                payment,
                result,
                group_notices,
            })));
        }
        if result.disclosure.is_some()
            || control == Some("3090")
            || matched.as_ref().is_ok_and(|notices| !notices.is_empty())
        {
            return Err(Error::PayeeReview {
                status: matching::review_status(&result),
                disclosure: result.disclosure.map(sec::Secret::new),
                group_notices: sec::Secret::new(matched.unwrap_or_default()),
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
        if let Some(expiry) = verified.result.expiry {
            let now = banking_now()?;
            if now.date() > expiry.date
                || (now.date() == expiry.date && expiry.time.is_some_and(|t| now.time() >= t))
            {
                return Err(Error::Unsupported("payee verification expired"));
            }
        }
        let confirm = Hkvpa1 {
            vop_id: verified
                .result
                .vop_id
                .ok_or(Error::Protocol("missing payee verification ID"))?,
        };
        let mut pair = self.paired_payment(confirm, &verified.payment).await?;
        let confirmation = pair.take(None)?;
        if !matches!(confirmation.codes.as_slice(), [c] if matches!(c.message.code(), "0010" | "0020"))
        {
            return Err(Error::Protocol(
                "missing or conflicting payee confirmation acknowledgment",
            ));
        }
        pair.finish(self).await
    }
}
