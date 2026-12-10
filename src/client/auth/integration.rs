//! Binds a dialog's selected security function to its bank-advertised method.

mod medium;
#[cfg(test)]
mod tests;

use std::{future::Future, pin::Pin};

use sec::Secret;

use super::{AuthError, AuthFlow, AuthOutcome, check_unchallenged};
use crate::{
    client::{
        Client, Error,
        capabilities::Capabilities,
        session::{State, Submission},
    },
    dialog::{MessageBuilder, request::ResponseSegments},
    field::security::{params::Method, tan::ChallengeDetails},
    segments::{
        SegmentPayload,
        hi::{Hitans1, Hitans2, Hitans3, Hitans4, Hitans5, Hitans6, Hitans7},
    },
    transport::Transport,
    wire::ParsedSegment,
};

/// Returns the user's decision without exposing the TAN through logging.
pub type ChallengeAnswer<'a> =
    Pin<Box<dyn Future<Output = Result<Option<Secret<String>>, AuthError>> + Send + 'a>>;

/// Returns the index of the chosen device in the offered inventory.
pub type MediumAnswer<'a> = Pin<Box<dyn Future<Output = Result<usize, AuthError>> + Send + 'a>>;

/// Chooses a TAN device when discovery cannot establish a unique match.
pub trait MediumSelector: Send + Sync {
    /// Presents bank-supplied names as inert text, without logging them.
    /// Return a zero-based index or [`AuthError::Cancelled`] to stop login.
    /// Choosing a device does not approve any challenge.
    fn select_medium<'a>(&'a mut self, candidates: &'a [Secret<String>]) -> MediumAnswer<'a>;
}

/// Confirms a single manual status query without accepting a TAN.
pub type StatusConfirmation<'a> = Pin<Box<dyn Future<Output = Result<(), AuthError>> + Send + 'a>>;

/// Requests approval for an order without owning the client or its credentials.
pub trait ChallengeHandler: Send + Sync {
    /// Presents the bank's challenge text and any binary challenge media so the
    /// user can verify and approve the linked order. Treat bank markup as inert
    /// content. Reject unsupported media or a challenge that cannot be shown
    /// faithfully. Do not log bank data or guess a TAN.
    ///
    /// Return the user's TAN for interactive methods or `Ok(None)` to authorize
    /// a decoupled status query. Return [`AuthError::Cancelled`] to stop without
    /// sending another message.
    fn challenge<'a>(
        &'a mut self,
        details: &'a ChallengeDetails,
        decoupled: bool,
    ) -> ChallengeAnswer<'a>;

    /// Presents the bank's challenge under the same display rules as `challenge`.
    /// Obtain fresh user confirmation of approval on the separate device before
    /// returning `Ok(())`, even on retries without new challenge text. This
    /// permits one status query only; only the bank can report completion.
    fn confirm_status<'a>(&'a mut self, _details: &'a ChallengeDetails) -> StatusConfirmation<'a> {
        Box::pin(async { Err(AuthError::HandlerUnavailable) })
    }
}

/// Selects one security function for the entire dialog, including login.
#[derive(Default)]
pub struct Authorization {
    /// Absent while using the PIN-only subset of the one-step procedure.
    two_step: Option<TwoStep>,
    /// Caller's preferred name, never used without checking the inventory.
    preferred_medium: Option<Secret<String>>,
    /// Verified name for the pinned function.
    medium: Option<Secret<String>>,
    /// Application-owned device choice interface.
    selector: Option<Box<dyn MediumSelector>>,
    /// Application-owned display and approval interface.
    handler: Option<Box<dyn ChallengeHandler>>,
}

/// Pins the chosen function so that continuations cannot switch methods.
struct TwoStep {
    /// Security function selected before opening the dialog.
    function: u16,
    /// Method parameters verified against the initialization reply.
    selected: Option<(u16, Method)>,
}

impl Authorization {
    /// Chooses a known two-step function; the current BPD and user permissions
    /// must confirm it before any business request can be sent.
    pub fn two_step(function: u16, handler: Box<dyn ChallengeHandler>) -> Result<Self, AuthError> {
        if !(900..=997).contains(&function) {
            return Err(AuthError::NoMethod);
        }
        Ok(Self {
            two_step: Some(TwoStep {
                function,
                selected: None,
            }),
            handler: Some(handler),
            ..Default::default()
        })
    }

    /// Installs a challenge handler. With automatic selection and a cached
    /// system ID, this requests method discovery before signing a two-step login.
    pub fn with_handler(mut self, handler: Box<dyn ChallengeHandler>) -> Self {
        self.handler = Some(handler);
        self
    }

    /// Installs a device chooser for use after the inventory dialog closes.
    /// An exact configured name takes precedence over this chooser.
    pub fn with_medium_selector(mut self, selector: Box<dyn MediumSelector>) -> Self {
        self.selector = Some(selector);
        self
    }

