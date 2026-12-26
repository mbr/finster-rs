//! Binds a dialog's selected security function to its bank-advertised method.

pub(super) mod legacy;
pub(crate) mod medium;
#[cfg(test)]
mod tests;

use std::time::Duration;

use sec::Secret;
use tokio::time::Instant;

use super::{
    AuthError, AuthFlow, AuthOutcome, Pending,
    reply::{Reply, check_without_tan},
};
use crate::{
    client::{
        Client, Error,
        capabilities::Capabilities,
        session::{State, Submission},
    },
    dialog::{MessageBuilder, Responses, request::ResponseSegments},
    field::security::params::Method,
    segments::{
        SegmentPayload,
        hi::{Hitans1, Hitans2, Hitans3, Hitans4, Hitans5, Hitans6, Hitans7},
    },
    transport::Transport,
    wire::ParsedSegment,
};

/// Selects one security function for the entire dialog, including login.
///
/// With only `HITANS:1`, function `900` supports PIN-only balance, period
/// turnover and account enquiries, not TAN challenges or mutations.
#[derive(Default)]
pub struct Authorization {
    /// Absent while using the PIN-only subset of the one-step procedure.
    two_step: Option<TwoStep>,
    /// A legacy business login must not reuse its discovery dialog.
    pub(super) legacy_probe: Option<String>,
    /// Prefer automatic app approval and resolve device selection without a prompt.
    headless: bool,
    /// Caller's preferred name, never used without checking the inventory.
    preferred_medium: Option<Secret<String>>,
    /// Verified name for the pinned function.
    medium: Option<Secret<String>>,
    /// Total time available for one business order's decoupled approval.
    poll_timeout: Option<Duration>,
}

/// Pins the chosen function so that continuations cannot switch methods.
struct TwoStep {
    /// Security function selected before opening the dialog.
    function: u16,
    /// Method parameters verified against the initialization reply.
    selected: Option<Binding>,
    /// Only one permitted method supports automatic app status queries.
    sole_automatic: bool,
}

/// Separates challenge-capable methods from pre-SCA PIN-only access.
#[derive(Eq, PartialEq)]
enum Binding {
    /// Negotiated `HKTAN` version and method.
    Modern((u16, Method)),
    /// Archived advertisement pinned for read-only access.
    Legacy(Hitans1),
}

impl TwoStep {
    /// Returns only methods that support integrated login and TAN challenges.
    fn modern(&self) -> Option<&(u16, Method)> {
        match self.selected.as_ref()? {
            Binding::Modern(method) => Some(method),
            Binding::Legacy(_) => None,
        }
    }
}

impl Authorization {
    /// Prefers methods that allow automatic polling, in bank order. If none
    /// do, login can still succeed without a challenge. This does not submit
    /// a TAN, grant approval or perform a manual status check.
    ///
    /// With just one such method, a sole eligible named device is selected
    /// even if a legacy inventory omits its method binding. An explicit
    /// [`Self::with_medium`] still takes precedence. Unresolved choices return
    /// [`AuthError::MediumSelectionRequired`] instead of prompting for selection.
    pub fn headless() -> Self {
        Self {
            headless: true,
            ..Default::default()
        }
    }

    /// Chooses a known two-step function; the current BPD and user permissions
    /// must confirm it before any business request can be sent.
    pub fn two_step(function: u16) -> Result<Self, AuthError> {
        if !(900..=997).contains(&function) {
            return Err(AuthError::NoMethod);
        }
        Ok(Self {
            two_step: Some(TwoStep {
                function,
                selected: None,
                sole_automatic: false,
            }),
            ..Default::default()
        })
    }

    /// Bounds decoupled business approval after the initial order reply, including
    /// caller time, bank-prescribed delays and status exchanges. A timeout does
    /// not cancel the order at the bank and must not trigger resubmission.
    pub fn with_poll_timeout(mut self, timeout: Duration) -> Self {
        self.poll_timeout = Some(timeout);
        self
    }

    /// Returns the requested two-step security function, if configured.
    pub(super) fn requested_function(&self) -> Option<u16> {
        self.two_step.as_ref().map(|s| s.function)
    }

