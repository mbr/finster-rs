//! Exercises generated decoders with original wire examples rather than encoder output.

mod schema_support;

use finster::{
    schema::layouts::{Hkdvk2, Hkfrd2, Hkwpi3},
    segments::DecodeError,
};
use schema_support::{decode, encoded};

/// Uses the literal examples on PDF pages 145, 148 and 158 of FinTS 3.0 Formals.
#[test]
fn decodes_formals_examples() {
    let wire = b"HKDVK:3:2+CHF+EUR'";
    let rates = decode::<Hkdvk2>(wire).expect("exchange rates request");
    assert_eq!(encoded!(rates, 3, None).expect("documented fields"), wire);
    assert!(decode::<Hkfrd2>(b"HKFRD:3:2+280:10020030+1234567+2002+2003'").is_ok());
    assert!(decode::<Hkwpi3>(b"HKWPI:4:3++2:723600'").is_ok());
}

/// Changes one property at a time: presence, framing, list bound or group width.
#[test]
fn rejects_malformed_documented_layouts() {
    assert!(decode::<Hkdvk2>(b"HKDVK:3:2+CHF'").is_err());
    assert!(decode::<Hkdvk2>(b"HKDVK:3:2+CHF+@3@EUR'").is_err());
    assert!(
        decode::<Hkfrd2>(
            b"HKFRD:3:2+280:10020030+1234567+2001+2002+2003+2004+2005+2006+2007+2008+2009+2010'"
        )
        .is_err()
    );
    assert!(decode::<Hkwpi3>(b"HKWPI:4:3++2:723600:unexpected'").is_err());
}

/// Rejects both a different version and a different segment identifier.
#[test]
fn rejects_other_pairs() {
    for wire in [&b"HKDVK:3:99+CHF+EUR'"[..], b"HIFRDS:13:2:5+1+2+1'"] {
        assert!(matches!(
            decode::<Hkdvk2>(wire),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}
