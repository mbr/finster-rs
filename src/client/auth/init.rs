//! Discovers user permissions in an isolated dialog and authorizes login (PIN/TAN B.4.3).

mod anonymous;
#[cfg(test)]
mod tests;

use super::{AuthError, AuthOutcome, check_unchallenged};
use crate::{
    client::{Client, Error, capabilities::Capabilities, session::Submission},
    dialog::{MessageBuilder, init::InitRequest},
    segments::hi::{Hirmg2, Hirms2},
    transport::Transport,
    wire::ParsedSegment,
};

/// Returns whether the bank terminated the permission-only dialog. Never treats
/// a rejected PIN or a partial authentication as permission to try again.
fn discovery_closed(segments: &[ParsedSegment]) -> Result<bool, AuthError> {
    let mut closed = false;
    let mut acknowledged = false;
    for seg in segments {
        let entries = match seg.seg_type() {
            "HIRMG" => seg.decode_as::<Hirmg2>().map(|r| r.entries),
            "HIRMS" => seg.decode_as::<Hirms2>().map(|r| r.entries),
            "HNSHK" | "HNSHA" | "HIBPA" | "HIKOM" => continue,
            name if name.starts_with("HI") && name.ends_with('S') && name.len() == 6 => continue,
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
                "3050" | "3060" | "3075" => (),
                "0940" | "1040" | "1041" if matches!(seg.reference(), None | Some(4)) => (),
                "3920" if seg.seg_type() == "HIRMS" && seg.reference() == Some(4) => (),
                "9800" | "9955" => closed = true,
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

impl<T: Transport> Client<T> {
    /// Queries user-specific functions without syncing a system ID, requesting
    /// a business order, or promoting a permission-only dialog to active.
    pub(crate) async fn discover_init(&mut self, req: &InitRequest) -> Result<(), Error> {
        let Some(function) = self.auth.requested_function() else {
            return Ok(());
        };
        let (builder, settings_reference) = self.dialog.identification_builder(req, 0)?;
        let reply = self.probe(builder, "999", &[3, settings_reference]).await?;
        let closed = discovery_closed(reply.raw())?;
        let caps = Capabilities::from_init(reply.raw())?;
        caps.validate_login(self.dialog.bank_code(), self.dialog.user_id())?;
        if !closed {
            self.finish_dialog_with("999").await?;
        }
        if !caps
            .allowed_functions()
            .is_some_and(|fs| fs.contains(&function))
        {
            return Err(AuthError::NoMethod.into());
        }
        self.dialog.restart();
        if caps.has_bpd() {
            self.auth.prepare(&caps, &caps)?;
        } else {
            let bank = self.anonymous_bpd(req).await?;
            self.auth.prepare(&bank, &caps)?;
        }
        Ok(())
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
                check_unchallenged(reply.raw())?;
                if !reply.feedback().any(|(r, c)| {
                    matches!(r, None | Some(3 | 4)) && matches!(c.message.code(), "0010" | "0020")
                }) {
                    return Err(
                        AuthError::Unexpected("missing initialization acknowledgment").into(),
                    );
                }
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
            let tan = self
                .auth
                .handler()?
                .challenge(pending.details(), pending.decoupled())
                .await?;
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
