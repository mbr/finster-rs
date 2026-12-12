//! Single-use authorization steps for business operations.
//!
//! Await an operation directly if you cannot answer challenges. If the bank
//! might require approval, call [`Operation::start`] **instead**. Never repeat
//! a submitted operation to switch modes. Each continuation owns the suspended
//! future, including its exclusive client borrow and any pages already read.
//! Dropping an unanswered step or its unfinished transition poisons the client
//! without sending a message. This does not cancel the order at the bank.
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
//!             Step::CancelWithTan(_) => {
//!                 // A correction must never be treated as ordinary approval.
//!                 return Err(Error::Unsupported("review the corrected order"));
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
    session::State,
};
use crate::field::{administration::feedback::FeedbackEntry, security::tan::ChallengeDetails};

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
///     drop(request);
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
    /// The bank corrected the order and permits cancellation with a TAN.
    CancelWithTan(CancelWithTan<F>),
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
///     drop(request);
/// }
/// # Ok(())
/// # }
/// ```
#[must_use = "dropping a TAN request poisons the client"]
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
}

/// A corrected order that cannot be approved through this client.
/// Only offered for an interactive method advertising order cancellation.
#[must_use = "dropping a cancellation challenge poisons the client"]
pub struct CancelWithTan<F>(Suspended<F>);

impl<R, F: Future<Output = Result<R, Error>>> CancelWithTan<F> {
    /// Returns the bank's challenge for display before requesting a TAN.
    pub fn details(&self) -> &ChallengeDetails {
        self.0.pending.details()
    }

    /// Returns the order-specific corrections. Treat the contents as private.
    pub fn warnings(&self) -> &[FeedbackEntry] {
        self.0.pending.corrections()
    }

    /// Cancels only the challenged order, not earlier orders in the same call.
    /// Requires a matching process-2 reply and explicit confirmation (`0031`).
    /// An error does not establish cancellation. Do not retry the original order.
    pub async fn cancel(self, tan: Secret<String>) -> Result<(), Error> {
        match self.0.resume(Some(tan)).await {
            Err(Error::OrderCancelled) => Ok(()),
            Err(error) => Err(error),
            Ok(_) => Err(Error::Protocol("missing cancellation confirmation")),
        }
    }
}

/// Permission to request the status of an order once.
#[must_use = "dropping a pending approval poisons the client"]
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
}

/// The two sides of the handoff run in the same task. Only the outer driver
/// polls the operation. Nested calls await their inner futures directly, so
/// a challenge anywhere in a multi-request operation reaches the same driver.
#[derive(Clone, Default)]
pub(super) struct Steps(Arc<Mutex<Session>>);

/// Shared with the suspended operation, which already borrows the client.
#[derive(Default)]
struct Session {
    /// Whether a new operation may start.
    state: State,
    /// Handoff for a single poll of the operation.
    slot: Slot,
    /// Nested continuations report abandonment only once per client.
    reported: bool,
}

/// Keeps the dialog locked from the moment a continuation leaves the client.
/// Only driving the transition to completion disarms the drop diagnostic.
pub(super) struct Guard {
    /// The reserved dialog, shared with the pinned future.
    steps: Steps,
    /// Cleared when the caller receives a result or the next continuation.
    armed: bool,
}

impl Guard {
    /// Retains the guard across all awaits, including subsequent challenges.
    pub(super) async fn watch<R>(
        mut self,
        future: impl Future<Output = Result<R, Error>>,
    ) -> Result<R, Error> {
        let result = future.await;
        self.armed = false;
        if !matches!(result, Ok(_) | Err(Error::OrderCancelled)) {
            self.steps.set_state(State::Poisoned);
        }
        result
    }

    /// Resumes a business decision only when its answer is actually polled.
    pub(super) fn resume<R>(
        self,
        future: impl Future<Output = Result<R, Error>>,
    ) -> Operation<impl Future<Output = Result<R, Error>>> {
        Operation {
            steps: self.steps.clone(),
            future: async move {
                self.steps.set_state(State::Resuming);
                self.watch(future).await
            },
        }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if self.armed {
            let mut session = self.steps.session();
            session.state = State::Poisoned;
            if !session.reported {
                session.reported = true;
                drop(session);
                tracing::error!("unfinished FinTS continuation dropped; client poisoned");
            }
        }
    }
}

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
    /// Checks the dialog before any job-specific preflight or I/O.
    pub(super) fn run<R>(
        self,
        future: impl Future<Output = Result<R, Error>>,
    ) -> Operation<impl Future<Output = Result<R, Error>>> {
        let state = self.state();
        Operation {
            steps: self,
            future: async move {
                state.require(State::Active)?;
                future.await
            },
        }
    }

    /// Never held while polling a future, logging, or running caller code.
    fn session(&self) -> std::sync::MutexGuard<'_, Session> {
        self.0.lock().expect("authorization handoff")
    }

    /// Returns the current dialog state.
    pub(super) fn state(&self) -> State {
        self.session().state
    }

    /// Records a protocol transition.
    pub(super) fn set_state(&self, state: State) {
        self.session().state = state;
    }

    /// Poison before yielding, even if the caller forgets the continuation.
    pub(super) fn suspend(&self) -> Guard {
        self.set_state(State::Poisoned);
        Guard {
            steps: self.clone(),
            armed: true,
        }
    }

    /// Suspends inside the original exchange until its continuation is consumed.
    pub(super) async fn ask(
        &self,
        pending: Pending,
    ) -> Result<(Pending, Option<Secret<String>>), AuthError> {
        let mut question = Some(pending);
        poll_fn(|_| {
            let slot = &mut self.session().slot;
            match std::mem::take(slot) {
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
    /// Diagnostic retained by both the step and the consuming future.
    guard: Guard,
    /// Suspended business call.
    driver: Driver<F>,
    /// The only challenge this continuation can answer.
    pending: Pending,
}

impl<R, F: Future<Output = Result<R, Error>>> Suspended<F> {
    /// Makes exactly one answer available on the next poll.
    async fn resume(self, tan: Option<Secret<String>>) -> Result<Step<R, F>, Error> {
        self.guard
            .watch(self.driver.advance(Slot::Answer(self.pending, tan)))
            .await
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
            self.steps.session().slot = std::mem::replace(&mut input, Slot::Listening);
            let result = self.future.as_mut().poll(cx);
            let slot = std::mem::take(&mut self.steps.session().slot);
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
                    guard: self.steps.suspend(),
                    driver: self,
                    pending,
                };
                if !suspended.pending.corrections().is_empty() {
                    Step::CancelWithTan(CancelWithTan(suspended))
                } else if suspended.pending.decoupled() {
                    Step::ConfirmOnDevice(ConfirmOnDevice(suspended))
                } else {
                    Step::EnterTan(EnterTan(suspended))
                }
            }
        })
    }
}
