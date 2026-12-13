//! Drives login until the caller must act or the business dialog is ready.

use std::{fmt, sync::Arc, time::Duration};

use sec::Secret;

use super::{
    Client, Error,
    auth::{
        init::{LoginChallenge, LoginReply},
        integration::medium::{Inventory, MediumDiscovery},
    },
    capabilities::Capabilities,
    operation::Guard,
    session::State,
};
use crate::{
    dialog::init::InitRequest, field::security::tan::ChallengeDetails, transport::Transport,
};

/// The next decision for this login. Dropping an unanswered step abandons the client.
#[must_use = "only Ready permits business jobs"]
pub enum LoginStep<'a, T: Transport> {
    /// Login completed. The client accepts business jobs.
    ///
    /// The snapshot is shared with [`Client::capabilities`]. Its account IDs
    /// are valid only for this login.
    Ready(Arc<Capabilities>),
    /// Select a device from a closed inventory dialog.
    ChooseDevice(ChooseDevice<'a, T>),
    /// Enter the TAN for this initialization.
    EnterTan(EnterTan<'a, T>),
    /// Confirm approval on the device before querying its status.
    ConfirmOnDevice(ConfirmOnDevice<'a, T>),
}

impl<T: Transport> fmt::Debug for LoginStep<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ready(_) => "Ready",
            Self::ChooseDevice(_) => "ChooseDevice",
            Self::EnterTan(_) => "EnterTan",
            Self::ConfirmOnDevice(_) => "ConfirmOnDevice",
        })
    }
}

/// Holds the device names returned by this login's inventory request.
#[must_use = "dropping a device selection poisons the client"]
pub struct ChooseDevice<'a, T: Transport> {
    /// Retained until selection or abandonment.
    guard: Guard,
    /// Suspended initialization.
    driver: Driver<'a, T>,
    /// Validated inventory and closed dialog ID.
    inventory: Inventory,
}

impl<'a, T: Transport> ChooseDevice<'a, T> {
    /// Lists the names in the order accepted by [`Self::select`].
    pub fn candidates(&self) -> &[Secret<String>] {
        self.inventory.names()
    }

    /// Continues identification using the device at the given zero-based index.
    pub async fn select(self, index: usize) -> Result<LoginStep<'a, T>, Error> {
        self.guard
            .watch(async move {
                let mut driver = self.driver;
                let id = self.inventory.select(index, &mut driver.client.auth)?;
                let reply = driver.identify(Some(id)).await?;
                driver.drive(Some(reply)).await
            })
            .await
    }
}

/// Holds a bound challenge requiring a TAN in the next signature trailer.
#[must_use = "dropping a TAN request poisons the client"]
pub struct EnterTan<'a, T: Transport> {
    /// Retained until the TAN exchange finishes.
    guard: Guard,
    /// Suspended initialization.
    driver: Driver<'a, T>,
    /// Bank challenge and process state.
    challenge: LoginChallenge,
}

impl<'a, T: Transport> EnterTan<'a, T> {
    /// Returns the bank's protected display data.
    pub fn details(&self) -> &ChallengeDetails {
        self.challenge.details()
    }

    /// Answers this challenge exactly once, without resending identification.
    pub async fn submit(self, tan: Secret<String>) -> Result<LoginStep<'a, T>, Error> {
        self.guard
            .watch(self.driver.answer(self.challenge, Some(tan)))
            .await
    }
}

/// Holds a bound challenge awaiting approval on a separate channel.
#[must_use = "dropping a pending approval poisons the client"]
pub struct ConfirmOnDevice<'a, T: Transport> {
    /// Retained until the status exchange finishes.
    guard: Guard,
    /// Suspended initialization.
    driver: Driver<'a, T>,
    /// Bank challenge and polling limits.
    challenge: LoginChallenge,
}

impl<'a, T: Transport> ConfirmOnDevice<'a, T> {
    /// Returns the bank's protected display data.
    pub fn details(&self) -> &ChallengeDetails {
        self.challenge.details()
    }

    /// Returns whether the bank requires a user gesture for this status request.
    pub fn manual(&self) -> bool {
        self.challenge.manual()
    }

    /// Returns the bank's minimum interval, enforced by [`Self::poll`].
    pub fn delay(&self) -> Duration {
        self.challenge.delay()
    }

    /// Waits the prescribed delay and sends one status request. If [`Self::manual`]
    /// is true, the caller must obtain user confirmation before calling this method.
    pub async fn poll(self) -> Result<LoginStep<'a, T>, Error> {
        self.guard
            .watch(self.driver.answer(self.challenge, None))
            .await
    }
}

/// Tracks which initialization is currently being authorized.
enum Phase {
    /// Identifying a user with an already synchronized ID.
    Cached,
    /// Obtaining a system ID before business login.
    Sync,
    /// Starting a business dialog with the synchronized parameters.
    Fresh {
        /// ID which must not be reused for the business dialog.
        previous: String,
        /// Parameters available if the bank advertises an unchanged BPD.
        caps: Box<Capabilities>,
    },
}

