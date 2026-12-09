//! Independent HIKIF wire fixtures from FinTS Messages C.2.2 and dictionary D.

use finster::{
    field::business::{encode, kif::codes::InterestMethod},
    parse_message,
    segments::{
        SegmentPayload,
        hi::{Hikif4, Hikif5, Hikif6, Hikif7},
    },
    wire::ParsedSegment,
};

/// Builds literal fields by one-based wire position, counting the header as one.
fn fixture(version: u16, kind: u8, fields: &[(usize, &str)]) -> Vec<u8> {
    let mut groups = vec![
        format!("HIKIF:8:{version}:3"),
        "DE89370400440532013000:COBADEFFXXX".into(),
        kind.to_string(),
        "Holder".into(),
    ];
    for &(number, value) in fields {
        groups.resize_with(groups.len().max(number), String::new);
        groups[number - 1] = value.into();
    }
    (groups.join("+") + "'").into_bytes()
}

/// Parses the framing without consulting the KIF layout.
fn segment(wire: &[u8]) -> ParsedSegment {
    let [seg] = parse_message(wire)
        .expect("valid framing")
        .try_into()
        .expect("one segment");
    seg
}

/// Rejects a well-framed segment at the typed boundary.
fn reject<T: SegmentPayload>(wire: &[u8]) {
    assert!(
        segment(wire).decode_as::<T>().is_err(),
        "accepted {}",
        String::from_utf8_lossy(wire)
    );
}

/// Version four requires nine authorization slots even at the end of the report.
#[test]
fn scalar_rates_and_fixed_authorizations() {
    let wire = fixture(
        4,
        1,
        &[
            (9, "4,5"),
            (10, "1,25"),
            (11, "8,"),
            (12, "500,:EUR"),
            (26, ""),
        ],
    );
    let report = segment(&wire).decode_as::<Hikif4>().expect("v4 report");
    assert_eq!(encode(&report, 8, Some(3)).expect("fixed slots"), wire);
    reject::<Hikif4>(&fixture(4, 1, &[(25, "")]));
}

/// Later versions shorten terminal authorizations but reserve nine slots before purpose.
#[test]
fn authorization_boundaries() {
    let wire = fixture(5, 1, &[(17, "First"), (26, "Bills")]);
    let mut report = segment(&wire).decode_as::<Hikif5>().expect("v5 report");
    assert_eq!(report.contract.purpose.take().as_deref(), Some("Bills"));
    assert_eq!(
        encode(&report, 8, Some(3)).expect("remove purpose"),
        fixture(5, 1, &[(17, "First")])
    );
    let mut fields = (17..=25).map(|i| (i, "Signer")).collect::<Vec<_>>();
    let full = segment(&fixture(5, 1, &fields))
        .decode_as::<Hikif5>()
        .expect("nine signers");
    assert!(full.contract.signatories[8].is_some());
    fields.push((26, "Tenth::2:1"));
    reject::<Hikif5>(&fixture(5, 1, &fields));
}

/// Version six replaces scalar credit interest with a list and widens information text.
#[test]
fn rate_layout_changes() {
    let wire = fixture(
        5,
        20,
        &[
            (9, "3::EUR::4,5:::250,::::1,"),
            (10, "1,75"),
            (11, "1:500,:EUR:4,"),
            (29, "100,:EUR:20240101:20241231:1,75:A:2"),
        ],
    );
    let report = segment(&wire).decode_as::<Hikif5>().expect("v5 rates");
    assert_eq!(encode(&report, 8, Some(3)).expect("v5 layout"), wire);
    assert_eq!(
        report
            .contract
            .term_deposit
            .expect("term deposit")
            .interest_method,
        Some(InterestMethod::Thirty360)
    );
    let bonus_rates = "1:1:0,:EUR:1,5:2:3:500,:EUR:2,";
    let info = "x".repeat(2049);
    let wire = fixture(6, 10, &[(10, bonus_rates), (16, &info)]);
    let report = segment(&wire).decode_as::<Hikif6>().expect("v6 rates");
    assert_eq!(encode(&report, 8, Some(3)).expect("v6 layout"), wire);
    reject::<Hikif6>(&fixture(6, 1, &[(11, "1:500,:EUR")]));
    reject::<Hikif5>(&fixture(5, 10, &[(10, bonus_rates)]));
    reject::<Hikif6>(&fixture(6, 10, &[(10, "3:1:0,:EUR:1,5")]));
    reject::<Hikif5>(&fixture(5, 1, &[(16, &info)]));
}

/// Fee groups repeat at segment level and contain repeated amount-or-count fees.
#[test]
fn fees_and_savings_extensions() {
    let savings = "20240101:::::::::::::Early:10,:EUR";
    let wire = fixture(
        7,
        19,
        &[
            (28, savings),
            (31, "Service:Letter:2,:EUR::Call:::3"),
            (32, "Other:Visit:::1"),
        ],
    );
    let report = segment(&wire).decode_as::<Hikif7>().expect("v7 fees");
    assert_eq!(report.fees.len(), 2);
    assert_eq!(encode(&report, 8, Some(3)).expect("fee groups"), wire);
    reject::<Hikif6>(&fixture(6, 19, &[(28, savings)]));
    reject::<Hikif6>(&fixture(6, 19, &[(31, "Other:Visit:::1")]));
    reject::<Hikif7>(&fixture(7, 19, &[(32, "Other:Visit:::1")]));
    for fee in [
        "Other",
        "Other:Call",
        "Other:Call:2,",
        "Other:Call:2,:EUR:3",
        "Other:Call::EUR:3",
    ] {
        reject::<Hikif7>(&fixture(7, 1, &[(31, fee)]));
    }
}

/// Account-specific information must agree with the reported classification.
#[test]
fn account_type_conditions() {
    let legacy = segment(&fixture(4, 99, &[(31, "1000,:EUR")]))
        .decode_as::<Hikif4>()
        .expect("v4 loan class");
    assert!(legacy.contract.loan.is_some());
    for (field, valid, invalid, group) in [
        (28, 19, 20, "20240101"),
        (29, 29, 30, "100,:EUR"),
        (30, 49, 50, "100,:EUR"),
    ] {
        let mut report = segment(&fixture(7, valid, &[(field, group)]))
            .decode_as::<Hikif7>()
            .expect("matching classification");
        report.contract.account_type = invalid;
        assert!(encode(&report, 8, Some(3)).is_err());
        reject::<Hikif7>(&fixture(7, invalid, &[(field, group)]));
    }
}