    /// Returns the security function for the signature header.
    pub(crate) fn function(&self) -> String {
        self.requested_function().unwrap_or(999).to_string()
    }

    /// Starts a two-step flow using the current dialog's negotiated method.
    pub(super) fn init_flow(&self) -> Result<AuthFlow, AuthError> {
        let (version, method) = self
            .two_step
            .as_ref()
            .and_then(TwoStep::modern)
            .ok_or(AuthError::NoMethod)?;
        if method.initialization != 0 {
            return Err(AuthError::Unsupported(
                "requires a different PIN initialization procedure",
            ));
        }
        AuthFlow::new(*version, method, self.medium.clone())
    }

    /// Verifies the pinned function against the authenticated initialization.
    pub(crate) fn ingest(&mut self, caps: &Capabilities) -> Result<(), AuthError> {
        self.prepare(caps, caps)
    }

    /// Checks whether to probe for permissions instead of using a direct
    /// one-step login or learning the available methods from synchronization.
    pub(crate) fn needs_permission_probe(&self, cached_id: bool) -> bool {
        cached_id || self.two_step.is_some()
    }

    /// Pins a supported user-permitted method after closing sync.
    pub(crate) fn after_sync(&mut self, caps: &Capabilities) -> Result<(), AuthError> {
        if self.two_step.is_some() {
            // Explicit bindings were verified on the signed sync reply.
            return Ok(());
        }
        self.select_discovered(caps, caps)
    }

    /// Binds an explicit or automatic method to current BPD and user permissions.
    pub(super) fn select_discovered(
        &mut self,
        bank: &Capabilities,
        user: &Capabilities,
    ) -> Result<(), AuthError> {
        if legacy::only(bank)
            && (self.two_step.is_some()
                || user
                    .allowed_functions()
                    .is_some_and(|fs| !fs.contains(&999)))
        {
            return self.bind_legacy(bank, user);
        }
        if self.two_step.is_some() {
            return self.prepare(bank, user);
        }
        let mut decode_error = None;
        let mut selected = None;
        let mut automatic = 0;
        let mut forbids_name = false;
        for &function in user.allowed_functions().unwrap_or_default() {
            if function == 999 {
                continue;
            }
            let binding = match select(bank, function) {
                Ok(binding) if binding.1.initialization == 0 => binding,
                Ok(_) | Err(AuthError::NoMethod | AuthError::Unsupported(_)) => continue,
                // Another function may have a fully decodable newer layout.
                Err(error @ AuthError::Decode(_)) => {
                    decode_error = Some(error);
                    continue;
                }
                Err(error) => return Err(error),
            };
            if !self.headless {
                selected = Some(binding);
                break;
            }
            let (_, method) = &binding;
            if self.preferred_medium.is_some() && method.medium_name == 0 {
                forbids_name = true;
                continue;
            }
            if method
                .polling
                .as_ref()
                .is_some_and(|p| p.automated == Some(true))
            {
                automatic += 1;
                if automatic > 1 {
                    break;
                }
                selected = Some(binding);
            } else {
                selected.get_or_insert(binding);
            }
        }
        if let Some((version, method)) = selected {
            self.two_step = Some(TwoStep {
                function: method.function,
                selected: Some(Binding::Modern((version, method))),
                sole_automatic: automatic == 1 && decode_error.is_none(),
            });
            return Ok(());
        }
        if let Some(error) = decode_error {
            return Err(error);
        }
        if forbids_name {
            return Err(AuthError::Unsupported(
                "no permitted method accepts a device name",
            ));
        }
        self.prepare(bank, user)
    }

