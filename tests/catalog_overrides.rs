//! Checks the GV tables' restrictions on individual business transactions.

mod schema_support;

use finster::{
    schema::layouts::{Hifpb1, Hikau1, Hipkb1, Hkdsw1, Hkkaa1, Hkpvl1, Hkwek1},
    segments::{DecodeError, SegmentPayload},
};
use schema_support::{decode, encoded};

/// GV p376 permits format types 1-7 and 9 and a strictly positive entry limit.
#[test]
fn sparse_statement_format_and_positive_limit() {
    let mut order = decode::<Hkkaa1>(b"HKKAA:1:1++9+1+9999'").expect("permitted format and limit");
    order.formattyp = Some("8".into());
    assert!(encoded(&order, 1, None).is_err());
    order.formattyp = Some("7".into());
    order.maximale_anzahl_eintraege = Some(0);
    assert!(encoded(&order, 1, None).is_err());
    for bad in [b"HKKAA:1:1++8+1+1'", b"HKKAA:1:1++9+1+0'"] {
        assert!(matches!(
            decode::<Hkkaa1>(bad),
            Err(DecodeError::Payload(_))
        ));
    }
}

/// Distinguishes protocol restrictions from general scalar or enum syntax.
fn check<T: SegmentPayload>(good: &[u8], bad: &[u8]) {
    assert!(decode::<T>(good).is_ok());
    assert!(matches!(decode::<T>(bad), Err(DecodeError::Payload(_))));
}

/// Checks dictionary domains and the narrower restrictions at their use sites.
#[test]
fn enforces_reviewed_business_codes() {
    check::<Hipkb1>(b"HIPKB:4:1:3+++90'", b"HIPKB:4:1:3+++91'");
    check::<Hifpb1>(
        b"HIFPB:4:1:3+App+Vendor+ID+9'",
        b"HIFPB:4:1:3+App+Vendor+ID+1'",
    );
    check::<Hikau1>(b"HIKAU:4:1:3+1+2+J'", b"HIKAU:4:1:3+1+3+J'");
    check::<Hkpvl1>(
        b"HKPVL:3:1++Name+Registration+9'",
        b"HKPVL:3:1++Name+Registration+4'",
    );
    check::<Hkwek1>(b"HKWEK:3:1+3+Text'", b"HKWEK:3:1+4+Text'");
    check::<Hkdsw1>(
        b"HKDSW:3:1+++1,:EUR+++++++MD06++ID'",
        b"HKDSW:3:1+++1,:EUR+++++++MD09++ID'",
    );
    assert!(matches!(
        decode::<Hkdsw1>(b"HKDSW:3:1+++0,:EUR+++++++MD01++ID'"),
        Err(DecodeError::Payload(_))
    ));
}
