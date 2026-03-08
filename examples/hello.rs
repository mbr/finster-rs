//! Dialog initialization example.
//!
//! Sends a dialog init message to a bank and prints the response.
//!
//! Usage: cargo run --example hello
//!
//! Requires examples/credentials.json with endpoint, bank_code, user_id, and pin.

use std::fs;

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use finster::dialog::{Dialog, DialogConfig, InitRequest, InitResponse, Message};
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

    // Build dialog
    let config = DialogConfig {
        bank_code: creds.bank_code,
        user_id: creds.user_id,
        pin: Secret::new(creds.pin),
        system_id: None,
    };
    let mut dialog = Dialog::new(config);

    // Create init request
    let (handle, init_msg) = dialog.init_request(&InitRequest::new());

    // Send to bank
    let response_bytes = match send(&creds.endpoint, init_msg.reveal()) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Send error: {}", e);
            return;
        }
    };

    // Handle response
    let responses = match dialog.handle(&response_bytes) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Dialog error: {}", e);
            return;
        }
    };

    // Print global codes
    println!("=== Global Codes ===");
    for code in &responses.global_codes {
        println!("  {:?} {} - {}", code.severity, code.code, code.text);
    }
    println!();

    // Extract typed init response
    match responses.get(&handle) {
        Ok(InitResponse {
            system_id,
            bank_name,
            codes,
        }) => {
            println!("=== Init Response ===");
            println!("  System ID: {}", system_id);
            if let Some(name) = bank_name {
                println!("  Bank: {}", name);
            }
            println!("  Codes:");
            for code in codes {
                println!("    {:?} {} - {}", code.severity, code.code, code.text);
            }
        }
        Err(e) => {
            eprintln!("Init error: {}", e);
        }
    }

    // Show unreferenced segments (BPD, etc.)
    println!();
    println!("=== Unreferenced Segments ===");
    for seg in responses.unreferenced() {
        println!("  {}", seg.seg_type());
    }
}
