//! Discovers user permissions in an isolated dialog and authorizes login (PIN/TAN B.4.3).

mod anonymous;
#[cfg(test)]
mod tests;

use super::{AuthError, AuthOutcome, check_unchallenged};
use crate::{
    client::{
        Client, Error,
        capabilities::{Capabilities, is_bpd_parameter},
        session::{Submission, check_feedback},
    },
    dialog::{MessageBuilder, Responses, init::InitRequest},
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
    let mut closed = false;
    let mut acknowledged = false;
    for seg in segments {
        let entries = match seg.seg_type() {
            "HIRMG" => seg.decode_as::<Hirmg2>().map(|r| r.entries),
            "HIRMS" => seg.decode_as::<Hirms2>().map(|r| r.entries),
            "HNSHK" | "HNSHA" => continue,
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
                "3050" | "0940" | "1040" | "1041"
                    if seg.reference().is_none_or(|r| r == settings_reference) => {}
                "3060" | "3075" if seg.reference().is_none() => (),
                "3920" if seg.reference() == Some(settings_reference) => (),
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
    if !closed && !acknowledged {
        return Err(AuthError::Unexpected("missing discovery acknowledgment"));
    }
    Ok(closed)
}

/// Requires a positive, unchallenged acknowledgment of one-step identification.
fn check_one_step_login(reply: &Responses, settings_reference: u16) -> Result<(), Error> {
    check_unchallenged(reply.raw())?;
    if !reply.feedback().any(|(r, c)| {
        r.is_none_or(|r| r == 3 || r == settings_reference)
            && matches!(c.message.code(), "0010" | "0020")
    }) {
        return Err(AuthError::Unexpected("missing initialization acknowledgment").into());
    }
    Ok(())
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
        if self.auth.requested_function().is_none()
            && caps.allowed_functions().is_none_or(|fs| fs == [999])
            && reply.raw().iter().any(|s| s.seg_type() == "HIUPA")
        {
            check_feedback(&reply)?;
            check_one_step_login(&reply, settings_reference)?;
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
        let closed = discovery_closed(reply.raw(), settings_reference)?;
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
        self.dialog.restart();
        let bank;
        let parameters = if caps.has_bpd() {
            &caps
        } else {
            bank = self.anonymous_bpd(req).await?;
            &bank
        };
        self.auth.select_discovered(parameters, &caps)?;
        if self.auth.requested_function().is_none() {
            // Never repeat the same 999 identification after a permission probe.
            return Err(AuthError::NoMethod.into());
        }
        Ok(None)
    }

    /// Emits one identification message. Any further message contains only
    /// the bound HKTAN continuation, never a replay of identification or sync.
    pub(crate) async fn authorized_login(
        &mut self,
        req: &InitRequest,
        bpd_version: u16,
    ) -> Result<Capabilities, Error> {
        let inventory_dialog = self.discover_medium(req).await?;
        let (mut builder, settings_reference) =
            self.dialog.identification_builder(req, bpd_version)?;
        let mut refs = vec![3, settings_reference];
        let mut flow = if self.auth.requested_function().is_some() {
            let flow = self.auth.init_flow()?;
            let n = flow.start(&mut builder, "HKIDN")?;
            refs.push(n);
            Some((flow, n))
        } else {
            None
        };
        let sync = self.dialog.append_sync(&mut builder)?;
        refs.extend(sync);
        let function = self.auth.function();
        let mut reply = self
            .send(builder, &function, Submission::Control(None), &refs)
            .await?;
        if inventory_dialog.as_deref() == Some(self.dialog.id()) {
            return Err(Error::Protocol("reused TAN inventory dialog ID"));
        }
        loop {
            if reply.feedback().any(|(_, c)| c.message.code() == "3040") {
                return Err(AuthError::Unexpected("incomplete initialization response").into());
            }
            let Some((current, n)) = flow.take() else {
                check_one_step_login(&reply, settings_reference)?;
                break;
            };
            let outcome = if sync.is_none() {
                current.receive_login(reply.raw(), n)?
            } else {
                current.receive(reply.raw(), 3, n)?
            };
            let pending = match outcome {
                AuthOutcome::Complete => break,
                AuthOutcome::Challenge(pending) => pending,
            };
            if reply.raw().iter().any(|s| {
                !matches!(
                    s.seg_type(),
                    "HIRMG" | "HIRMS" | "HITAN" | "HNSHK" | "HNSHA"
                )
            }) {
                return Err(AuthError::Unexpected("initialization data before approval").into());
            }
            self.auth.ingest(&Capabilities::from_init(reply.raw())?)?;
            let tan = pending.answer(self.auth.handler()?).await?;
            let delay = pending.delay();
            let mut next = MessageBuilder::new();
            let (resumed, next_n, credential) = pending.resume(&mut next, tan)?;
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            // The final reply can also carry HKVVB parameters and HISYN from
            // the original initialization (B.4.3.3 step 2b).
            refs.clear();
            refs.extend([next_n, 4]);
            refs.extend(sync);
            reply = self
                .send(
                    next,
                    &function,
                    Submission::Control(credential.as_ref().map(|s| s.reveal().as_str())),
                    &refs,
                )
                .await?;
            flow = Some((resumed, next_n));
        }
        let caps = Capabilities::from_init(reply.raw())?;
        caps.validate_login(self.dialog.bank_code(), self.dialog.user_id())?;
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
        Ok(caps)
    }
}
