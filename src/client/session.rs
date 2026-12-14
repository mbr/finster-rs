//! Runs dialog lifecycle transitions and serializes authenticated exchanges.

use std::sync::Arc;

use super::{
    Client, Error, auth,
    capabilities::{AccountId, Capabilities},
};
use crate::{
    dialog::{
        Dialog, DialogConfig, MessageBuilder, Responses, SIGNATURE_HEADER,
        request::ResponseSegments,
    },
    segments::{SegmentPayload, hi::Hiupd6, hk::Hkend1},
    transport::Transport,
};

/// Distinguishes initial business orders from control and challenge messages.
#[derive(Clone, Copy)]
pub(super) enum Submission<'a> {
    /// A locally typed job's segment identifier and version, never its payload.
    Job(&'static str, u16),
    /// A dialog control message, optionally carrying a TAN.
    Control(Option<&'a str>),
}

/// Restricts each client to one authenticated business dialog.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum State {
    /// Initialization has not been sent.
    #[default]
    New,
    /// An exchange is in flight, ambiguous, or failed validation.
    Poisoned,
    /// A consumed decision may send its follow-up but no new operation may start.
    Resuming,
    /// A correlated reply completed the previous exchange.
    Active,
    /// The bank acknowledged termination.
    Closed,
}

impl State {
    /// Distinguishes an unusable dialog from a call made out of sequence.
    pub(super) fn require(self, expected: State) -> Result<(), Error> {
        match self {
            Self::Poisoned | Self::Resuming => Err(Error::Poisoned),
            state if state == expected => Ok(()),
            _ => Err(Error::State),
        }
    }
}

impl<T: Transport> Client<T> {
    /// Binds credentials and transport without contacting the bank.
    pub fn new(transport: T, config: DialogConfig) -> Self {
        Self {
            transport,
            dialog: Dialog::new(config),
            auth: Default::default(),
            steps: Default::default(),
            rejection_feedback: Vec::new(),
            capabilities: Default::default(),
        }
    }

    /// Returns the feedback codes if the last signed reply included a rejection,
    /// grouped by reported request segment (`None` for message-wide feedback).
    ///
    /// For diagnostics only: references may be invalid if the exchange failed
    /// correlation. An empty slice does not establish success. Bank text and
    /// parameters are never included.
    pub fn rejection_feedback(&self) -> &[(Option<u16>, String)] {
        &self.rejection_feedback
    }

    /// Returns the bank and user parameters from login, or an empty snapshot
    /// before login completes.
    ///
    /// Clone the [`Arc`] to inspect accounts while making requests on this
    /// client. The snapshot is the same one returned by
    /// [`LoginStep::Ready`](super::login::LoginStep::Ready).
    pub fn capabilities(&self) -> &Arc<Capabilities> {
        &self.capabilities
    }

    /// Lists the accounts returned during login without contacting the bank.
    pub fn accounts(&self) -> impl Iterator<Item = (&AccountId, &Hiupd6)> {
        self.capabilities.accounts()
    }

    /// Returns the synchronized system ID for subsequent connections.
    pub fn system_id(&self) -> Option<&str> {
        self.dialog.system_id()
    }

    /// Terminates the current dialog; closed clients cannot send further jobs.
    pub async fn close(&mut self) -> Result<(), Error> {
        self.steps.state().require(State::Active)?;
        self.finish_dialog().await?;
        self.steps.set_state(State::Closed);
        tracing::debug!("FinTS dialog closed");
        Ok(())
    }

    /// Sends the end message for either a synchronization or business dialog.
    pub(super) async fn finish_dialog(&mut self) -> Result<(), Error> {
        self.finish_dialog_with(&self.auth.function()).await
    }

    /// Closes a dialog using the function that signed its initialization.
    pub(crate) async fn finish_dialog_with(&mut self, function: &str) -> Result<(), Error> {
        let mut builder = MessageBuilder::new();
        let reference = builder.push(Hkend1 {
            id: self.dialog.id().into(),
        })?;
        let response = self
            .exchange_frame(builder, function, Submission::Control(None), &[reference])
            .await?;
        check_feedback(&response)?;
        auth::check_unchallenged(response.raw())?;
        if response
            .raw()
            .iter()
            .any(|s| !matches!(s.seg_type(), "HIRMG" | "HIRMS" | "HNSHK" | "HNSHA"))
        {
            return Err(Error::Protocol(
                "unexpected data in dialog-end acknowledgment",
            ));
        }
        if !response
            .feedback()
            .any(|(r, c)| r.is_none_or(|r| r == reference) && c.message.code() == "0100")
        {
            return Err(Error::Protocol("missing dialog-end acknowledgment"));
        }
        Ok(())
    }

    /// Allows internal exchanges on behalf of the current operation or decision.
    pub(super) fn ensure_active(&self) -> Result<(), Error> {
        match self.steps.state() {
            State::Resuming => Ok(()),
            state => state.require(State::Active),
        }
    }

    /// Enables the next operation after successful response validation.
    pub(super) fn activate(&mut self) {
        self.steps.set_state(State::Active);
    }

    /// Quarantines the dialog if a submitted mutation has no reliable receipt.
    pub(super) fn confirm_mutation<R>(&self, result: Result<R, Error>) -> Result<R, Error> {
        result.inspect_err(|_| self.steps.set_state(State::Poisoned))
    }

