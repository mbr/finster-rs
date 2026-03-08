//! Dialog initialization example.
//!
//! Sends a dialog init message to a bank and prints the response.
//!
//! Usage: cargo run --example hello
//!
//! Requires examples/credentials.json with endpoint, bank_code, user_id, and pin.

use std::fs;

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use finster::{
    PRODUCT_ID, parse_message,
    segments::{
        Segment, hkidn::Hkidn, hksyn::Hksyn, hkvvb::Hkvvb, hnhbk::Hnhbk, hnhbs::Hnhbs,
        hnsha::Hnsha, hnshk::Hnshk, hnvsd::Hnvsd, hnvsk::Hnvsk,
    },
    wire::MessageWriter,
};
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

/// Builds a dialog initialization message.
fn build_init_message(creds: &Credentials) -> Vec<u8> {
    let now = jiff::Zoned::now();
    let datetime = now.datetime();
    let security_reference = format!("{}", now.timestamp().as_millisecond() % 100_000_000);
    let system_id = "0";
    let message_number = 1;

    // Inner segments (inside HNVSD): HNSHK + HKIDN + HKVVB + HKSYN + HNSHA
    let hnshk = Hnshk::one_step(
        2,
        &security_reference,
        1,
        &creds.bank_code,
        &creds.user_id,
        system_id,
        datetime,
    );
    let hkidn = Hkidn::new(3, &creds.bank_code, &creds.user_id, system_id);
    let hkvvb = Hkvvb::new(4, PRODUCT_ID, "1.0.0");
    let hksyn = Hksyn::new_system_id(5);
    let hnsha = Hnsha::pin_only(6, &security_reference, &creds.pin);

    let mut inner = Vec::new();
    {
        let mut inner_msg = MessageWriter::new(&mut inner);
        hnshk.write_to(&mut inner_msg);
        hkidn.write_to(&mut inner_msg);
        hkvvb.write_to(&mut inner_msg);
        hksyn.write_to(&mut inner_msg);
        hnsha.write_to(&mut inner_msg);
    }

    // Outer segments: HNVSK + HNVSD + HNHBS
    let hnvsk = Hnvsk::pin_tan(&creds.bank_code, &creds.user_id, system_id, datetime);
    let hnvsd = Hnvsd::new(999, inner);
    let hnhbs = Segment::new(7, Hnhbs::new(message_number));

    let mut body = Vec::new();
    {
        let mut body_msg = MessageWriter::new(&mut body);
        hnvsk.write_to(&mut body_msg);
        hnvsd.write_to(&mut body_msg);
        hnhbs.write_to(&mut body_msg);
    }

    // Header: HNHBK (needs final body length)
    let hnhbk = Hnhbk::new("0", message_number, body.len());

    let mut message = Vec::new();
    {
        let mut msg = MessageWriter::new(&mut message);
        hnhbk.write_to(&mut msg);
    }
    message.extend(body);

    message
}

fn main() {
    // Load credentials
    let creds_path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/credentials.json");
    let creds_json = fs::read_to_string(creds_path).expect("failed to read credentials.json");
    let creds: Credentials =
        serde_json::from_str(&creds_json).expect("failed to parse credentials");

    // Build message
    let message = build_init_message(&creds);
    println!("=== Request ===");
    println!("{}", String::from_utf8_lossy(&message));
    println!();

    // Base64 encode
    let encoded = BASE64.encode(&message);

    // Send to bank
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

                // Parse segments
                match parse_message(&decoded) {
                    Ok(segments) => {
                        println!("=== Parsed {} segments ===", segments.len());
                        for seg in &segments {
                            println!(
                                "  {}:{} (v{})",
                                seg.seg_type(),
                                seg.seg_num(),
                                seg.version()
                            );
                        }
                    }
                    Err(e) => eprintln!("Parse error: {}", e),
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
