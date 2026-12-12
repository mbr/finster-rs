//! Single-use authorization steps for business operations.
//!
//! Await an operation directly if you cannot answer challenges. If the bank
//! might require approval, call [`Operation::start`] **instead**. Never repeat
//! a submitted operation to switch modes. Each continuation owns the suspended
//! future, including its exclusive client borrow and any pages already read.
//!
//! Present the bank's challenge faithfully before asking for approval. Treat
//! markup as inert and reject media you cannot display. Never log a challenge
//! or TAN.
//!
//! ```no_run
//! use finster::client::{Client, Error, capabilities::AccountId, operation::Step};
//! use finster::transport::Transport;
//!
//! async fn balance<T: Transport>(client: &mut Client<T>, id: &AccountId) -> Result<(), Error> {
//!     let mut step = client.balance(id).start().await?;
//!     loop {
//!         step = match step {
//!             Step::Complete(report) => {
//!                 println!("{}", report.booked);
//!                 return Ok(());
//!             }
//!             Step::EnterTan(request) => {
//!                 let tan = read_tan(request.details())?;
//!                 request.submit(tan).await?
//!             }
//!             Step::ConfirmOnDevice(request) => {
//!                 show_challenge(request.details())?;
//!                 if request.manual() {
//!                     wait_for_user_confirmation()?;
//!                 }
//!                 request.poll().await?
//!             }
//!         };
//!     }
//! }
//! # use finster::field::security::tan::ChallengeDetails;
//! # fn read_tan(_: &ChallengeDetails) -> Result<sec::Secret<String>, Error> { unimplemented!() }
//! # fn show_challenge(_: &ChallengeDetails) -> Result<(), Error> { unimplemented!() }
//! # fn wait_for_user_confirmation() -> Result<(), Error> { unimplemented!() }
//! ```

use std::{
    future::{IntoFuture, poll_fn},
    pin::Pin,
    sync::{Arc, Mutex},
    task::Poll,
    time::Duration,
};

use sec::Secret;

use super::{
    Error,
    auth::{AuthError, Pending},
};
use crate::field::security::tan::ChallengeDetails;

/// A business call that has not yet been submitted. Awaiting it directly
/// stops on a challenge with [`AuthError::InteractionRequired`].
#[must_use = "await the operation or call .start() to handle challenges"]
pub struct Operation<F> {
    /// Per-client handoff shared with any nested exchanges.
    steps: Steps,
    /// Original call, including all validation and follow-up requests.
    future: F,
}

impl<F: Future> IntoFuture for Operation<F> {
    type Output = F::Output;
    type IntoFuture = F;

    fn into_future(self) -> F {
        self.future
    }
}

impl<R, F: Future<Output = Result<R, Error>>> Operation<F> {
    /// Runs until the operation returns its result or the bank asks for approval.
    pub async fn start(self) -> Result<Step<R, F>, Error> {
        Driver {
            future: Box::pin(self.future),
            steps: self.steps,
        }
        .advance(Slot::Listening)
        .await
    }
}

/// A business result or a decision bound to the exact suspended operation.
/// Dropping a challenge abandons the dialog, not the order at the bank.
///
/// A pending step keeps the client exclusively borrowed:
///
/// ```compile_fail,E0499
/// # use finster::{client::{Client, Error, capabilities::AccountId, operation::Step}, transport::Transport};
/// # async fn interleave<T: Transport>(client: &mut Client<T>, id: &AccountId) -> Result<(), Error> {
/// if let Step::EnterTan(request) = client.balance(id).start().await? {
///     client.close().await?;
///     request.cancel();
/// }
/// # Ok(())
/// # }
/// ```
#[must_use = "inspect the result or answer the bank's challenge"]
pub enum Step<R, F> {
    /// The operation returned its typed result. Inspect it for business status.
    Complete(R),
    /// Verify the challenge and supply a TAN.
    EnterTan(EnterTan<F>),
    /// Approval happens on a separate device.
    ConfirmOnDevice(ConfirmOnDevice<F>),
}

/// A TAN request bound to one bank order reference. Submitting the TAN
/// consumes the request, even if the caller drops the resulting future.
///
/// ```compile_fail,E0382
/// # use finster::{client::{Client, Error, capabilities::AccountId, operation::Step}, transport::Transport};
/// # async fn reuse<T: Transport>(client: &mut Client<T>, id: &AccountId, tan: sec::Secret<String>) -> Result<(), Error> {
/// if let Step::EnterTan(request) = client.balance(id).start().await? {
///     drop(request.submit(tan));
///     request.cancel();
/// }
/// # Ok(())
/// # }
/// ```
#[must_use = "submit a TAN or cancel the operation"]
pub struct EnterTan<F>(Suspended<F>);

impl<R, F: Future<Output = Result<R, Error>>> EnterTan<F> {
    /// Returns the bank's challenge for display, including any binary media.
    pub fn details(&self) -> &ChallengeDetails {
        self.0.pending.details()
    }

    /// Submits the TAN once, without resending the order.
    pub async fn submit(self, tan: Secret<String>) -> Result<Step<R, F>, Error> {
        self.0.resume(Some(tan)).await
    }

    /// Stops locally without sending another message.
    pub fn cancel(self) {}
}