    /// Combines the bank's method parameters with permissions discovered for
    /// this user. Neither source grants a two-step method by itself.
    pub(super) fn prepare(
        &mut self,
        caps: &Capabilities,
        user: &Capabilities,
    ) -> Result<(), AuthError> {
        if self.legacy_pin_only() {
            return self.bind_legacy(caps, user);
        }
        let allowed = user.allowed_functions();
        if let Some(step) = &mut self.two_step {
            if allowed.map_or(step.selected.is_none(), |fs| !fs.contains(&step.function)) {
                return Err(AuthError::NoMethod);
            }
            if step.selected.is_none()
                || caps.has_bpd()
                || caps.parameters("HITANS").next().is_some()
            {
                let binding = Binding::Modern(select(caps, step.function)?);
                if step.selected.as_ref().is_some_and(|old| old != &binding) {
                    return Err(AuthError::Unexpected(
                        "changed TAN method during initialization",
                    ));
                }
                step.selected = Some(binding);
            }
        } else {
            if allowed.is_some_and(|fs| !fs.contains(&999)) {
                return Err(AuthError::NoMethod);
            }
            for seg in caps.parameters("HITANS") {
                if !allows_one_step(seg)? {
                    return Err(AuthError::NoMethod);
                }
            }
        }
        Ok(())
    }
}

/// Reads the bank-wide permission even from a legacy method advertisement.
fn allows_one_step(s: &ParsedSegment) -> Result<bool, AuthError> {
    match s.version() {
        1 => s.decode_as::<Hitans1>().map(|p| p.options.one_step),
        2 => s.decode_as::<Hitans2>().map(|p| p.options.one_step),
        3 => s.decode_as::<Hitans3>().map(|p| p.options.one_step),
        4 => s.decode_as::<Hitans4>().map(|p| p.options.one_step),
        5 => s.decode_as::<Hitans5>().map(|p| p.options.one_step),
        6 => s.decode_as::<Hitans6>().map(|p| p.one_step),
        7 => s.decode_as::<Hitans7>().map(|p| p.one_step),
        _ => return Err(AuthError::NoMethod),
    }
    .map_err(AuthError::Decode)
}

/// Finds the highest supported layout for the pinned function, rejecting
/// duplicate definitions at that version rather than using wire order.
pub(super) fn select(caps: &Capabilities, function: u16) -> Result<(u16, Method), AuthError> {
    for version in [7, 6] {
        let mut selected = None;
        for seg in caps.parameters("HITANS").filter(|s| s.version() == version) {
            let (header, methods) = match version {
                7 => seg.decode_as::<Hitans7>().map(|p| (p.header, p.methods)),
                _ => seg.decode_as::<Hitans6>().map(|p| (p.header, p.methods)),
            }
            .map_err(AuthError::Decode)?;
            for m in methods.into_iter().filter(|m| m.function == function) {
                if header.min_signatures() > 1 || selected.is_some() {
                    return Err(AuthError::NoMethod);
                }
                AuthFlow::validate_method(version, &m)?;
                selected = Some(m);
            }
        }
        if let Some(method) = selected {
            return Ok((version, method));
        }
    }
    Err(AuthError::NoMethod)
}

/// Keeps both order and authorization feedback on partial replies.
fn business_error(reply: &Responses, error: AuthError) -> Error {
    if matches!(error, AuthError::Feedback(3040 | 3060)) {
        Error::Unconfirmed {
            feedback: reply.bank_feedback(),
        }
    } else {
        error.into()
    }
}

impl<T: Transport> Client<T> {
    /// Sets authorization before the dialog's first signature is sent.
    pub fn set_authorization(&mut self, auth: Authorization) -> Result<(), Error> {
        self.steps.state().require(State::New)?;
        self.auth = auth;
        Ok(())
    }

    /// Checks that a required follow-up can be authorized before starting its
    /// predecessor. Does not reserve credentials or mutate dialog state.
    pub(crate) fn preflight_authorization(&self, job: &str) -> Result<(), Error> {
        self.authorization_flow(job).map(|_| ())
    }

    /// Applies the explicit HIPINS rule and prepares the pinned mechanism.
    pub(in crate::client) fn authorization_flow(
        &self,
        job: &str,
    ) -> Result<Option<AuthFlow>, Error> {
        self.ensure_active()?;
        let required = self
            .capabilities()
            .tan_required(job)?
            .ok_or(Error::Unsupported("order not advertised in HIPINS"))?;
        if self.auth.legacy_pin_only() {
            legacy::check_job(job, required)?;
        }
        if !required {
            return Ok(None);
        }
        Ok(Some(self.auth.init_flow()?))
    }

