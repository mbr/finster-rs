//! Exercises generated decoders with original wire examples rather than encoder output.

use finster::{
    parse_message,
    schema::{Body, Error},
};

/// Requires valid wire syntax so a rejected fixture must fail in the body decoder.
fn decode(wire: &[u8]) -> Result<Option<Body>, Error> {
    let segments = parse_message(wire).expect("valid FinTS wire syntax");
    let [segment] = segments.as_slice() else {
        panic!("expected one fixture segment");
    };
    Body::decode(segment)
}

/// Uses the literal examples on PDF pages 145, 148 and 158 of FinTS 3.0 Formals.
#[test]
fn decodes_formals_examples() {
    for wire in [
        &b"HKDVK:3:2+CHF+EUR'"[..],
        b"HKFRD:3:2+280:10020030+1234567+2002+2003'",
        b"HKWPI:4:3++2:723600'",
    ] {
        assert!(matches!(decode(wire), Ok(Some(_))), "{wire:?}");
    }
}

/// Changes one property at a time: presence, framing, list bound or group width.
#[test]
fn rejects_malformed_documented_layouts() {
    for wire in [
        &b"HKDVK:3:2+CHF'"[..],
        b"HKDVK:3:2+CHF+@3@EUR'",
        b"HKFRD:3:2+280:10020030+1234567+2001+2002+2003+2004+2005+2006+2007+2008+2009+2010'",
        b"HKWPI:4:3++2:723600:unexpected'",
    ] {
        assert!(decode(wire).is_err(), "{wire:?}");
    }
}

/// Leaves both unknown versions and hand-written registrations to the caller.
#[test]
fn does_not_claim_unregistered_pairs() {
    assert!(matches!(decode(b"HKDVK:3:99+CHF+EUR'"), Ok(None)));
    assert!(matches!(decode(b"HIFRDS:13:2:5+1+2+1'"), Ok(None)));
}
