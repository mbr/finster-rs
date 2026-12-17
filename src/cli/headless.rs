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
    field::{
        administration::feedback::{Feedback, Scope},
        security::tan::ChallengeDetails,
    },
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

/// Prints each bank entry on one line, escaping untrusted text and parameters.
pub(crate) fn write_feedback(mut output: impl Write, feedback: &[Feedback]) -> io::Result<()> {
    for Feedback { scope, entry } in feedback {
        write!(output, "Bank {}", entry.message.code())?;
        if let Scope::Segment(n) = scope {
            write!(output, " (segment {n}")?;
            if let Some(position) = &entry.element {
                write!(output, ", element {}", position.escape_debug())?;
            }
            write!(output, ")")?;
        }
        match entry.message.text() {
            Some(text) => write!(output, ": {text:?}")?,
            None => write!(output, ": [redacted]")?,
        }
        if !entry.parameters.is_empty() {
            write!(output, "; parameters: {:?}", entry.parameters)?;
        }
        writeln!(output)?;
    }
    Ok(())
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
            LoginStep::ChooseDevice(choice) => {
                return Err(AuthError::MediumSelectionRequired {
                    candidates: choice.candidates().to_vec(),
                }
                .into());
            }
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
    client.on_feedback(|feedback| {
        let _ = write_feedback(io::stderr().lock(), feedback);
    });
    let mut auth = Authorization::headless().with_poll_timeout(POLL_TIMEOUT);
    if let Some(name) = creds.tan_medium {
        auth = auth.with_medium(name);
    }
    client.set_authorization(auth)?;
    Ok(client)
}

/// Only unique bank designations can be used in the configuration. Never echo
/// a rejected config value, which might contain a misplaced credential.
fn device_error(names: &[Secret<String>], configured: Option<&Secret<String>>) -> String {
    if names.is_empty() {
        return "The bank listed no active device with a name for this TAN method.".into();
    }
    let matches = |name: &Secret<String>| names.iter().filter(|n| *n == name).count();
    let choices = names
        .iter()
        .filter(|name| matches(name) == 1)
        .map(|name| serde_json::to_string(name.reveal()).expect("device name is a string"))
        .collect::<Vec<_>>();
    if choices.is_empty() {
        return "Duplicate TAN device names. Give them distinct names at the bank.".into();
    }
    let reason = match configured {
        Some(name) if matches(name) > 1 => "Multiple TAN devices match tan_medium.",
        Some(_) => "No active TAN device matches tan_medium.",
        None if names.len() == 1 => "The bank didn't identify the device's TAN method.",
        None => "Multiple TAN devices available.",
    };
    match choices.as_slice() {
        [name] => format!("{reason} Set tan_medium = {name}"),
        _ => format!("{reason} Set tan_medium to one of: {}", choices.join(", ")),
    }
}

/// Logs in and retains the headless policy for business authorization.
pub(super) async fn connect(creds: Credentials) -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    let configured = creds.tan_medium.clone();
    let mut client = client(creds)?;
    match login(&mut client).await {
        Ok(()) => Ok(client),
        Err(ClientError::Authorization(AuthError::MediumSelectionRequired { candidates })) => {
            Err(device_error(&candidates, configured.as_ref()).into())
        }
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use finster::field::administration::feedback::{FeedbackEntry, FeedbackMessage};

    use super::{
        AuthError, ChallengeDetails, Feedback, Scope, Secret, automatic, device_error, display,
        write_feedback,
    };

    /// Display repeated and unknown notices without leaking push credentials.
    #[test]
    fn displays_bank_feedback_in_wire_order() {
        let notice = Feedback {
            scope: Scope::Segment(4),
            entry: FeedbackEntry {
                message: FeedbackMessage::new("3998".into(), "Notice\n\x1b[2J".into()),
                element: Some("2,1".into()),
                parameters: vec!["first".into(), String::new(), "a\nb".into()],
            },
        };
        let token = Feedback {
            scope: Scope::Message,
            entry: FeedbackEntry {
                message: FeedbackMessage::new("3090".into(), "secret".into()),
                element: None,
                parameters: vec![],
            },
        };
        let mut output = Vec::new();
        write_feedback(&mut output, &[notice.clone(), token, notice]).expect("write to memory");
        let line = r#"Bank 3998 (segment 4, element 2,1): "Notice\n\u{1b}[2J"; parameters: ["first", "", "a\nb"]"#;
        assert_eq!(
            String::from_utf8(output).expect("UTF-8"),
            format!("{line}\nBank 3090: [redacted]\n{line}\n")
        );
    }

    /// Keep actionable settings separate from stale, ambiguous or absent names.
    #[test]
    fn device_selection_messages() {
        let phone = Secret::new("Phone".to_owned());
        let tablet = Secret::new("Tablet".to_owned());
        let stale = Secret::new("private".to_owned());
        assert_eq!(
            device_error(&[], None),
            "The bank listed no active device with a name for this TAN method."
        );
        let mut names = vec![phone.clone(), tablet];
        assert_eq!(
            device_error(&names, None),
            "Multiple TAN devices available. Set tan_medium to one of: \"Phone\", \"Tablet\""
        );
        assert_eq!(
            device_error(&names[..1], Some(&stale)),
            "No active TAN device matches tan_medium. Set tan_medium = \"Phone\""
        );
        names.push(phone.clone());
        assert_eq!(
            device_error(&names, Some(&phone)),
            "Multiple TAN devices match tan_medium. Set tan_medium = \"Tablet\""
        );
        names.remove(1);
        assert!(device_error(&names, None).contains("distinct names"));
        let special = Secret::new("Phone \"1\"\n\\test".into());
        let message = device_error(&[special], Some(&stale));
        assert_eq!(message.lines().count(), 1);
        assert!(message.ends_with(r#"tan_medium = "Phone \"1\"\n\\test""#));
    }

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
