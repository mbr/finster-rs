//! Wire fixtures for account identifiers, contacts and signatory codes.

use finster::{
    field::business::{encode, kif::codes::Authority},
    parse_message,
    segments::hi::Hikif7,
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

/// Parses the framing of a single report.
fn segment(wire: &[u8]) -> ParsedSegment {
    let [seg] = parse_message(wire)
        .expect("valid framing")
        .try_into()
        .expect("one report");
    seg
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
    let report = segment(&input).decode_as::<Hikif7>().expect("valid report");
    assert_eq!(
        encode(&report, 8, Some(3)).expect("canonical contacts"),
        fixture(&groups)
    );
    assert!(report.contract.signatories[1].is_none());
    let third = report.contract.signatories[2]
        .as_ref()
        .expect("third signer");
    assert_eq!(third.authority, Some(Authority::RestrictedJoint));
}

/// Rejects incomplete nested KIKs and out-of-domain codes.
#[test]
fn rejects_malformed_contacts() {
    for (position, group) in [
        (2, &b""[..]),
        (2, b"DE123"),
        (2, b":BIC"),
        (2, b":::S:280:12345678"),
        (2, b"::01::280:"),
        (2, b"::012345678901::056"),
        (12, b"::012345678901::056:12345678"),
        (13, b"Name:::01001:City"),
        (13, b"Name::Street:01001:City:::::"),
        (13, b"Name::Street:01001:@4@City"),
        (14, b"5"),
        (15, b"0"),
        (15, b"7"),
        (17, b"Signer::0"),
        (17, b"Signer::4"),
        (17, b"Signer:::4"),
        (17, b"Signer:::::EUR"),
        (17, b"Signer::::1,"),
    ] {
        let seg = segment(&fixture(&[(position, group)]));
        assert!(seg.decode_as::<Hikif7>().is_err(), "accepted {group:?}");
    }
}