    /// Answers one challenge with a continuation, never the original order.
    async fn continue_order(
        &mut self,
        pending: Pending,
        tan: Option<Secret<String>>,
        function: &str,
        order: u16,
    ) -> Result<(AuthFlow, u16, Responses), Error> {
        let cancellation = !pending.corrections().is_empty();
        let mut next = MessageBuilder::new();
        let (resumed, n, credential) = pending.resume(&mut next, tan)?;
        let reply = self
            .send(
                next,
                function,
                Submission::Control(credential.as_ref().map(|s| s.reveal().as_str())),
                &[order, n],
            )
            .await?;
        if cancellation {
            Reply::check_cancellation(reply.raw(), &resumed, order, n)?;
            self.activate();
            // Stop the suspended business call before any result handling,
            // pagination, or subsequent orders. Only cancel() consumes this.
            return Err(Error::OrderCancelled);
        }
        Ok((resumed, n, reply))
    }

    /// Exchanges one business order, never replaying it on a challenge.
    pub(crate) async fn authorized_exchange<P: SegmentPayload>(
        &mut self,
        request: P,
    ) -> Result<ResponseSegments, Error> {
        let flow = self.authorization_flow(P::TYPE)?;
        let mut builder = MessageBuilder::new();
        let order = builder.push(request)?;
        let function = self.auth.function();
        let submission = Submission::Job(P::TYPE, P::VERSION);
        let Some(flow) = flow else {
            let reply = self.send(builder, &function, submission, &[order]).await?;
            check_without_tan(reply.raw(), Some((P::TYPE, order)))
                .map_err(|error| business_error(&reply, error))?;
            let result = reply.into_job_segments(order, P::TYPE, None)?;
            self.activate();
            return Ok(result);
        };
        let hktan = flow.start(&mut builder, P::TYPE)?;
        let reply = self
            .send(builder, &function, submission, &[order, hktan])
            .await?;
        self.finish_authorization(P::TYPE, flow, order, hktan, reply)
            .await
    }

    /// Drives the original challenge after any companion job has been validated.
    pub(in crate::client) async fn finish_authorization(
        &mut self,
        job: &'static str,
        mut flow: AuthFlow,
        order: u16,
        mut hktan: u16,
        mut reply: Responses,
    ) -> Result<ResponseSegments, Error> {
        let function = self.auth.function();
        let started = Instant::now();
        loop {
            let continuation = flow.reference.as_ref().map(|_| hktan);
            match flow
                .receive_job(reply.raw(), order, hktan, Some(job))
                .map_err(|error| business_error(&reply, error))?
            {
                AuthOutcome::Complete => {
                    let mut result = reply.into_job_segments(order, job, continuation)?;
                    // A standalone continuation and the original order can have
                    // the same segment number in their respective messages.
                    result.data.retain(|segment| segment.seg_type() != "HITAN");
                    self.activate();
                    return Ok(result);
                }
                AuthOutcome::Challenge(pending) => {
                    if reply.raw().iter().any(|segment| {
                        !matches!(
                            segment.seg_type(),
                            "HIRMG" | "HIRMS" | "HITAN" | "HNSHK" | "HNSHA"
                        )
                    }) {
                        return Err(AuthError::Unexpected(
                            "additional order data requires review before authorization",
                        )
                        .into());
                    }
                    let limit = self.auth.poll_timeout.filter(|_| pending.decoupled());
                    let not_before = Instant::now() + pending.delay();
                    let (pending, tan) = self.steps.ask(pending).await?;
                    let deadline = limit.and_then(|limit| started.checked_add(limit));
                    if deadline.is_some_and(|end| not_before >= end) {
                        return Err(AuthError::PollTimeout.into());
                    }
                    if Instant::now() < not_before {
                        tokio::time::sleep_until(not_before).await;
                    }
                    let next = self.continue_order(pending, tan, &function, order);
                    (flow, hktan, reply) = if let Some(end) = deadline {
                        if Instant::now() >= end {
                            return Err(AuthError::PollTimeout.into());
                        }
                        tokio::time::timeout_at(end, next)
                            .await
                            .map_err(|_| AuthError::PollTimeout)??
                    } else {
                        next.await?
                    };
                }
            }
        }
    }
}
