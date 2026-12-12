//! Exercises system ID policy at the CLI process boundary.

#![cfg(feature = "cli")]

use std::{env, fs, path::PathBuf, process::Command, time::SystemTime};

/// Removes the isolated working directory even after an assertion failure.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Checks that a rejected command leaves its inputs and destination untouched.
///
/// # Panic
///
/// Panics on fixture errors or an unexpected process result.
fn assert_rejected(args: &[&str], case: &str, id_line: &str) {
    let dir = env::temp_dir().join(format!("finster-cli-{:032x}", rand::random::<u128>()));
    fs::create_dir(&dir).expect("create working directory");
    let scratch = Scratch(dir);
    let path = scratch.0.join("config.toml");
    let config = format!(
        "# Synthetic offline fixture\n\
         endpoint = 'https://127.0.0.1:0/private-endpoint'\n\
         bank_code = '12345678'\n\
         user_id = 'private-user'\n\
         pin = 'private-pin'\n\
         tan_medium = 'private-medium'\n\
         {id_line}\n"
    );
    fs::write(&path, &config).expect("write synthetic config");
    fs::File::open(&path)
        .expect("open config")
        .set_modified(SystemTime::UNIX_EPOCH)
        .expect("mark original config timestamp");

    let output = Command::new(env!("CARGO_BIN_EXE_finster"))
        .current_dir(&scratch.0)
        .env_clear()
        .env("RUST_LOG", "finster=debug")
        .arg("config.toml")
        .args(args)
        .output()
        .expect("run finster");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let context = format!("{args:?} ({case})");
    assert!(!output.status.success(), "{context}: expected failure");
    assert!(output.stdout.is_empty(), "{context}: unexpected stdout");
    for secret in [
        "private-endpoint",
        "12345678",
        "private-user",
        "private-pin",
        "private-medium",
        "private-id",
    ] {
        assert!(
            !stderr.contains(secret),
            "{context}: config value in stderr"
        );
    }
    assert!(
        stderr.contains("system_id"),
        "{context}: unexpected diagnostic: {stderr}"
    );
    assert!(
        !stderr.contains("sending FinTS request"),
        "{context}: attempted network exchange"
    );
    assert_eq!(
        fs::read(&path).expect("read config"),
        config.as_bytes(),
        "{context}"
    );
    assert_eq!(
        fs::metadata(&path)
            .expect("stat config")
            .modified()
            .expect("read timestamp"),
        SystemTime::UNIX_EPOCH,
        "{context}: config rewritten"
    );
    assert!(
        !scratch
            .0
            .join("out")
            .try_exists()
            .expect("check export destination"),
        "{context}: export directory created"
    );
}

/// Rejects synchronization when a system ID is already configured.
#[test]
fn sync_rejects_existing_system_id() {
    assert_rejected(&["sync"], "existing", "system_id = 'private-id'");
}

/// Requires a usable system ID for every business command.
#[test]
fn business_commands_reject_missing_and_malformed_system_id() {
    for args in [
        &["accounts"][..],
        &["transactions", "export", "out"],
        &[
            "transfer",
            "--to",
            "DE79000000000000000002",
            "--name",
            "Example",
            "--amount",
            "0.01",
            "--send",
        ],
    ] {
        for (case, line) in [
            ("absent", ""),
            ("empty", "system_id = ''"),
            ("zero", "system_id = '0'"),
            ("control", r#"system_id = "private-id\u0001""#),
            ("too long", "system_id = 'private-id-12345678901234567890x'"),
        ] {
            assert_rejected(args, case, line);
        }
    }
}
