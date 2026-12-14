//! Opens a headless session from an explicitly named TOML file.

use std::{error::Error, path::Path};

use finster::{
    client::{Client, Error as ClientError},
    transport::https::HttpsTransport,
    wire::writer::WireText,
};
use sec::Secret;

#[path = "headless.rs"]
pub(super) mod headless;

/// Loads the given configuration without including secret input in errors.
async fn credentials(path: &Path) -> Result<headless::Credentials, Box<dyn Error>> {
    let input = Secret::new(tokio::fs::read_to_string(path).await?);
    toml::from_str(input.reveal()).map_err(|_| {
        "expected TOML strings for endpoint, bank_code, user_id, pin and optional system_id or tan_medium".into()
    })
}

/// Verifies a stored FinTS identifier without silently normalizing it.
fn validate_id(id: &str) -> Result<(), &'static str> {
    if !(1..=30).contains(&id.chars().count())
        || id == "0"
        || id.trim_matches(' ') != id
        || WireText::an(id).is_err()
    {
        return Err("invalid system_id: use the bank-issued value for this login");
    }
    Ok(())
}

/// Renders a single pasteable TOML assignment, never interpolating unescaped text.
fn assignment(id: &str) -> Result<String, Box<dyn Error>> {
    validate_id(id)?;
    // JSON string escaping is valid TOML basic-string escaping for this repertoire.
    Ok(format!("system_id = {}", serde_json::to_string(id)?))
}

/// Shows the reported scope without treating misbound feedback as a rejection.
fn sync_error(error: ClientError, feedback: &[(Option<u16>, String)]) -> String {
    if feedback.is_empty() {
        return error.to_string();
    }
    let codes = feedback
        .iter()
        .map(|(reference, code)| match reference {
            None => code.clone(),
            Some(n) => format!("{code} (segment {n})"),
        })
        .collect::<Vec<_>>()
        .join(", ");
    match error {
        // 9040 has several meanings. Only the reference ties it to the signature.
        ClientError::BankRejected { .. }
            if feedback
                .iter()
                .any(|(r, code)| *r == Some(2) && code == "9040") =>
        {
            let reason = if feedback
                .iter()
                .any(|(r, code)| r.is_none() && code == "9800")
            {
                "The bank closed the session and reported a problem with the request signature"
            } else {
                "The bank reported a problem with the request signature"
            };
            format!(
                "{reason}.\n\
                 Check your user ID and PIN, and confirm that your bank has enabled FinTS access.\n\
                 Repeated failed logins can lock your account.\n\
                 Bank codes: {codes}"
            )
        }
        ClientError::BankRejected { .. } => format!("bank rejected request: {codes}"),
        ClientError::Dialog(_) | ClientError::Protocol(_) => {
            format!("{error}; unverified feedback: {codes}")
        }
        _ => error.to_string(),
    }
}

/// Requests an ID for an unconfigured profile without opening a business dialog.
pub(super) async fn synchronize(path: &Path) -> Result<(), Box<dyn Error>> {
    let creds = credentials(path).await?;
    if creds.system_id.is_some() {
        return Err(
            "system_id is already configured; remove it only to explicitly register a new system"
                .into(),
        );
    }
    let mut client = headless::client(creds)?;
    client
        .synchronize_system_id()
        .await
        .map_err(|error| sync_error(error, client.rejection_feedback()))?;
    println!(
        "{}",
        assignment(
            client
                .system_id()
                .ok_or("bank did not supply a system_id")?
        )?
    );
    Ok(())
}

/// Logs in using the configured ID, never registering a new system implicitly.
pub(super) async fn connect(path: &Path) -> Result<Client<HttpsTransport>, Box<dyn Error>> {
    let creds = credentials(path).await?;
    validate_id(creds.system_id.as_deref().ok_or(
        "missing system_id: run `finster <CONFIG> sync` and add its output to this configuration",
    )?)?;
    headless::connect(creds).await
}

#[cfg(test)]
mod tests {
    use finster::{client::Error, dialog::DialogError};

    use super::{assignment, sync_error};

    /// Distinguishes a reported rejection from uncorrelated diagnostics.
    #[test]
    fn displays_scoped_sync_feedback() {
        let feedback = [(None, "9800".into()), (Some(2), "9040".into())];
        let rejected = || Error::BankRejected {
            codes: vec!["9040".into(), "9800".into()],
            explanations: Vec::new(),
        };
        let message = sync_error(rejected(), &feedback);
        assert!(message.contains("closed the session"));
        assert!(message.contains("request signature"));
        assert!(message.contains("9800"));
        assert!(message.contains("9040 (segment 2)"));
        assert!(message.contains("can lock your account"));
        let other = [(None, "9800".into()), (Some(5), "9040".into())];
        assert_eq!(
            sync_error(rejected(), &other),
            "bank rejected request: 9800, 9040 (segment 5)"
        );
        let invalid = Error::Dialog(DialogError::InconsistentFrame);
        assert_eq!(
            sync_error(invalid, &feedback),
            "inconsistent FinTS frame or response reference; unverified feedback: 9800, 9040 (segment 2)"
        );
    }

    /// Preserves an opaque bank ID as one TOML field, including quotes and escapes.
    #[test]
    fn assignment_round_trips() {
        let id = "a'\"\\# +?:@ä";
        let line = assignment(id).expect("valid system ID");
        assert_eq!(line.lines().count(), 1);
        let table: toml::Table = toml::from_str(&line).expect("one TOML assignment");
        assert_eq!(table.len(), 1);
        assert_eq!(table["system_id"].as_str(), Some(id));
    }
}
