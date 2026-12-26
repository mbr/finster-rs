//! Discovers user permissions in an isolated dialog and authorizes login (PIN/TAN B.4.3).

mod anonymous;
#[cfg(test)]
mod tests;

use std::time::Duration;

use sec::Secret;
use tokio::time::Instant;

use super::{
    AuthError, AuthFlow, AuthOutcome, Mode, Pending, check_unchallenged, integration::legacy,
};
use crate::{
    client::{
        Client, Error,
        capabilities::{Capabilities, is_bpd_parameter},
        session::{Submission, check_feedback},
    },
    dialog::{MessageBuilder, Responses, init::InitRequest},
    field::security::tan::ChallengeDetails,
    segments::hi::{Hirmg2, Hirms2},
    transport::Transport,
    wire::ParsedSegment,
};

/// Returns whether the bank terminated the permission-only dialog. Never treats
/// a rejected PIN or a partial authentication as permission to try again.
fn discovery_closed(
    segments: &[ParsedSegment],
    settings_reference: u16,
) -> Result<bool, AuthError> {
    identification_closed(segments, settings_reference, false)
}

/// Validates a permission probe or a personalized pre-SCA identification.
/// Only the latter may include validated UPD and must leave the dialog open.
fn identification_closed(
    segments: &[ParsedSegment],
    settings_reference: u16,
    personalized: bool,
) -> Result<bool, AuthError> {
    let mut closed = false;
    let mut acknowledged = false;
    for seg in segments {
        let entries = match seg.seg_type() {
            "HIRMG" => seg.decode_as::<Hirmg2>().map(|r| r.entries),
            "HIRMS" => seg.decode_as::<Hirms2>().map(|r| r.entries),
            "HNSHK" | "HNSHA" => continue,
            "HIKIM" if seg.reference().is_none() => continue,
            "HIUPA" | "HIUPD" if personalized && seg.reference() == Some(settings_reference) => {
                continue;
            }
            _ if is_bpd_parameter(seg, settings_reference) => continue,
            _ => {
                return Err(AuthError::Unexpected(
                    "unexpected data in permission discovery",
                ));
            }
        }
        .map_err(AuthError::Decode)?;
        for entry in entries {
            match entry.message.code() {
                "0010" | "0020" => acknowledged = true,
                "3050" if seg.reference() == Some(settings_reference) => (),
                "0940" | "1040" | "1041"
                    if seg.reference().is_none_or(|r| r == settings_reference) => {}
                "1050"
                    if personalized && seg.reference().is_none_or(|r| r == settings_reference) => {}
                "3060" | "3075" if seg.reference().is_none() => (),
                "0901" | "3920" if seg.reference() == Some(settings_reference) => (),
                "9800" | "9955" if seg.reference().is_none() => closed = true,
                code if code.starts_with('9') => {
                    return Err(AuthError::Feedback(code.parse().map_err(|_| {
                        AuthError::Unexpected("malformed discovery rejection")
                    })?));
                }
                _ => {
                    return Err(AuthError::Unexpected(
                        "unexpected feedback in permission discovery",
                    ));
                }
            }
        }
    }
    if personalized && (closed || !segments.iter().any(|s| s.seg_type() == "HIUPA")) {
        return Err(AuthError::Unexpected("incomplete legacy identification"));
    }
    if !closed && !acknowledged {
        return Err(AuthError::Unexpected("missing discovery acknowledgment"));
    }
    Ok(closed)
}

/// Requires positive feedback for the message or an identification order.
fn check_login_acknowledgment(reply: &Responses, orders: &[u16]) -> Result<(), Error> {
    if !reply.feedback().any(|(r, c)| {
        r.is_none_or(|r| orders.contains(&r)) && matches!(c.message.code(), "0010" | "0020")
    }) {
        return Err(AuthError::Unexpected("missing initialization acknowledgment").into());
    }
    Ok(())
}

