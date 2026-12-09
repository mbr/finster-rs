//! Offline fixtures for negotiated settings, provider identities and paging.

use std::collections::HashSet;

use super::{
    cursor,
    provider::{RevocationScope, legacy_revocation, revocation},
    settings::ExemptionSettingsChange,
    settings_record,
};
use crate::{
    dialog::request::{ResponseCode, ResponseSegments},
    segments::{Segment, SegmentPayload, hi, hk},
    wire::{parse_message, writer::MessageWriter},
};

/// Decodes a concrete advertised version from a wire fixture.
fn fixture<S: SegmentPayload>(body: &[u8]) -> S {
    parse_message(body).expect("message")[0]
        .decode_as()
        .expect("fixture")
}

/// Encodes a fully populated job with a fixed request number.
fn encode<S: SegmentPayload>(body: S) -> Vec<u8> {
    let mut buffer = Vec::new();
    Segment::new(3, body)
        .write_to(&mut MessageWriter::new(&mut buffer))
        .expect("encodable request");
    buffer
}

#[test]
fn settings_change_applies_dependent_flags_before_encoding() {
    let p: hi::Hipkas2 = fixture(b"HIPKAS:5:2:4+1+1+1+N:J:J:N:N:N:J:N:N'");
    let mut changes = ExemptionSettingsChange {
        account_access: Some(true),
        days_without_sca: Some(30),
        ..Default::default()
    };
    assert_eq!(
        encode(changes.build(p, None).expect("allowed settings")),
        b"HKPKA:3:2++J+30'"
    );
    changes.low_value_limit = Some(20);
    assert!(changes.build(p, None).is_none());
    changes.low_value_limit = None;
    changes.days_without_sca = None;
    assert!(changes.build(p, None).is_none());
}

#[test]
fn revocation_echoes_the_listed_identity_and_never_widens_scope() {
    let entry = fixture(b"HIPVB:6:1:3+Third Party+eIDAS+2+technical'");
    let own = || {
        fixture::<hk::Hkpkb1>(b"HKPKB:3:1+DE89370400440532013000'")
            .kontoverbindung_international
            .expect("account")
    };
    assert!(legacy_revocation(&entry, own(), RevocationScope::Subscription, false).is_err());
    assert_eq!(
        encode(
            legacy_revocation(&entry, own(), RevocationScope::Registration, true)
                .expect("targeted revocation")
        ),
        b"HKPVL:3:1+DE89370400440532013000+Third Party+eIDAS+2+technical+N'"
    );
    let revised = fixture(b"HIPVB:6:2:3+Third Party+eIDAS+2+technical'");
    assert!(revocation(&revised, own(), RevocationScope::Subscription, false).is_err());
    assert!(revocation(&revised, own(), RevocationScope::Registration, true).is_err());
}

#[test]
fn wrong_version_or_truncated_response_is_not_a_complete_read() {
    let mut page = ResponseSegments {
        data: parse_message(b"HIPKB:4:2:3+J+30+A'").expect("settings"),
        codes: Vec::new(),
    };
    assert_eq!(
        settings_record::<hi::Hipkb2>(&page)
            .expect("settings")
            .anzahl_tage_ohne_sca,
        Some(30)
    );
    assert!(settings_record::<hi::Hipkb1>(&page).is_err());
    page.data.clear();
    assert!(cursor(&page, &mut HashSet::new()).is_err());
    page.codes
        .push(ResponseCode::new("3010".into(), "no entries".into()));
    assert!(
        cursor(&page, &mut HashSet::new())
            .expect("empty list")
            .is_none()
    );
    assert!(super::product_page(page, 2, &mut HashSet::new(), &mut Vec::new()).is_err());
}
