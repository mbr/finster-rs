//! Differential fixtures for account identifiers, contacts and signatory codes.

use finster::{
    business::{
        encode,
        kif::{
            Hikif7,
            codes::{Authority, Delivery, Frequency, Role},
        },
    },
    parse_message,
    serde::{de::from_body, ser::to_body},
    wire::ParsedSegment,
};

/// Builds a report from literal wire groups indexed as in the segment table.
fn fixture(overrides: &[(usize, &[u8])]) -> Vec<u8> {
    let mut groups: Vec<&[u8]> = vec![b"HIKIF:8:7:3", b"::012345678901::056:", b"1", b"Holder"];
    for &(position, group) in overrides {
        groups.resize(groups.len().max(position), b"");
        groups[position - 1] = group;
    }
    let mut wire = groups.join(&b'+');
    wire.push(b'\'');
    wire
}

/// Parses the fixture without consulting either report codec.
fn segment(wire: &[u8]) -> ParsedSegment {
    let [seg] = parse_message(wire)
        .expect("valid framing")
        .try_into()
        .expect("one report");
    seg
}

/// Checks typed agreement and both writers against independent canonical bytes.
fn check(input: &[u8], canonical: &[u8]) -> Hikif7 {
    let seg = segment(input);
    let legacy = seg.decode_as::<Hikif7>().expect("valid legacy report");
    let report = from_body::<Hikif7>(&seg).expect("valid serde report");
    assert_eq!(report, legacy);
    assert_eq!(
        encode(&legacy, 8, Some(3)).expect("legacy encoding"),
        canonical
    );
    assert_eq!(
        to_body(&report).expect("serde encoding"),
        &canonical[b"HIKIF:8:7:3".len()..canonical.len() - 1]
    );
    report
}

/// Keeps the mandatory empty KIK component while shortening optional contact tails.
#[test]
fn contact_positions_and_dictionary_bounds() {
    let mut groups: [(usize, &[u8]); 6] = [
        (12, b"DE123:BIC"),
        (13, b"M\xfcller::Gro\xdfe Stra\xdfe:01001:K\xf6ln::::"),
        (14, b"0"),
        (15, b"6"),
        (17, b"Andr\xe9::1:0:1,23:EUR:"),
        (19, b"Zo\xeb?+B::3:3:::R1"),
    ];
    let input = fixture(&groups);
    groups[1].1 = b"M\xfcller::Gro\xdfe Stra\xdfe:01001:K\xf6ln";
    groups[4].1 = b"Andr\xe9::1:0:1,23:EUR";
    let report = check(&input, &fixture(&groups)).contract;
    let address = report.address.expect("contact");
    assert_eq!(
        (address.street.as_str(), address.city.as_str()),
        ("Große Straße", "Köln")
    );
    assert_eq!(
        (report.delivery, report.frequency),
        (Some(Delivery::NoStatement), Some(Frequency::Annual))
    );
    let first = report.signatories[0].as_ref().expect("first signer");
    assert_eq!(
        (first.role, first.authority),
        (Some(Role::Holder), Some(Authority::ReadOnly))
    );
    assert!(report.signatories[1].is_none());
    let third = report.signatories[2].as_ref().expect("third signer");
    assert_eq!(
        (third.name1.as_str(), third.role, third.authority),
        (
            "Zoë+B",
            Some(Role::Creditor),
            Some(Authority::RestrictedJoint)
        )
    );
    assert!(third.amount.is_none());
    let wire = fixture(&[(14, b"4"), (15, b"1")]);
    let report = check(&wire, &wire).contract;
    assert_eq!(
        (report.delivery, report.frequency),
        (Some(Delivery::Electronic), Some(Frequency::Daily))
    );
}

/// Neither decoder may pad an incomplete nested KIK or widen a code domain.
#[test]
fn malformed_contacts_fail_both_decoders() {
    for (position, group) in [
        (2, &b"::012345678901::056"[..]),
        (12, b"::012345678901::056:12345678"),
        (13, b"Name::Street:01001:City:::::"),
        (13, b"Name::Street:01001:@4@City"),
        (14, b"5"),
        (15, b"0"),
        (15, b"7"),
        (17, b"Signer::0"),
        (17, b"Signer::4"),
        (17, b"Signer:::4"),
        (17, b"Signer:::::EUR"),
    ] {
        let seg = segment(&fixture(&[(position, group)]));
        assert!(
            seg.decode_as::<Hikif7>().is_err(),
            "legacy accepted {group:?}"
        );
        assert!(
            from_body::<Hikif7>(&seg).is_err(),
            "serde accepted {group:?}"
        );
    }
}
