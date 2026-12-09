//! Independent HIKIF wire fixtures from FinTS Messages C.2.2 and dictionary D.

use finster::{
    business::{
        encode,
        kif::{
            Hikif4, Hikif5, Hikif6, Hikif7,
            codes::{Authority, Delivery, Frequency, InterestMethod, Reinvestment, Role},
        },
    },
    parse_message,
    segments::SegmentPayload,
    serde::ser::to_body,
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Builds literal fields by one-based wire position, counting the header as one.
/// Repeated authorizations occupy consecutive positions, not one nested group.
fn fixture(version: u16, kind: u8, fields: &[(usize, &str)]) -> Vec<u8> {
    let mut groups = vec![
        format!("HIKIF:8:{version}:3"),
        "DE89370400440532013000:COBADEFFXXX".into(),
        kind.to_string(),
        "A?+B?:C??D?'E?@F".into(),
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

/// Checks both semantic decoding and the complete canonical wire representation.
macro_rules! check {
    ($ty:ty, $kind:expr, $fields:expr, $purpose:expr $(,)?) => {{
        let wire = fixture(<$ty>::VERSION, $kind, $fields);
        let body = segment(&wire)
            .decode_as::<$ty>()
            .expect("valid account information");
        assert_eq!(body.contract.account_type, $kind);
        assert_eq!(body.contract.holder, "A+B:C?D'E@F");
        assert_eq!(body.contract.purpose.as_deref(), $purpose);
        let legacy = encode(&body, 8, Some(3)).expect("encode response");
        assert_eq!(legacy, wire);
        assert_eq!(
            segment(&wire)
                .decode_serde_as::<$ty>()
                .expect("Serde response"),
            body
        );
        let header = format!("HIKIF:8:{}:3", <$ty>::VERSION);
        assert_eq!(
            to_body(&body).expect("Serde body"),
            legacy[header.len()..legacy.len() - 1]
        );
        let mut serialized = Vec::new();
        MessageWriter::new(&mut serialized)
            .write_payload(8, Some(3), &body)
            .expect("Serde response framing");
        assert_eq!(serialized, legacy);
        body
    }};
}

/// Rejects a well-framed segment at the typed boundary.
fn reject<T: SegmentPayload + serde::de::DeserializeOwned>(wire: &[u8]) {
    assert!(
        segment(wire).decode_serde_as::<T>().is_err(),
        "Serde accepted {}",
        String::from_utf8_lossy(wire)
    );
    assert!(
        segment(wire).decode_as::<T>().is_err(),
        "accepted {}",
        String::from_utf8_lossy(wire)
    );
}

/// Version four has three independent rates, a credit line, and nine fixed slots.
#[test]
fn legacy_rates_and_fixed_authorizations() {
    check!(Hikif4, 1, &[(26, "")], None);
    reject::<Hikif4>(&fixture(4, 1, &[(25, "")]));
    let report = check!(
        Hikif4,
        99,
        &[
            (9, "4,5"),
            (10, "1,25"),
            (11, "8,"),
            (12, "500,:EUR"),
            (13, "DE89370400440532013000:COBADEFFXXX"),
            (14, "Ben::Weg 7:12345:Berlin"),
            (15, "0"),
            (16, "6"),
            (18, "Ann::2:1:75,:EUR:B"),
            (19, "Ben"),
            (27, "Loan"),
            (31, "1000,:EUR"),
        ],
        Some("Loan"),
    );
    let body = report.contract;
    assert_eq!(body.delivery, Some(Delivery::NoStatement));
    assert_eq!(body.frequency, Some(Frequency::Annual));
    let signer = body.signatories[0].as_ref().expect("Ann");
    assert_eq!(
        (signer.role, signer.authority),
        (Some(Role::Agent), Some(Authority::Sole))
    );
}

/// Terminal repeats do not need padding; a following scalar starts after slot nine.
#[test]
fn authorization_boundaries() {
    macro_rules! verify {
        ($ty:ty) => {{
            let version = <$ty>::VERSION;
            check!($ty, 1, &[], None);
            check!($ty, 1, &[(17, "First"), (18, "Second")], None);
            check!(
                $ty,
                1,
                &[(17, "First"), (26, "Rent?+bills"), (27, "20240229:235959")],
                Some("Rent+bills"),
            );
            let fields = (17..=25).map(|i| (i, "Signer")).collect::<Vec<_>>();
            check!($ty, 1, &fields, None);
            let mut too_many = fields;
            too_many.push((26, "Tenth::2:1"));
            reject::<$ty>(&fixture(version, 1, &too_many));
            let mut edited = check!($ty, 1, &[(17, "First"), (26, "Bills")], Some("Bills"));
            edited.contract.purpose = None;
            assert_eq!(
                encode(&edited, 8, Some(3)).expect("remove purpose"),
                fixture(version, 1, &[(17, "First")])
            );
        }};
    }
    verify!(Hikif5);
    verify!(Hikif6);
    verify!(Hikif7);
}

/// Later rate lists contain flattened records; a scalar rate is used in version five.
#[test]
fn rate_layout_changes() {
    let report = check!(
        Hikif5,
        20,
        &[
            (5, "Holder 2"),
            (6, "Product"),
            (7, "EUR"),
            (8, "20240229"),
            (9, "3::EUR::4,5:::250,::::1,"),
            (10, "1,75"),
            (11, "1:500,:EUR:4,"),
            (29, "100,:EUR:20240101:20241231:1,75:A:2"),
        ],
        None,
    );
    let deposit = report.contract.term_deposit.expect("term deposit");
    assert_eq!(
        (deposit.interest_method, deposit.reinvestment),
        (
            Some(InterestMethod::Thirty360),
            Some(Reinvestment::ExtendTerm)
        )
    );
    let bonus_rates = "1:1:0,:EUR:1,5:2:3:500,:EUR:2,";
    check!(
        Hikif6,
        10,
        &[
            (9, "2:100,:EUR:5,:3,:2,"),
            (10, bonus_rates),
            (11, "1:500,:EUR:4,"),
            (28, "20240101::25,:EUR"),
        ],
        None,
    );
    reject::<Hikif6>(&fixture(6, 1, &[(11, "1:500,:EUR")]));
    reject::<Hikif5>(&fixture(5, 10, &[(10, bonus_rates)]));
    reject::<Hikif6>(&fixture(6, 10, &[(10, "3:1:0,:EUR:1,5")]));
    let info = "x".repeat(2049);
    reject::<Hikif5>(&fixture(5, 1, &[(16, &info)]));
    check!(Hikif6, 1, &[(16, &info)], None);
}

/// Fee groups repeat at segment level and contain repeated amount-or-count fees.
#[test]
fn fees_and_savings_extensions() {
    let savings = "20240101:::::::::::::Early:10,:EUR";
    check!(
        Hikif7,
        19,
        &[
            (28, savings),
            (31, "Service:Letter:2,:EUR::Call:::3"),
            (32, "Other:Visit:::1"),
        ],
        None,
    );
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
    for (field, valid, invalid, group) in [
        (28, 19, 20, "20240101"),
        (29, 29, 30, "100,:EUR"),
        (30, 49, 50, "100,:EUR"),
    ] {
        let mut body = check!(Hikif7, valid, &[(field, group)], None);
        body.contract.account_type = invalid;
        assert!(encode(&body, 8, Some(3)).is_err());
        assert!(to_body(&body).is_err());
        reject::<Hikif7>(&fixture(7, invalid, &[(field, group)]));
    }
}

/// Binary text, malformed nested groups, and incorrect response headers are rejected.
#[test]
fn invalid_fields_and_headers() {
    for (field, value) in [
        (4, "@3@Ann"),
        (4, "A:B"),
        (14, "5"),
        (15, "0"),
        (17, "Ann::2:1:15,"),
        (17, "Ann::@1@2"),
        (27, "20240229:256100"),
    ] {
        reject::<Hikif6>(&fixture(6, 1, &[(field, value)]));
    }
    for header in ["HKKIF:8:6:3", "HIKIF:8:8:3", "HIKIF:8:6"] {
        reject::<Hikif6>(&fixture(6, 1, &[(1, header)]));
    }
    let mut body = check!(Hikif5, 1, &[], None);
    for (number, reference) in [(0, Some(3)), (8, None), (8, Some(1000))] {
        assert!(encode(&body, number, reference).is_err());
        assert!(
            MessageWriter::new(&mut Vec::new())
                .write_payload(number, reference, &body)
                .is_err()
        );
    }
    let seg = segment(&fixture(5, 1, &[]));
    assert!(seg.decode_as::<Hikif5>().is_ok());
    assert!(seg.decode_as::<Hikif4>().is_err());
    body.contract.purpose = Some("A+B".into());
    assert_eq!(
        encode(&body, 9, Some(4)).expect("edit response"),
        fixture(5, 1, &[(1, "HIKIF:9:5:4"), (26, "A?+B")])
    );
}