    /// Negotiates the highest version of a same-version bank parameter layout.
    pub(super) fn version(&self, job: &'static str, supported: &[u16]) -> Result<u16, Error> {
        self.ensure_active()?;
        let suffix = job.strip_prefix("HK").ok_or(Error::Unsupported(job))?;
        Ok(self
            .capabilities
            .negotiate_bank(&format!("HI{suffix}S"), supported)?)
    }

    /// Runs one preflighted operation with the negotiated authorization flow.
    ///
    /// The operation checks its account or general UPD permission and selects
    /// its BPD layout before calling this method. Not all job versions match
    /// their BPD versions.
    pub(super) async fn exchange<P: SegmentPayload>(
        &mut self,
        request: P,
    ) -> Result<ResponseSegments, Error> {
        self.ensure_active()?;
        let result = self.authorized_exchange(request).await?;
        if result.codes.is_empty() && result.data.is_empty() {
            self.steps.set_state(State::Poisoned);
            return Err(Error::Protocol("no response bound to business order"));
        }
        Ok(result)
    }

    /// Signs and sends a message once, leaving the dialog disabled until its
    /// caller validates the operation-specific reply. Cancellation during I/O
    /// leaves it disabled as well.
    pub(super) async fn send(
        &mut self,
        builder: MessageBuilder,
        function: &str,
        submission: Submission<'_>,
        refs: &[u16],
    ) -> Result<Responses, Error> {
        let response = self
            .exchange_frame(builder, function, submission, refs)
            .await?;
        check_feedback(&response)?;
        if response.feedback().any(|(_, c)| c.message.code() == "0100") {
            return Err(Error::Protocol("bank closed dialog unexpectedly"));
        }
        Ok(response)
    }

    /// Sends a discovery-only probe, preserving an explicit method denial.
    pub(crate) async fn probe(
        &mut self,
        builder: MessageBuilder,
        function: &str,
        refs: &[u16],
    ) -> Result<Responses, Error> {
        let reply = self
            .exchange_frame(builder, function, Submission::Control(None), refs)
            .await?;
        // A signature rejection is never a negotiation of TAN methods.
        if reply.feedback().any(|(r, _)| r == Some(SIGNATURE_HEADER)) {
            check_feedback(&reply)?;
        }
        Ok(reply)
    }

    /// Validates framing and reference bindings before interpreting status.
    async fn exchange_frame(
        &mut self,
        builder: MessageBuilder,
        function: &str,
        submission: Submission<'_>,
        refs: &[u16],
    ) -> Result<Responses, Error> {
        let tan = match submission {
            Submission::Job(..) => None,
            Submission::Control(tan) => tan,
        };
        let message = self.dialog.wrap_with_auth(
            builder,
            &mut rand::rng(),
            &jiff::Zoned::now(),
            function,
            tan,
        )?;
        if self
            .capabilities
            .max_message_size()
            .is_some_and(|max| message.reveal().as_bytes().len() > max)
        {
            return Err(Error::Unsupported(
                "request exceeds bank message size limit",
            ));
        }
        self.steps.set_state(State::Poisoned);
        if let Submission::Job(job, version) = submission {
            tracing::info!(job, version, "Submitting FinTS job");
        }
        self.rejection_feedback.clear();
        let bytes = crate::diagnostics::exchange(&self.transport, message.reveal().as_bytes())
            .await
            .map_err(|e| Error::Transport(Box::new(e)))?;
        let profile = if function == "999" { 1 } else { 2 };
        let response = self.dialog.handle_profile(&bytes, profile)?;
        if response.feedback().any(|(_, code)| code.is_error()) {
            self.rejection_feedback.extend(
                response
                    .feedback()
                    .map(|(reference, code)| (reference, code.message.code().to_owned())),
            );
            self.rejection_feedback
                .sort_by_key(|(reference, _)| *reference);
        }
        response.validate_references(refs)?;
        Ok(response)
    }
}

/// Classifies unambiguous bank denials by code and scope, never by prose.
pub(super) fn check_feedback(response: &Responses) -> Result<(), Error> {
    let mut denied = false;
    let mut unsupported = false;
    let mut failed = false;
    let mut incomplete = false;
    for (r, c) in response.feedback() {
        let code = c.message.code();
        if r.is_none() && code == "3040" {
            return Err(Error::Protocol("unreferenced continuation"));
        }
        failed |= c.is_error();
        incomplete |= matches!(code, "3000" | "3210" | "3220" | "3260" | "9000");
        denied |= matches!(code, "9370" | "9955") || (r.is_some() && code == "9380");
        unsupported |= code == "9185";
    }
    if !(failed || incomplete) {
        return Ok(());
    }
    let mut codes: Vec<_> = response
        .feedback()
        .map(|(_, c)| c.message.code().to_owned())
        .collect();
    codes.sort();
    Err(if incomplete {
        Error::Unconfirmed { codes }
    } else if denied && !unsupported {
        Error::NotAllowed { codes }
    } else if unsupported && !denied {
        Error::NotSupported { codes }
    } else {
        let explanations = response
            .feedback()
            .filter(|(_, c)| c.message.code() == "9210")
            .map(|(_, c)| c.message.clone())
            .collect();
        Error::BankRejected {
            codes,
            explanations,
        }
    })
}
