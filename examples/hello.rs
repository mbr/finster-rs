//! Dialog initialization example.
//!
//! Sends a dialog init message to a bank and prints the response.
//!
//! Usage: cargo run --example hello
//!
//! Requires examples/credentials.json with endpoint, bank_code, user_id, and pin.

use std::fs;

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use finster::dialog::{Dialog, Message, Output};
use sec::Secret;
use serde::Deserialize;

/// Sends a FinTS message to a bank endpoint and returns the decoded response.
fn send(endpoint: &str, msg: &Message) -> Result<Vec<u8>, String> {
    println!("=== Request ===");
    println!("{:?}", msg);
    println!();

    let encoded = BASE64.encode(msg.as_bytes());
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(endpoint)
        .header("Content-Type", "text/plain")
        .body(encoded)
        .send()
        .map_err(|e| format!("request failed: {}", e))?;

    let status = response.status();
    let body = response
        .text()
        .map_err(|e| format!("failed to read response: {}", e))?;

    if !status.is_success() {
        return Err(format!("HTTP {}: {}", status, body));
    }

    let decoded = BASE64
        .decode(&body)
        .map_err(|e| format!("base64 decode failed: {}", e))?;

    println!("=== Response ===");
    println!("{}", String::from_utf8_lossy(&decoded));
    println!();

    Ok(decoded)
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
    pin: String,
}

fn main() {
    // Load credentials
    let creds_path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/credentials.json");
    let creds_json = fs::read_to_string(creds_path).expect("failed to read credentials.json");
    let creds: Credentials =
        serde_json::from_str(&creds_json).expect("failed to parse credentials");

    // Build dialog and get init message
    let (init_msg, mut dialog) =
        Dialog::builder(&creds.bank_code, &creds.user_id, Secret::new(creds.pin)).initialize();

    // Send to bank
    let decoded = match send(&creds.endpoint, init_msg.reveal()) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Send error: {}", e);
            return;
        }
    };

    // Handle response through dialog state machine
    let outputs = match dialog.handle(&decoded) {
        Ok(outputs) => outputs,
        Err(e) => {
            eprintln!("Dialog error: {}", e);
            return;
        }
    };

    println!("=== Outputs ===");
    for output in outputs {
        match output {
            Output::Initialized {
                system_id,
                bank_name,
            } => {
                println!("Initialized: system_id={}", system_id);
                if let Some(name) = bank_name {
                    println!("  bank={}", name);
                }
            }
            Output::Ended => {
                println!("Ended");
            }
            Output::Message {
                code,
                text,
                reference,
            } => {
                if let Some(r) = reference {
                    println!("Message[{}]: {} - {}", r, code, text);
                } else {
                    println!("Message: {} - {}", code, text);
                }
            }
            Output::UnknownSegment(seg) => {
                println!("Unknown: {}", seg.seg_type());
            }
        }
    }
}
