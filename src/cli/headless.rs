//! Opens bank sessions without interactive input or order replay.

use std::{
    error::Error,
    io::{self, Write},
    time::Duration,
};

use finster::{
    client::{
        Client, Error as ClientError,
        auth::{AuthError, integration::Authorization},
        login::LoginStep,
        operation::{Operation, Step},
    },
    dialog::DialogConfig,
    field::security::tan::ChallengeDetails,
    transport::https::HttpsTransport,
};
use sec::Secret;
use serde::Deserialize;
use tokio::time::{Instant, timeout_at};
use tracing_subscriber::{
    EnvFilter, filter::filter_fn, fmt, layer::SubscriberExt, util::SubscriberInitExt,
};

/// Bounds time spent awaiting automatic status checks.
const POLL_TIMEOUT: Duration = Duration::from_secs(120);
/// Explains how to resolve a missing or ambiguous medium without listing devices.
const MEDIUM: AuthError =
    AuthError::Unsupported("set tan_medium to the exact name of an active registered device");
/// Directs TAN entry to an interactive client.
const TAN: AuthError = AuthError::Unsupported(
    "bank requires TAN entry; use a client that supports interactive authorization",
);
/// Never treats app approval as consent to a manual status check.
const MANUAL: AuthError =
    AuthError::Unsupported("bank requires manual status confirmation; use an interactive client");

/// Supplies the connection details for headless login.
#[derive(Deserialize)]
pub(super) struct Credentials {
    /// Bank's FinTS HTTPS endpoint.
    endpoint: String,
    /// German bank code (BLZ).
    bank_code: String,
    /// FinTS user identifier.
    user_id: String,
    /// FinTS PIN.
    pin: Secret<String>,
    /// Bank-issued customer system ID for this login.
    pub(super) system_id: Option<String>,
    /// Bank-registered device name when a TAN medium must be selected.
    tan_medium: Option<Secret<String>>,
}

/// Displays only inert challenge text, never identifiers or unsupported media.
fn display(details: &ChallengeDetails, mut output: impl Write) -> Result<(), AuthError> {
    if details.hhd_uc.is_some() {
        return Err(AuthError::Unsupported(
            "binary challenge; use a client that can display it",
        ));
    }
    if let Some(text) = &details.challenge {
        writeln!(
            output,
            "Verify in your banking app before approving. Bank challenge: {:?}",
            text.reveal()
        )
        .map_err(|_| AuthError::Unsupported("cannot display bank challenge on stderr"))?;
    }
    Ok(())
}

/// Displays automatic challenges and refuses queries requiring a user gesture.
fn automatic(manual: bool, details: &ChallengeDetails) -> Result<(), AuthError> {
    if manual {
        return Err(MANUAL);
    }
    display(details, io::stderr().lock())
}

/// Drives one business call without prompting or replaying the operation.
pub(crate) async fn run<R, F: Future<Output = Result<R, ClientError>>>(
    operation: Operation<F>,
) -> Result<R, ClientError> {
    let mut step = operation.start().await?;
    loop {
        step = match step {
            Step::Complete(result) => return Ok(result),
            Step::EnterTan(_) => return Err(TAN.into()),
            Step::CancelWithTan(_) => {
                return Err(AuthError::Unsupported(
                    "bank corrected the order; cancellation requires a TAN",
                )
                .into());
            }
            Step::ConfirmOnDevice(approval) => {
                automatic(approval.manual(), approval.details())?;
                approval.poll().await?
            }
        };
    }
}

/// Advances only the bank's automatic login continuations within a fixed budget.
async fn login(client: &mut Client<HttpsTransport>) -> Result<(), ClientError> {
    let mut step = client.login().await?;
    let mut deadline = None;
    loop {
        step = match step {
            LoginStep::Ready(_) => return Ok(()),
            LoginStep::ChooseDevice(_) => return Err(MEDIUM.into()),
            LoginStep::EnterTan(_) => return Err(TAN.into()),
            LoginStep::ConfirmOnDevice(approval) => {
                let until = *deadline.get_or_insert_with(|| Instant::now() + POLL_TIMEOUT);
                automatic(approval.manual(), approval.details())?;
                if Instant::now() >= until {
                    return Err(AuthError::PollTimeout.into());
                }
                timeout_at(until, approval.poll())
                    .await
                    .map_err(|_| AuthError::PollTimeout)??
            }
        };
    }
}

/// Emits library diagnostics on stderr without enabling HTTP or TLS logs.
fn init_tracing() -> Result<(), tracing_subscriber::util::TryInitError> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter_fn(|metadata| {
            metadata.target() == "finster" || metadata.target().starts_with("finster::")
        }))
        .with(filter)
        .with(fmt::layer().with_writer(io::stderr))
        .try_init()
}

/// Builds a client without sending a message to the bank.
pub(super) fn client(creds: Credentials) -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    init_tracing()?;
    let config = DialogConfig {
        bank_code: creds.bank_code,
        user_id: creds.user_id,
        pin: creds.pin,
        system_id: creds.system_id,
    };
    let mut client = Client::new(HttpsTransport::new(&creds.endpoint)?, config);
    let mut auth = Authorization::default().with_poll_timeout(POLL_TIMEOUT);
    if let Some(name) = creds.tan_medium {
        auth = auth.with_medium(name);
    }
    client.set_authorization(auth)?;
    Ok(client)
}

/// Logs in and retains the headless policy for business authorization.
pub(super) async fn connect(creds: Credentials) -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    let mut client = client(creds)?;
    login(&mut client).await.map_err(|error| match error {
        ClientError::Authorization(AuthError::MediumSelectionRequired { .. }) => MEDIUM.into(),
        other => other,
    })?;
    Ok(client)
}

#[cfg(test)]
mod tests {
    use super::{AuthError, ChallengeDetails, Secret, automatic, display};

    /// Only automatic decoupled checks can proceed without a user gesture.
    #[test]
    fn refuses_manual_checks() {
        let details = ChallengeDetails::default();
        automatic(false, &details).expect("automatic check");
        assert!(matches!(
            automatic(true, &details),
            Err(AuthError::Unsupported(_))
        ));
    }

    /// Escapes bank control characters and refuses opaque media before display.
    #[test]
    fn renders_only_inert_challenge_text() {
        let mut details = ChallengeDetails {
            challenge: Some(Secret::new("check\n\u{1b}[2J".into())),
            medium: Some(Secret::new("private device".into())),
            order_reference: Some(Secret::new("private reference".into())),
            ..Default::default()
        };
        let mut output = Vec::new();
        display(&details, &mut output).expect("text display");
        assert_eq!(output, b"Verify in your banking app before approving. Bank challenge: \"check\\n\\u{1b}[2J\"\n");
        output.clear();
        details.hhd_uc = Some(Secret::new(vec![1]));
        assert!(display(&details, &mut output).is_err());
        assert!(output.is_empty());
    }
}
