//! Lists the accounts returned by the bank and their booked balances.

use std::{error::Error, fmt::Write, io};

use finster::{
    client::{
        Client, Error as ClientError,
        auth::{
            AuthError,
            integration::{Authorization, ChallengeAnswer, ChallengeHandler, StatusConfirmation},
        },
        login::LoginStep,
    },
    dialog::DialogConfig,
    field::security::tan::ChallengeDetails,
    transport::https::HttpsTransport,
};
use sec::Secret;
use serde::Deserialize;
use tracing_subscriber::{
    EnvFilter, filter::filter_fn, fmt, layer::SubscriberExt, util::SubscriberInitExt,
};

/// Connection details supplied as JSON on standard input.
#[derive(Deserialize)]
struct Credentials {
    /// Bank's FinTS HTTPS endpoint.
    endpoint: String,
    /// German bank code (BLZ).
    bank_code: String,
    /// FinTS user identifier.
    user_id: String,
    /// FinTS PIN.
    pin: Secret<String>,
    /// Bank-registered device name when a TAN medium must be selected.
    tan_medium: Option<Secret<String>>,
}

/// Presents authorization requests on the controlling terminal, never stdin.
struct Terminal {
    /// Reads one hidden response to a displayed prompt.
    read: fn(&str) -> Result<Secret<String>, AuthError>,
}

/// Reads an explicit response without echoing or logging user input.
fn prompt(message: &str) -> Result<Secret<String>, AuthError> {
    rpassword::prompt_password(message)
        .map(Secret::new)
        .map_err(|error| {
            if error.kind() != io::ErrorKind::Interrupted {
                eprintln!("Bank authorization requires an interactive terminal; stopping.");
            }
            AuthError::Cancelled
        })
}

/// Shows bank text literally and refuses challenge formats this UI cannot show.
fn challenge_text(details: &ChallengeDetails) -> Result<String, AuthError> {
    if details.hhd_uc.is_some() {
        return Err(AuthError::Unsupported(
            "cannot display binary challenge on terminal",
        ));
    }
    let mut message = String::new();
    if let Some(text) = &details.challenge {
        writeln!(message, "Bank challenge: {:?}", text.reveal()).expect("writing to String");
    }
    if let Some(name) = &details.medium {
        writeln!(message, "Bank device: {:?}", name.reveal()).expect("writing to String");
    }
    if let Some(expires) = &details.expires {
        writeln!(message, "Expires (bank time): {expires}").expect("writing to String");
    }
    Ok(message)
}

impl Terminal {
    /// Reads a TAN only after displaying the request for verification.
    fn enter_tan(&self, details: &ChallengeDetails) -> Result<Secret<String>, AuthError> {
        let mut message = challenge_text(details)?;
        message.push_str("Verify the request, then enter the TAN to approve (empty cancels): ");
        let tan = (self.read)(&message)?;
        if tan.reveal().is_empty() {
            Err(AuthError::Cancelled)
        } else {
            Ok(tan)
        }
    }

    /// Selects one registered device without approving any operation.
    fn select_medium(&self, candidates: &[Secret<String>]) -> Result<usize, AuthError> {
        let mut message = String::from("Registered TAN devices:\n");
        for (index, name) in candidates.iter().enumerate() {
            writeln!(message, "{}. {:?}", index + 1, name.reveal()).expect("writing to String");
        }
        message.push_str("Choose a device by number (empty cancels): ");
        (self.read)(&message)?
            .reveal()
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .filter(|&i| i < candidates.len())
            .ok_or(AuthError::Cancelled)
    }

    /// Permits one status query after the user confirms approval on the device.
    fn confirm_app_approval(&self, details: &ChallengeDetails) -> Result<(), AuthError> {
        let mut message = challenge_text(details)?;
        message.push_str(
            "Verify the request on your device. If you approved it, type yes to check its status: ",
        );
        if (self.read)(&message)?.reveal() == "yes" {
            Ok(())
        } else {
            Err(AuthError::Cancelled)
        }
    }
}

impl ChallengeHandler for Terminal {
    fn challenge<'a>(
        &'a mut self,
        details: &'a ChallengeDetails,
        decoupled: bool,
    ) -> ChallengeAnswer<'a> {
        Box::pin(async move {
            if decoupled {
                return self.confirm_app_approval(details).map(|()| None);
            }
            self.enter_tan(details).map(Some)
        })
    }

    fn confirm_status<'a>(&'a mut self, details: &'a ChallengeDetails) -> StatusConfirmation<'a> {
        Box::pin(async move { self.confirm_app_approval(details) })
    }
}