/// Result of validating a single identification or continuation response.
pub(crate) enum LoginReply {
    /// Terminal acknowledgment with a validated login snapshot.
    Complete(Box<Capabilities>),
    /// The bank requires a bound continuation before login can finish.
    Challenge(LoginChallenge),
}

/// References to original orders whose parameters may arrive after approval.
#[derive(Clone, Copy)]
struct LoginReferences {
    /// Settings segment that requested parameters.
    settings: u16,
    /// Optional synchronization segment awaiting a system ID.
    sync: Option<u16>,
}

/// Evidence specific to a final decoupled login, never a business order.
pub(super) struct LoginStatus {
    /// Single source of parameter data and related feedback.
    pub(super) parameters: u16,
    /// Independent message acknowledgment accompanied by fresh UPD.
    pub(super) acknowledged: bool,
}

/// PIN/TAN B.4.3: the final status reply carries initialization results.
/// Some banks bind the entire snapshot to the standalone `HKTAN` rather than
/// the original `HKVVB`. Never combine sources or rewrite the wire references.
fn login_status(
    reply: &Responses,
    references: LoginReferences,
    flow: Option<&(AuthFlow, u16)>,
) -> Result<Option<LoginStatus>, AuthError> {
    let Some((flow, hktan)) = flow else {
        return Ok(None);
    };
    if references.sync.is_some()
        || flow.reference.is_none()
        || !matches!(flow.mode, Mode::Decoupled { .. })
        || reply.feedback().any(|(_, c)| c.message.code() == "3956")
    {
        return Ok(None);
    }
    let current = reply
        .raw()
        .iter()
        .any(|s| matches!(s.seg_type(), "HIBPA" | "HIUPA") && s.reference() == Some(*hktan))
        || reply
            .feedback()
            .any(|(r, c)| r == Some(*hktan) && c.message.code() == "3920");
    let parameters = if current { *hktan } else { references.settings };
    for seg in reply.raw() {
        match seg.seg_type() {
            "HIRMG" | "HIRMS" | "HITAN" | "HNSHK" | "HNSHA" | "HIUPA" | "HIUPD" => (),
            "HIKIM" if seg.reference().is_none() => (),
            _ if is_bpd_parameter(seg, parameters) => (),
            _ => return Err(AuthError::Unexpected("unexpected data in login status")),
        }
    }
    let acknowledged = reply
        .global_codes
        .iter()
        .any(|c| matches!(c.message.code(), "0010" | "0020") && c.parameters.is_empty())
        && reply.raw().iter().any(|s| s.seg_type() == "HIUPA");
    Ok(Some(LoginStatus {
        parameters,
        acknowledged,
    }))
}

/// Owns the one-shot continuation and its original identification references.
pub(crate) struct LoginChallenge {
    /// Validated challenge and pinned security procedure.
    pending: Pending,
    /// Original identification orders.
    references: LoginReferences,
    /// Earliest time the bank allows the next message.
    not_before: Instant,
}

impl LoginChallenge {
    /// Returns protected display data for this response.
    pub(crate) fn details(&self) -> &ChallengeDetails {
        self.pending.details()
    }

    /// Returns whether approval happens on a separate channel.
    pub(crate) fn decoupled(&self) -> bool {
        self.pending.decoupled()
    }

    /// Returns whether explicit user permission is required for this query.
    pub(crate) fn manual(&self) -> bool {
        self.pending.manual()
    }

    /// Returns the bank's minimum delay since receiving this response.
    pub(crate) fn delay(&self) -> Duration {
        self.pending.delay()
    }
}