/// Exclusive access to the locked client and parameters for remaining stages.
struct Driver<'a, T: Transport> {
    /// Single-use client that only this login can activate.
    client: &'a mut Client<T>,
    /// Product identification shared across initialization messages.
    req: InitRequest,
    /// Stage to finish once the initialization reply is complete.
    phase: Phase,
}

impl<'a, T: Transport> Driver<'a, T> {
    /// Issues identification for the current phase after any inventory dialog closed.
    async fn identify(&mut self, inventory: Option<String>) -> Result<LoginReply, Error> {
        let version = match &self.phase {
            Phase::Fresh { caps, .. } => caps.bpd_version(),
            _ => 0,
        };
        let reply = self
            .client
            .authenticated_identification(&self.req, version, inventory)
            .await?;
        if matches!(&self.phase, Phase::Fresh { previous, .. } if previous == self.client.dialog.id())
        {
            return Err(Error::Protocol("reused synchronization dialog ID"));
        }
        Ok(reply)
    }

    /// Sends the single continuation belonging to the bank challenge.
    async fn answer(
        self,
        challenge: LoginChallenge,
        tan: Option<Secret<String>>,
    ) -> Result<LoginStep<'a, T>, Error> {
        let reply = self.client.continue_login(challenge, tan).await?;
        self.drive(Some(reply)).await
    }

    /// Advances across automatic stages, suspending before every caller decision.
    async fn drive(mut self, mut reply: Option<LoginReply>) -> Result<LoginStep<'a, T>, Error> {
        loop {
            let response = match reply.take() {
                Some(response) => response,
                None => match self.client.discover_medium(&self.req).await? {
                    MediumDiscovery::Choose(inventory) => {
                        return Ok(LoginStep::ChooseDevice(ChooseDevice {
                            guard: self.client.steps.suspend(),
                            driver: self,
                            inventory,
                        }));
                    }
                    MediumDiscovery::Ready(id) => self.identify(id).await?,
                },
            };
            let mut caps = match response {
                LoginReply::Complete(caps) => caps,
                LoginReply::Challenge(challenge) if challenge.decoupled() => {
                    return Ok(LoginStep::ConfirmOnDevice(ConfirmOnDevice {
                        guard: self.client.steps.suspend(),
                        driver: self,
                        challenge,
                    }));
                }
                LoginReply::Challenge(challenge) => {
                    return Ok(LoginStep::EnterTan(EnterTan {
                        guard: self.client.steps.suspend(),
                        driver: self,
                        challenge,
                    }));
                }
            };
            match self.phase {
                Phase::Sync => {
                    let previous = self.client.dialog.id().to_owned();
                    self.client.finish_dialog().await?;
                    self.client.auth.after_sync(&caps)?;
                    self.client.dialog.restart();
                    self.phase = Phase::Fresh { previous, caps };
                    continue;
                }
                Phase::Fresh { caps: cached, .. } => caps.retain_unchanged_bpd(*cached),
                Phase::Cached => {}
            }
            self.client.auth.ingest(&caps)?;
            self.client.capabilities = caps.into();
            self.client.activate();
            tracing::info!("FinTS login complete");
            return Ok(LoginStep::Ready(Arc::clone(&self.client.capabilities)));
        }
    }
}

impl<T: Transport> Client<T> {
    /// Obtains a system ID on a fresh client without a configured ID.
    ///
    /// Sends authenticated mode-0 synchronization and waits for the bank to
    /// acknowledge dialog end. Does not discover or select a TAN method. On
    /// success, copy [`Self::system_id`] for use with a new client; this one
    /// is closed. An ID alone does not confirm that dialog end succeeded.
    pub async fn synchronize_system_id(&mut self) -> Result<(), Error> {
        self.steps.state().require(State::New)?;
        if self.system_id().is_some() {
            return Err(Error::State);
        }
        self.steps.set_state(State::Poisoned);
        let reply = self
            .authenticated_identification(&InitRequest::new(), 0, None)
            .await?;
        if let LoginReply::Challenge(_) = reply {
            return Err(Error::Unsupported(
                "system ID synchronization requires approval",
            ));
        }
        self.finish_dialog().await?;
        self.steps.set_state(State::Closed);
        Ok(())
    }

    /// Starts login, synchronizing first if needed, and returns the next decision.
    pub async fn login(&mut self) -> Result<LoginStep<'_, T>, Error> {
        self.login_with(&InitRequest::new()).await
    }

    /// Starts login using the supplied product identification. Only [`LoginStep::Ready`]
    /// unlocks the client; cancellation and errors never authorize another login attempt.
    pub async fn login_with(&mut self, req: &InitRequest) -> Result<LoginStep<'_, T>, Error> {
        self.steps.state().require(State::New)?;
        self.steps.set_state(State::Poisoned);
        tracing::debug!("Starting FinTS login");
        let cached = self.dialog.system_id().is_some();
        let reply = if self.auth.needs_permission_probe(cached) {
            self.discover_init(req)
                .await?
                .map(|caps| LoginReply::Complete(Box::new(caps)))
        } else {
            None
        };
        Driver {
            client: self,
            req: req.clone(),
            phase: if cached { Phase::Cached } else { Phase::Sync },
        }
        .drive(reply)
        .await
    }
}
