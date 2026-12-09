//! Status-specific wire rules from Formals C.7 and C.9.

use finster::{
    parse_message,
    segments::{
        SegmentPayload,
        hi::{Hipro4, Hipros4},
        hk::{Hklif1, Hkpro4},
    },
    wire::{ParsedSegment, writer::MessageWriter},
};
use jiff::civil::{date, time};

/// Parses the framing without validating the typed payload.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire).expect("valid framing").remove(0)
}

/// Checks that lexically valid fixtures fail typed decoding.
fn rejects<T: SegmentPayload>(wires: &[&[u8]]) {
    for &wire in wires {
        assert!(segment(wire).decode_as::<T>().is_err(), "accepted {wire:?}");
    }
}

/// A request may specify an end date without a start date.
#[test]
fn status_request() {
    let mut request = Hkpro4 {
        until: Some(date(2024, 2, 29)),
        max_entries: Some(25),
        ..Default::default()
    };
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(3, None, &request)
        .expect("valid request");
    assert_eq!(out, b"HKPRO:3:4++20240229+25'");
    request.max_entries = Some(10000);
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(4, None, &request)
            .is_err()
    );
    assert_eq!(out, b"HKPRO:3:4++20240229+25'");
    rejects::<Hkpro4>(&[
        b"HKPRO:3:3'",
        b"HKPRO:3:4:2'",
        b"HKPRO:3:4+20230229'",
        b"HKPRO:3:4+++0'",
        b"HKPRO:3:4++++ cursor'",
        b"HKPRO:3:4++++123456789012345678901234567890123456'",
    ]);
}

/// The historical order, not the current request reference, scopes the feedback.
#[test]
fn historical_status() {
    let raw = segment(b"HIPRO:3:4:2+4711:3+5+20020210+113025+9210:3,1:OK'");
    let mut report = raw.decode_as::<Hipro4>().expect("order status");
    assert_eq!(report.original.message_number, 3);
    assert_eq!(report.order, Some(5));
    assert_eq!(report.feedback.element.as_deref(), Some("3,1"));

    assert!(
        MessageWriter::new(&mut Vec::new())
            .write_payload(3, None, &report)
            .is_err()
    );
    report.order = None;
    let mut out = b"prefix".to_vec();
    let mut writer = MessageWriter::new(&mut out);
    assert!(writer.write_payload(3, Some(2), &report).is_err());
    report.feedback.element = None;
    writer
        .write_payload(3, Some(2), &report)
        .expect("whole-message status");
    assert_eq!(out, b"prefixHIPRO:3:4:2+4711:3++20020210+113025+9210::OK'");
    report.time = time(11, 30, 25, 1);
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(3, Some(2), &report)
            .is_err()
    );

    rejects::<Hipro4>(&[
        b"HIPRO:3:4+4711:3+5+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3+0+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3+1000+20020210+113025+0020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113060+0020::OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020:1:OK'",
        b"HIPRO:3:4:2+4711:3++20020210+113025+0020::OK+0020::OK'",
    ]);
}

/// Status parameters use three separate groups; the life indicator has no body.
#[test]
fn strict_body_shapes() {
    segment(b"HIPROS:3:4:1+12+3+4'")
        .decode_as::<Hipros4>()
        .expect("three parameter groups");
    rejects::<Hipros4>(&[
        b"HIPROS:3:4+12+3+4'",
        b"HIPROS:3:4:1+12:3:4'",
        b"HIPROS:3:4:1+12+3+4+0'",
    ]);
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(3, None, &Hklif1)
        .expect("life indicator");
    assert_eq!(out, b"HKLIF:3:1'");
    rejects::<Hklif1>(&[b"HKLIF:3:2'", b"HKLIF:3:1:2'", b"HKLIF:3:1+'"]);
}