impl<T: Transport> Client<T> {
    /// Queries user-specific functions without syncing a system ID, requesting
    /// a business order, or promoting a permission-only dialog to active.
    /// Returns a completed one-step login if the bank used this identification
    /// for login instead of advertising two-step procedures.
    pub(crate) async fn discover_init(
        &mut self,
        req: &InitRequest,
    ) -> Result<Option<Capabilities>, Error> {
        let (builder, settings_reference) = self.dialog.identification_builder(req, 0)?;
        let reply = self.probe(builder, "999", &[3, settings_reference]).await?;
        let caps = Capabilities::from_init_for(reply.raw(), settings_reference)?;
        caps.validate_login(self.dialog.bank_code(), self.dialog.user_id())?;
        let has_upd = reply.raw().iter().any(|s| s.seg_type() == "HIUPA");
        if self.auth.requested_function().is_none()
            && caps.allowed_functions().is_none_or(|fs| fs == [999])
            && has_upd
        {
            check_feedback(&reply)?;
            check_unchallenged(reply.raw())?;
            check_login_acknowledgment(&reply, &[3, settings_reference])?;
            if reply
                .feedback()
                .any(|(_, c)| matches!(c.message.code(), "0100" | "3040"))
                || reply.raw().iter().any(|s| {
                    !matches!(
                        s.seg_type(),
                        "HIRMG" | "HIRMS" | "HIUPA" | "HIUPD" | "HIKIM" | "HNSHK" | "HNSHA"
                    ) && !is_bpd_parameter(s, settings_reference)
                })
            {
                return Err(AuthError::Unexpected(
                    "incomplete or unexpected one-step login response",
                )
                .into());
            }
            return Ok(Some(caps));
        }
        let closed = if has_upd && legacy::only(&caps) {
            // A legacy bank can return UPD on the probe. Validate and discard
            // it, then close this dialog before signing a fresh identification.
            check_feedback(&reply)?;
            identification_closed(reply.raw(), settings_reference, true)?
        } else {
            discovery_closed(reply.raw(), settings_reference)?
        };
        let allowed = caps.allowed_functions().ok_or(AuthError::NoMethod)?;
        if !closed {
            self.finish_dialog_with("999").await?;
        }
        if allowed == [999]
            || self
                .auth
                .requested_function()
                .is_some_and(|f| !allowed.contains(&f))
        {
            return Err(AuthError::NoMethod.into());
        }
        let probe = self.dialog.id().to_owned();
        self.dialog.restart();
        let bank;
        let parameters = if caps.has_bpd() {
            &caps
        } else {
            bank = self.anonymous_bpd(req).await?;
            &bank
        };
        self.auth.select_discovered(parameters, &caps)?;
        if self.auth.legacy_pin_only() {
            self.auth.legacy_probe = Some(probe);
        }
        if self.auth.requested_function().is_none() {
            // Never repeat the same 999 identification after a permission probe.
            return Err(AuthError::NoMethod.into());
        }
        Ok(None)
    }

    /// Emits one identification message. Any further message contains only
    /// the bound HKTAN continuation, never a replay of identification or sync.
    pub(crate) async fn authenticated_identification(
        &mut self,
        req: &InitRequest,
        bpd_version: u16,
        inventory_dialog: Option<String>,
    ) -> Result<LoginReply, Error> {
        let (mut builder, settings_reference) =
            self.dialog.identification_builder(req, bpd_version)?;
        let mut refs = vec![3, settings_reference];
        let flow = if self.auth.requested_function().is_some() && !self.auth.legacy_pin_only() {
            let mut flow = self.auth.init_flow()?;
            // A login TAN is never consent to cancel a corrected order.
            flow.cancellation = false;
            let n = flow.start(&mut builder, "HKIDN")?;
            refs.push(n);
            Some((flow, n))
        } else {
            None
        };
        let sync = self.dialog.append_sync(&mut builder)?;
        refs.extend(sync);
        let function = self.auth.function();
        let reply = self
            .send(builder, &function, Submission::Control(None), &refs)
            .await?;
        if self.auth.legacy_probe.as_deref() == Some(self.dialog.id()) {
            return Err(Error::Protocol("reused permission discovery dialog ID"));
        }
        if inventory_dialog.as_deref() == Some(self.dialog.id()) {
            return Err(Error::Protocol("reused TAN inventory dialog ID"));
        }
        self.receive_identification(
            reply,
            LoginReferences {
                settings: settings_reference,
                sync,
            },
            flow,
        )
    }