/// Presents each login step and resumes only with the user's answer.
async fn login(
    client: &mut Client<HttpsTransport>,
    terminal: &Terminal,
) -> Result<(), ClientError> {
    let mut step = client.login().await?;
    loop {
        step = match step {
            LoginStep::Ready => return Ok(()),
            LoginStep::ChooseDevice(choice) => {
                let index = terminal.select_medium(choice.candidates())?;
                choice.select(index).await?
            }
            LoginStep::EnterTan(challenge) => {
                let tan = terminal.enter_tan(challenge.details())?;
                challenge.submit(tan).await?
            }
            LoginStep::ConfirmOnDevice(approval) => {
                terminal.confirm_app_approval(approval.details())?;
                approval.poll().await?
            }
        };
    }
}

/// Prints each account's booked balance when the bank allows the enquiry.
async fn print_balances(
    endpoint: &str,
    config: DialogConfig,
    medium: Option<Secret<String>>,
) -> Result<(), Box<dyn Error>> {
    let mut client = Client::new(HttpsTransport::new(endpoint)?, config);
    let mut auth = Authorization::default().with_handler(Box::new(Terminal { read: prompt }));
    if let Some(name) = medium {
        auth = auth.with_medium(name);
    }
    client.set_authorization(auth)?;
    login(&mut client, &Terminal { read: prompt }).await?;

    let accounts: Vec<_> = client
        .accounts()
        .map(|(id, account)| (*id, account.product.clone()))
        .collect();
    if accounts.is_empty() {
        println!("The bank returned no accounts.");
    }

    for (index, (id, product)) in accounts.into_iter().enumerate() {
        let label = product.as_deref().unwrap_or("Account").escape_debug();
        println!("{}. {label}", index + 1);
        match client.balance(&id).await {
            Ok(balance) => println!("   Booked balance: {}", balance.booked),
            Err(ClientError::NotAllowed { .. } | ClientError::NotSupported { .. }) => {
                println!("   Balance unavailable for this account.");
            }
            Err(error) => return Err(error.into()),
        }
        println!();
    }

    client.close().await?;
    Ok(())
}

/// Emits library diagnostics on stderr without enabling HTTP or TLS logs.
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter_fn(|metadata| {
            metadata.target() == "finster" || metadata.target().starts_with("finster::")
        }))
        .with(filter)
        .with(fmt::layer().with_writer(io::stderr))
        .init();
}

/// Reads connection details from standard input and runs the example.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    init_tracing();
    let creds: Credentials = serde_json::from_reader(io::stdin().lock())
        .map_err(|_| "expected JSON with endpoint, bank_code, user_id and pin on stdin")?;
    let config = DialogConfig {
        bank_code: creds.bank_code,
        user_id: creds.user_id,
        pin: creds.pin,
        system_id: None,
    };

    print_balances(&creds.endpoint, config, creds.tan_medium).await
}

#[cfg(test)]
mod tests {
    use super::{AuthError, ChallengeDetails, ChallengeHandler, Secret, Terminal};

    /// Checks that a device choice or an empty answer never authorizes a poll.
    #[tokio::test]
    async fn device_choice_is_not_approval() {
        let names = [Secret::new("phone".into()), Secret::new("tablet".into())];
        let mut terminal = Terminal {
            read: |_| Ok(Secret::new("2".into())),
        };
        assert_eq!(terminal.select_medium(&names).expect("valid device"), 1);
        let details = ChallengeDetails::default();
        assert!(matches!(
            terminal.confirm_status(&details).await,
            Err(AuthError::Cancelled)
        ));
        terminal.read = |_| Ok(Secret::new(String::new()));
        assert!(matches!(
            terminal.challenge(&details, true).await,
            Err(AuthError::Cancelled)
        ));
        terminal.read = |_| Ok(Secret::new("yes".into()));
        terminal
            .confirm_status(&details)
            .await
            .expect("explicit confirmation");
    }

    /// Shows text as inert content and rejects binary challenges before prompting.
    #[tokio::test]
    async fn verifies_display_before_tan_entry() {
        let mut details = ChallengeDetails {
            challenge: Some(Secret::new("Example\u{1b}[2J".into())),
            ..Default::default()
        };
        let mut terminal = Terminal {
            read: |prompt| {
                assert!(prompt.contains("Example\\u{1b}[2J"));
                Ok(Secret::new("001234".into()))
            },
        };
        let tan = terminal
            .challenge(&details, false)
            .await
            .expect("text challenge")
            .expect("TAN");
        assert_eq!(tan.reveal(), "001234");
        details.hhd_uc = Some(Secret::new(vec![1]));
        terminal.read = |_| panic!("must not prompt for unsupported media");
        assert!(matches!(
            terminal.challenge(&details, false).await,
            Err(AuthError::Unsupported(_))
        ));
    }
}
