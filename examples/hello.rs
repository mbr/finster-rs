//! Dialog initialization example.
//!
//! Sends a dialog init message to a bank and prints the response.
//!
//! Usage: cargo run --example hello
//!
//! Requires examples/credentials.json with endpoint, bank_code, user_id, and pin.

use std::fs;

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use finster::dialog::{BankCode, Dialog, Output, UserId};
use sec::Secret;
use serde::Deserialize;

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
    let (init_msg, mut dialog) = Dialog::builder(
        BankCode::new(&creds.bank_code),
        UserId::new(&creds.user_id),
        Secret::new(creds.pin),
    )
    .initialize();

    println!("=== Request ===");
    println!("{}", String::from_utf8_lossy(&init_msg));
    println!();

    // Base64 encode and send to bank
    let encoded = BASE64.encode(&init_msg);
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(&creds.endpoint)
        .header("Content-Type", "text/plain")
        .body(encoded)
        .send()
        .expect("failed to send request");

    let status = response.status();
    let body = response.text().expect("failed to read response body");

    println!("=== Response (HTTP {}) ===", status);

    if status.is_success() {
        // Base64 decode
        match BASE64.decode(&body) {
            Ok(decoded) => {
                println!("{}", String::from_utf8_lossy(&decoded));
                println!();

                // Handle response through dialog state machine
                match dialog.handle(&decoded) {
                    Ok(Output::Initialized {
                        system_id,
                        bank_name,
                    }) => {
                        println!("=== Dialog Initialized ===");
                        println!("  System ID: {}", system_id);
                        if let Some(name) = bank_name {
                            println!("  Bank: {}", name);
                        }
                    }
                    Ok(other) => {
                        println!("Unexpected output: {:?}", other);
                    }
                    Err(e) => {
                        eprintln!("Dialog error: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("Base64 decode error: {}", e);
                println!("Raw response: {}", body);
            }
        }
    } else {
        println!("{}", body);
    }
}
