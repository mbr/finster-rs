//! Runs dialog lifecycle transitions and serializes authenticated exchanges.

use super::{
    Client, Error, auth,
    capabilities::{AccountId, Capabilities},
};
use crate::{
    dialog::{
        Dialog, DialogConfig, MessageBuilder, Responses, init::InitRequest,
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum State {
    /// Initialization has not been sent.
    New,
    /// An exchange is in flight, ambiguous, or failed validation.
    Poisoned,
    /// A correlated reply completed the previous exchange.
    Active,
    /// The bank acknowledged termination.
    Closed,
}

impl<T: Transport> Client<T> {
    /// Binds credentials and transport without contacting the bank.
    pub fn new(transport: T, config: DialogConfig) -> Self {
        Self {
            transport,
            dialog: Dialog::new(config),
            state: State::New,
            auth: Default::default(),
            capabilities: Default::default(),
        }
    }

    /// Returns the bank and user parameter snapshot from initialization.
    pub fn capabilities(&self) -> &Capabilities {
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

    /// Opens a dialog, synchronizing the customer system first if needed.
    ///
    /// With a cached ID, the default sends a direct one-step login. Configuring
    /// a challenge handler or device choice requests method discovery before
    /// that login is signed. A rejected login is never retried.
    pub async fn login(&mut self) -> Result<(), Error> {
        self.login_with(&InitRequest::new()).await
    }

    /// Opens a dialog identifying the supplied product in its initialization.
    pub async fn login_with(&mut self, req: &InitRequest) -> Result<(), Error> {
        if self.state != State::New {
            return Err(Error::State);
        }
        tracing::debug!("Starting FinTS login");
        let sync = self.dialog.system_id().is_none();
        let login = if self.auth.needs_permission_probe(!sync) {
            self.discover_init(req).await?
        } else {
            None
        };
        let mut caps = match login {
            Some(one_step) => one_step,
            None => self.authorized_login(req, 0).await?,
        };
        if sync {
            let sync_dialog = self.dialog.id().to_owned();
            self.finish_dialog().await?;
            self.auth.after_sync(&caps)?;
            self.dialog.restart();
            let mut fresh = self.authorized_login(req, caps.bpd_version()).await?;
            fresh.retain_unchanged_bpd(caps);
            caps = fresh;
            if self.dialog.id() == sync_dialog {
                return Err(Error::Protocol("reused synchronization dialog ID"));
            }
        }
        self.auth.ingest(&caps)?;
        self.capabilities = caps;
        self.activate();
        tracing::info!("FinTS login complete");
        Ok(())
    }

    /// Terminates the current dialog; closed clients cannot send further jobs.
    pub async fn close(&mut self) -> Result<(), Error> {
        self.ensure_active()?;
        self.finish_dialog().await?;
        self.state = State::Closed;
        tracing::debug!("FinTS dialog closed");
        Ok(())
    }

    /// Sends the end message for either a synchronization or business dialog.
    async fn finish_dialog(&mut self) -> Result<(), Error> {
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

    /// Checks that a public operation may start a new message.
    pub(super) fn ensure_active(&self) -> Result<(), Error> {
        if self.state == State::Active {
            Ok(())
        } else {
            Err(Error::State)
        }
    }

    /// Enables the next operation after successful response validation.
    pub(super) fn activate(&mut self) {
        self.state = State::Active;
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
            self.state = State::Poisoned;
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
        self.exchange_frame(builder, function, Submission::Control(None), refs)
            .await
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
        self.state = State::Poisoned;
        if let Submission::Job(job, version) = submission {
            tracing::info!(job, version, "Submitting FinTS job");
        }
        let bytes = crate::diagnostics::exchange(&self.transport, message.reveal().as_bytes())
            .await
            .map_err(|e| Error::Transport(Box::new(e)))?;
        let profile = if function == "999" { 1 } else { 2 };
        let response = self.dialog.handle_profile(&bytes, profile)?;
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
        Error::BankRejected { codes }
    })
}