    /// Sends only a standalone HKTAN bound to the bank's order reference.
    pub(crate) async fn continue_login(
        &mut self,
        challenge: LoginChallenge,
        tan: Option<Secret<String>>,
    ) -> Result<LoginReply, Error> {
        let mut next = MessageBuilder::new();
        let (flow, n, credential) = challenge.pending.resume(&mut next, tan)?;
        if Instant::now() < challenge.not_before {
            tokio::time::sleep_until(challenge.not_before).await;
        }
        let mut refs = vec![n, challenge.references.settings];
        refs.extend(challenge.references.sync);
        let reply = self
            .send(
                next,
                &self.auth.function(),
                Submission::Control(credential.as_ref().map(|s| s.reveal().as_str())),
                &refs,
            )
            .await?;
        self.receive_identification(reply, challenge.references, Some((flow, n)))
    }

    /// Checks the entire response before yielding a challenge or snapshot.
    fn receive_identification(
        &mut self,
        reply: Responses,
        references: LoginReferences,
        flow: Option<(AuthFlow, u16)>,
    ) -> Result<LoginReply, Error> {
        if reply.feedback().any(|(_, c)| c.message.code() == "3040") {
            return Err(AuthError::Unexpected("incomplete initialization response").into());
        }
        let sync = references.sync;
        let status = login_status(&reply, references, flow.as_ref())?;
        let parameters = status
            .as_ref()
            .map_or(references.settings, |s| s.parameters);
        let caps = Capabilities::from_init_for(reply.raw(), parameters)?;
        caps.validate_login(self.dialog.bank_code(), self.dialog.user_id())?;
        if let Some((current, n)) = flow {
            let outcome = if sync.is_none() {
                current.receive_login(reply.raw(), n, status)?
            } else {
                current.receive(reply.raw(), 3, n)?
            };
            if let AuthOutcome::Challenge(pending) = outcome {
                if reply.raw().iter().any(|s| {
                    !matches!(
                        s.seg_type(),
                        "HIRMG" | "HIRMS" | "HITAN" | "HNSHK" | "HNSHA"
                    )
                }) {
                    return Err(AuthError::Unexpected("initialization data before approval").into());
                }
                self.auth.ingest(&caps)?;
                let not_before = Instant::now() + pending.delay();
                return Ok(LoginReply::Challenge(LoginChallenge {
                    pending,
                    references,
                    not_before,
                }));
            }
            // PIN/TAN B.3: 3076 waives SCA, not the identification result.
            if sync.is_none() && reply.feedback().any(|(_, c)| c.message.code() == "3076") {
                check_login_acknowledgment(&reply, &[3])?;
            }
        } else {
            check_unchallenged(reply.raw())?;
            check_login_acknowledgment(&reply, &[3, references.settings])?;
        }
        if sync.is_none() && self.auth.legacy_pin_only() {
            identification_closed(reply.raw(), references.settings, true)?;
        }
        if sync.is_none()
            && self.auth.requested_function().is_none()
            && caps.allowed_functions().is_some()
            && !reply.raw().iter().any(|s| s.seg_type() == "HIUPA")
        {
            return Err(AuthError::Unexpected("permission discovery is not a login").into());
        }
        if let Some(reference) = sync {
            if self.auth.requested_function().is_some() {
                self.auth.ingest(&caps)?;
            }
            self.dialog.accept_sync(&reply, reference)?;
        } else if reply.raw().iter().any(|s| s.seg_type() == "HISYN") {
            return Err(AuthError::Unexpected("unsolicited system ID").into());
        }
        Ok(LoginReply::Complete(Box::new(caps)))
    }
}