    /// Resolves an inventory index that identifies exactly one device by name.
    async fn choose_medium(
        &mut self,
        names: &[Secret<String>],
        uncertain: bool,
    ) -> Result<usize, AuthError> {
        let unresolved = || AuthError::MediumSelectionRequired {
            candidates: names.to_vec(),
        };
        let i = if let Some(preferred) = &self.preferred_medium {
            names
                .iter()
                .position(|name| name == preferred)
                .ok_or_else(unresolved)?
        } else if names.len() == 1 && !uncertain {
            0
        } else if !names.is_empty()
            && let Some(selector) = &mut self.selector
        {
            selector.select_medium(names).await?
        } else {
            return Err(unresolved());
        };
        let chosen = names.get(i).ok_or_else(unresolved)?;
        if names.iter().enumerate().any(|(j, n)| j != i && n == chosen) {
            return Err(unresolved());
        }
        Ok(i)
    }

    /// Returns the requested two-step security function, if configured.
    pub(super) fn requested_function(&self) -> Option<u16> {
        self.two_step.as_ref().map(|s| s.function)
    }

    /// Obtains the application's authorization interface for a challenge.
    pub(super) fn handler(&mut self) -> Result<&mut (dyn ChallengeHandler + '_), AuthError> {
        match self.handler.as_mut() {
            Some(handler) => Ok(handler.as_mut()),
            None => Err(AuthError::HandlerUnavailable),
        }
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
            .and_then(|s| s.selected.as_ref())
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
        self.two_step.is_some()
            || (cached_id
                && (self.handler.is_some()
                    || self.selector.is_some()
                    || self.preferred_medium.is_some()))
    }

    /// Pins the first supported user-permitted method after closing sync.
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
        if self.two_step.is_some() {
            return self.prepare(bank, user);
        }
        let mut decode_error = None;
        for &function in user.allowed_functions().unwrap_or_default() {
            if function == 999 {
                continue;
            }
            match select(bank, function) {
                Ok((version, method)) if method.initialization == 0 => {
                    self.two_step = Some(TwoStep {
                        function,
                        selected: Some((version, method)),
                    });
                    return Ok(());
                }
                Ok(_) | Err(AuthError::NoMethod | AuthError::Unsupported(_)) => continue,
                // Another function may have a fully decodable newer layout.
                Err(error @ AuthError::Decode(_)) => decode_error = Some(error),
                Err(error) => return Err(error),
            }
        }
        if let Some(error) = decode_error {
            return Err(error);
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
        let allowed = user.allowed_functions();
        if let Some(step) = &mut self.two_step {
            if allowed.map_or(step.selected.is_none(), |fs| !fs.contains(&step.function)) {
                return Err(AuthError::NoMethod);
            }
            if step.selected.is_none()
                || caps.has_bpd()
                || caps.parameters("HITANS").next().is_some()
            {
                let binding = select(caps, step.function)?;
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

impl<T: Transport> Client<T> {
    /// Sets authorization before the dialog's first signature is sent.
    pub fn set_authorization(&mut self, auth: Authorization) -> Result<(), Error> {
        if self.state != State::New {
            return Err(Error::State);
        }
        self.auth = auth;
        Ok(())
    }

    /// Checks that a required follow-up can be authorized before starting its
    /// predecessor. Does not reserve credentials or mutate dialog state.
    pub(crate) fn preflight_authorization(&self, job: &str) -> Result<(), Error> {
        self.authorization_flow(job).map(|_| ())
    }

    /// Applies the explicit HIPINS rule and prepares the pinned mechanism.
    fn authorization_flow(&self, job: &str) -> Result<Option<AuthFlow>, Error> {
        self.ensure_active()?;
        let required = self
            .capabilities()
            .tan_required(job)?
            .ok_or(Error::Unsupported("order not advertised in HIPINS"))?;
        if !required {
            return Ok(None);
        }
        Ok(Some(self.auth.init_flow()?))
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
        let Some(mut flow) = flow else {
            let reply = self.send(builder, &function, submission, &[order]).await?;
            check_unchallenged(reply.raw())?;
            let result = reply.into_job_segments(order, P::TYPE)?;
            self.activate();
            return Ok(result);
        };
        let mut hktan = flow.start(&mut builder, P::TYPE)?;
        let mut reply = self
            .send(builder, &function, submission, &[order, hktan])
            .await?;
        loop {
            match flow.receive(reply.raw(), order, hktan)? {
                AuthOutcome::Complete => {
                    let mut result = reply.into_job_segments(order, P::TYPE)?;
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
                    let handler = self.auth.handler()?;
                    let tan = pending.answer(handler).await?;
                    let delay = pending.delay();
                    let mut next = MessageBuilder::new();
                    let (resumed, n, credential) = pending.resume(&mut next, tan)?;
                    if !delay.is_zero() {
                        tokio::time::sleep(delay).await;
                    }
                    reply = self
                        .send(
                            next,
                            &function,
                            Submission::Control(credential.as_ref().map(|s| s.reveal().as_str())),
                            &[order, n],
                        )
                        .await?;
                    flow = resumed;
                    hktan = n;
                }
            }
        }
    }
}
