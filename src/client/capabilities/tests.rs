//! Initialization snapshots from Formals D.6 and E.1-3 and PIN/TAN B.3.

use super::{Capabilities, CapabilityError, PermissionStatus};
use crate::parse_message;

/// Parses a synthetic complete or deliberately incomplete initialization.
fn snapshot(raw: &[u8]) -> Result<Capabilities, CapabilityError> {
    Capabilities::from_init(&parse_message(raw).expect("valid fixture framing"))
}

/// The same account can have different permissions in a subsequent dialog.
#[test]
fn account_scope_and_security_functions_do_not_outlive_login() {
    let rows = concat!(
        "HIBPA:2:3:4+2+280:10020030+Bank+1+1+300+128'",
        "HIUPA:3:4:4+user+0+0'",
        "HIUPD:4:6:4+01::280:10020030++user+++Holder++++HKSAL:2'",
        "HIUPD:5:6:4+++user+++Holder++++HKPUR:1'",
        "HIRMS:6:2:4+3920::Allowed:900:999'",
        "HISALS:7:8:4+1+1+1+N'"
    );
    let caps = snapshot(rows.as_bytes()).expect("init parameters");
    caps.validate_login("10020030", "user")
        .expect("bound origin");
    assert_eq!(
        caps.validate_login("10020030", "other"),
        Err(CapabilityError::InvalidParameters)
    );
    assert_eq!(caps.max_message_size(), Some(128 * 1024));
    assert_eq!(caps.allowed_functions(), Some([900, 999].as_slice()));
    assert_eq!(caps.accounts().count(), 1);
    let id = caps.accounts().next().expect("one account").0;
    assert_eq!(
        caps.negotiate(id, "HKSAL", "HISALS", &[8]),
        Err(CapabilityError::MultipleSignatures)
    );
    assert_eq!(
        caps.account_permission(id, "HKPUR"),
        Ok(PermissionStatus::Forbidden)
    );
    assert!(caps.general_listed("HKPUR"));
    let other = snapshot(rows.as_bytes()).expect("second dialog");
    assert_eq!(
        other.check_account(id, "HKSAL"),
        Err(CapabilityError::UnknownAccount)
    );
}

/// Declarations must agree in both scope and meaning before they are trusted.
#[test]
fn rejects_misbound_ambiguous_and_incomplete_parameters() {
    for raw in [
        b"HIRMS:2:2:4+3920::Allowed:998'".as_slice(),
        b"HIUPA:3:4:3+user+1+0'",
        b"HISALS:2:8:4+1+1+1+N'HISALS:3:8:4+1+1+1+J'",
    ] {
        assert_eq!(
            snapshot(raw).expect_err("invalid snapshot"),
            CapabilityError::InvalidParameters
        );
    }
    let caps = snapshot(b"HIUPD:2:6:4+01::280:10020030++user+++Holder'").expect("parameter row");
    assert_eq!(
        caps.validate_login("10020030", "user"),
        Err(CapabilityError::InvalidParameters)
    );
}
