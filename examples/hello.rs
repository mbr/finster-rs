//! Dialog initialization example.
//!
//! Sends a dialog init message to a bank and prints the response.
//!
//! Usage: cargo run --example hello
//!
//! Requires examples/credentials.json with endpoint, bank_code, user_id, and pin.

use std::{error::Error, fs};

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use finster::dialog::{
    Dialog, DialogConfig, Message,
    init::{InitRequest, InitResponse},
};
use sec::Secret;
use serde::Deserialize;

/// Failures while exchanging a message with the endpoint.
#[derive(Debug, thiserror::Error)]
enum SendError {
    /// Sending the request failed.
    #[error("request failed")]
    Request(#[source] reqwest::Error),
    /// The endpoint returned an unsuccessful status.
    #[error("HTTP {0}")]
    Status(reqwest::StatusCode),
    /// Reading the response body failed.
    #[error("failed to read response")]
    Body(#[source] reqwest::Error),
    /// The response was not valid base64.
    #[error("base64 decode failed")]
    Decode(#[source] base64::DecodeError),
}

/// Sends a FinTS message to a bank endpoint and returns the decoded response.
fn send(endpoint: &str, msg: &Secret<Message>) -> Result<Vec<u8>, SendError> {
    let encoded = BASE64.encode(msg.reveal().as_bytes());
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(endpoint)
        .header("Content-Type", "text/plain")
        .body(encoded)
        .send()
        .map_err(SendError::Request)?;

    let status = response.status();
    if !status.is_success() {
        return Err(SendError::Status(status));
    }

    let body = response.text().map_err(SendError::Body)?;
    BASE64.decode(body).map_err(SendError::Decode)
}

/// Credentials loaded from JSON file.
#[derive(Deserialize)]
struct Credentials {
    /// FinTS endpoint URL.
    endpoint: String,
    /// Bank code (BLZ).
    bank_code: String,
    /// User identifier.
    user_id: String,
    /// PIN.
    pin: Secret<String>,
}

/// Initializes the dialog and reports the bank's response.
fn main() -> Result<(), Box<dyn Error>> {
    // Load credentials
    let creds_path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/credentials.json");
    let file = fs::File::open(creds_path)?;
    let creds: Credentials = serde_json::from_reader(file)?;

    // Build dialog
    let config = DialogConfig {
        bank_code: creds.bank_code,
        user_id: creds.user_id,
        pin: creds.pin,
        system_id: None,
    };
    let mut dialog = Dialog::new(config);

    // Create init request
    let (handle, init_msg) = dialog.init_request(&InitRequest::new())?;

    // Send to bank
    let response_bytes = send(&creds.endpoint, &init_msg)?;

    // Handle response
    let responses = dialog.handle(&response_bytes)?;

    // Print global codes
    println!("=== Global Codes ===");
    for code in &responses.global_codes {
        println!("  {:?} {} - {}", code.severity, code.code, code.text);
    }
    println!();

    // Extract typed init response
    let InitResponse {
        system_id,
        bank_name,
        codes,
    } = responses.get(&handle)?;
    println!("=== Init Response ===");
    if let Some(id) = system_id {
        println!("  System ID: {id}");
    }
    if let Some(name) = bank_name {
        println!("  Bank: {}", name);
    }
    println!("  Codes:");
    for code in codes {
        println!("    {:?} {} - {}", code.severity, code.code, code.text);
    }

    // Show unreferenced segments (BPD, etc.)
    println!();
    println!("=== Unreferenced Segments ===");
    for seg in responses.unreferenced() {
        println!("  {}", seg.seg_type());
    }
    Ok(())
}
