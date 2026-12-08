//! Public wire API checks against the FinTS 3.0 Formals examples.

use finster::{parse_message, wire};

/// Typed body readers distinguish identical payloads with different framing.
#[test]
fn tracks_binary_fields_by_segment_group_and_element() {
    let input = b"HITST:1:1+abc:@3@abc++@0@'HITST:2:1+abc+?@0?@'";
    let segments = parse_message(input).expect("mixed binary and text");
    let [first, second] = segments.as_slice() else {
        panic!("two segments")
    };
    assert_eq!(first.de(0, 0), first.de(0, 1));
    assert!(!first.is_binary(0, 0));
    assert!(first.is_binary(0, 1));
    assert!(!first.is_binary(1, 0));
    assert!(first.is_binary(2, 0));
    assert!(!second.is_binary(0, 1));
    assert!(!second.is_binary(1, 0));
    assert!(!second.is_binary(2, 0));
}

/// The BPD/UPD examples in H.2.4.1 retain positions without a segment schema.
#[test]
fn reads_bank_and_user_parameters_without_schema() {
    let input = b"HIBPA:4:3:4+3+280:10020030+Musterbank in Musterstadt+1+1:2:3+201:210:220:300+100'\
                  HIKOM:5:4:2+280:10020030+1+1:12345678:00+2:123.123.123.123::UUE:1+2:www.bankname.de::UUE:1'\
                  HIUPD:16:5:4+1234567:280:10020030+12345+1+EUR+Ernst M\xfcller++Giro Spezial+T:2000,:EUR+HKPRO:1+HKSAK:1+HKISA:1+HKSSP:1+HKLAS:1+HKKAN:1+HKKAZ:1+HKSAL:1'";
    let segments = parse_message(input).expect("Formals parameter segments");
    let headers: Vec<_> = segments
        .iter()
        .map(|s| (s.seg_type(), s.seg_num(), s.version(), s.reference()))
        .collect();
    assert_eq!(
        headers,
        [
            ("HIBPA", 4, 3, Some(4)),
            ("HIKOM", 5, 4, Some(2)),
            ("HIUPD", 16, 5, Some(4))
        ]
    );
    let [bank, addresses, account] = segments.as_slice() else {
        panic!("expected three segments")
    };
    assert_eq!(bank.de(5, 3), Some(b"300".as_slice()));
    assert_eq!(addresses.de(3, 2), Some(b"".as_slice()));
    assert_eq!(addresses.de(4, 3), Some(b"UUE".as_slice()));
    assert_eq!(account.de(4, 0), Some(b"Ernst M\xfcller".as_slice()));
    assert!(
        account
            .deg(5)
            .expect("placeholder for second name")
            .0
            .is_empty()
    );
    assert_eq!(account.de(7, 1), Some(b"2000,".as_slice()));
    assert_eq!(account.de(15, 0), Some(b"HKSAL".as_slice()));
    assert_eq!(
        wire::serialize_segments(&wire::parse_segments(input).expect("text segments")),
        input
    );
}