/// Permission to request the status of an order once.
#[must_use = "poll for approval or cancel the operation"]
pub struct ConfirmOnDevice<F>(Suspended<F>);

impl<R, F: Future<Output = Result<R, Error>>> ConfirmOnDevice<F> {
    /// Returns the bank's challenge for display. A later poll may omit the text.
    pub fn details(&self) -> &ChallengeDetails {
        self.0.pending.details()
    }

    /// Whether this query requires fresh user confirmation of device approval.
    pub fn manual(&self) -> bool {
        self.0.pending.manual()
    }

    /// Returns the bank's minimum delay, enforced by [`Self::poll`].
    pub fn delay(&self) -> Duration {
        self.0.pending.delay()
    }

    /// Waits the prescribed delay and makes one query. If [`Self::manual`]
    /// is true, obtain user confirmation before each call, including retries.
    pub async fn poll(self) -> Result<Step<R, F>, Error> {
        self.0.resume(None).await
    }

    /// Stops locally. This does not cancel the order at the bank.
    pub fn cancel(self) {}
}

/// The two sides of the handoff run in the same task. Only the outer driver
/// polls the operation. Nested calls await their inner futures directly, so
/// a challenge anywhere in a multi-request operation reaches the same driver.
#[derive(Clone, Default)]
pub(super) struct Steps(Arc<Mutex<Slot>>);

/// Transfers ownership across a single poll without borrowing the client twice.
#[derive(Default)]
enum Slot {
    /// No driver is polling the operation.
    #[default]
    Idle,
    /// The driver is polling the operation and can accept a challenge.
    Listening,
    /// The inner exchange yielded this challenge to the driver.
    Question(Pending),
    /// The caller consumed the matching continuation.
    Answer(Pending, Option<Secret<String>>),
}

impl Steps {
    /// Binds an unpolled business call to this client.
    pub(super) fn run<F>(self, future: F) -> Operation<F> {
        Operation {
            steps: self,
            future,
        }
    }

    /// Accesses the handoff only between polls, never across I/O or user code.
    fn slot(&self) -> std::sync::MutexGuard<'_, Slot> {
        self.0.lock().expect("authorization handoff")
    }

    /// Suspends inside the original exchange until its continuation is consumed.
    pub(super) async fn ask(
        &self,
        pending: Pending,
    ) -> Result<(Pending, Option<Secret<String>>), AuthError> {
        let mut question = Some(pending);
        poll_fn(|_| {
            let mut slot = self.slot();
            match std::mem::take(&mut *slot) {
                Slot::Idle => Poll::Ready(Err(AuthError::InteractionRequired)),
                Slot::Listening => {
                    *slot = Slot::Question(question.take().expect("initial challenge"));
                    Poll::Pending
                }
                Slot::Answer(pending, tan) => {
                    *slot = Slot::Listening;
                    Poll::Ready(Ok((pending, tan)))
                }
                Slot::Question(_) => unreachable!("only one outstanding challenge"),
            }
        })
        .await
    }
}

/// Owns the exact suspended stack, including the exclusive borrow of the client.
struct Driver<F> {
    /// Future pinned across all continuations.
    future: Pin<Box<F>>,
    /// Client-specific handoff, never shared across dialogs.
    steps: Steps,
}

/// Carries the validated order reference alongside its continuation.
struct Suspended<F> {
    /// Suspended business call.
    driver: Driver<F>,
    /// The only challenge this continuation can answer.
    pending: Pending,
}

impl<R, F: Future<Output = Result<R, Error>>> Suspended<F> {
    /// Makes exactly one answer available on the next poll.
    async fn resume(self, tan: Option<Secret<String>>) -> Result<Step<R, F>, Error> {
        self.driver.advance(Slot::Answer(self.pending, tan)).await
    }
}

/// The two points at which control returns to the application.
enum Yield<R> {
    /// All exchanges and result validation finished.
    Complete(R),
    /// The original future is waiting for one answer.
    Challenge(Pending),
}

impl<R, F: Future<Output = Result<R, Error>>> Driver<F> {
    /// Returns on a challenge; ordinary I/O waits use the original task waker.
    async fn advance(mut self, mut input: Slot) -> Result<Step<R, F>, Error> {
        let event = poll_fn(|cx| {
            *self.steps.slot() = std::mem::replace(&mut input, Slot::Listening);
            let result = self.future.as_mut().poll(cx);
            let slot = std::mem::take(&mut *self.steps.slot());
            match (result, slot) {
                (Poll::Ready(result), _) => Poll::Ready(result.map(Yield::Complete)),
                (Poll::Pending, Slot::Question(pending)) => {
                    Poll::Ready(Ok(Yield::Challenge(pending)))
                }
                (Poll::Pending, _) => Poll::Pending,
            }
        })
        .await?;
        Ok(match event {
            Yield::Complete(value) => Step::Complete(value),
            Yield::Challenge(pending) => {
                let suspended = Suspended {
                    driver: self,
                    pending,
                };
                if suspended.pending.decoupled() {
                    Step::ConfirmOnDevice(ConfirmOnDevice(suspended))
                } else {
                    Step::EnterTan(EnterTan(suspended))
                }
            }
        })
    }
}
