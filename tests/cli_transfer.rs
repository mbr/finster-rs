//! Checks that previews and invalid transfers never need a login.

#![cfg(feature = "cli")]

use std::process::{Command, Output};

/// Invokes the real binary with a deliberately nonexistent login file.
fn transfer(amount: &str, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_finster"))
        .args([
            "missing.toml",
            "transfer",
            "--to",
            "DE79 0000 0000 0000 0000 02",
            "--name",
            "Example",
            "--amount",
            amount,
        ])
        .args(extra)
        .output()
        .expect("run transfer command")
}

/// A preview is strictly local, even with an explicit debtor and purpose.
#[test]
fn preview_without_config() {
    let output = transfer(
        "0.1",
        &["--from", "DE09000000000000000001", "--purpose", "Invoice"],
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let preview = String::from_utf8(output.stdout).expect("UTF-8 preview");
    assert!(preview.contains("No payment sent"));
    assert!(preview.contains("0.10 EUR"));
    assert!(preview.contains("Invoice"));
    assert!(preview.contains("DE79000000000000000002"));
}

/// Approval is never implied and validation happens before login.
#[test]
fn invalid_payments_are_local() {
    for (amount, args, reason) in [
        ("0.001", &["--send"][..], "decimal places"),
        ("1", &["--send", "--purpose", "a\nb"], "invalid purpose"),
        ("1", &["--send", "--from", "DE123"], "invalid IBAN"),
        ("1", &["--confirm-match", "Notice"], "--send"),
    ] {
        let output = transfer(amount, args);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(reason));
    }
}
