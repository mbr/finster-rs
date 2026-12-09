//! Balance inquiry fixtures from FinTS Messages C.2.1.2 and Formals H.2.2.

use finster::{
    business::{
        Error, encode,
        sal::{Account, Hisal6, Hisal7, Hisal8, Hisals6, Hisals7, Hisals8, Hksal6, Hksal7, Hksal8},
    },
    dialog::{Dialog, DialogConfig, MessageBuilder},
    field::{BankId, CountryCode, Decimal, NationalAccount},
    parse_message,
    segments::{DecodeError, SegmentPayload},
    serde::{de::from_body, ser::to_body},
    wire::ParsedSegment,
};
use sec::Secret;
use serde::{Serialize, de::DeserializeOwned};

/// The published domestic balance response, with PDF line wrapping removed.
const DOMESTIC_RESPONSE: &[u8] = b"HISAL:4:6:3+1234567::280:10020030+Giro Spezial+EUR+C:1000,:EUR:20020701+D:500,:EUR:20020701+5000,:EUR+7138,35:EUR+1476,98:EUR++20020501:121545'";

/// A garnishable amount follows the empty maturity date in version eight.
const GARNISHABLE_RESPONSE: &[u8] = b"HISAL:5:8:3+::1234567::280:10020030+Giro+EUR+D:800,:EUR:20240531:091005++500,:EUR+0,:EUR++300,:EUR+20240530:182000++12,34:EUR'";

/// Parses exactly one well-framed segment without consulting its SAL schema.
fn parse_one(bytes: &[u8]) -> ParsedSegment {
    let [segment]: [_; 1] = parse_message(bytes)
        .expect("valid wire")
        .try_into()
        .expect("one segment");
    segment
}

/// Checks that encoding reproduces the literal fixture, including its holes.
fn check_fixture<T>(bytes: &[u8]) -> T
where
    T: SegmentPayload<DecodeError = Error>
        + DeserializeOwned
        + Serialize
        + PartialEq
        + std::fmt::Debug,
{
    let segment = parse_one(bytes);
    let sal = segment.decode_as::<T>().expect("valid SAL body");
    let encoded = encode(&sal, segment.seg_num(), segment.reference()).expect("valid SAL encoding");
    assert_eq!(encoded, bytes);
    assert_eq!(from_body::<T>(&segment).expect("Serde SAL body"), sal);
    let body_start = encoded.iter().position(|&b| b == b'+').expect("SAL body");
    assert_eq!(
        to_body(&sal).expect("Serde SAL encoding"),
        encoded[body_start..encoded.len() - 1]
    );
    sal
}

/// Covers domestic, international and combined account groups and pagination.
#[test]
fn request_layouts() {
    let national = check_fixture::<Hksal6>(b"HKSAL:3:6+1234567::280:10020030+N'");
    assert!(!national.all_accounts);
    assert_eq!(national.max_entries, None);
    assert_eq!(national.continuation, None);
    let international =
        check_fixture::<Hksal7>(b"HKSAL:3:7+DE89370400440532013000:COBADEFFXXX+J++page?+2'");
    assert!(international.all_accounts);
    assert_eq!(international.max_entries, None);
    assert_eq!(international.continuation.as_deref(), Some("page+2"));
    let both = check_fixture::<Hksal8>(
        b"HKSAL:3:8+DE89370400440532013000:COBADEFFXXX:532013000:01:280:37040044+N+9999+next'",
    );
    assert!(!both.all_accounts);
    assert_eq!(both.max_entries, Some(9999));
    assert_eq!(both.continuation.as_deref(), Some("next"));
}

/// Pushes enquiries for three accounts without constructing segment headers.
#[test]
fn pushes_three_balance_enquiries() {
    let enquiry = |number: &str| Hksal7 {
        account: Account::National(NationalAccount {
            number: number.into(),
            subaccount: None,
            bank: BankId {
                country: CountryCode::GERMANY,
                code: Some("10020030".into()),
            },
        }),
        all_accounts: false,
        max_entries: None,
        continuation: Some("next+page".into()),
    };
    let mut builder = MessageBuilder::new();
    let numbers = ["0123", "0124", "0125"]
        .map(|account| builder.push(enquiry(account)).expect("balance enquiry"));
    assert_eq!(numbers, [3, 4, 5]);
    let dialog = Dialog::new(DialogConfig {
        bank_code: "10020030".into(),
        user_id: "test".into(),
        pin: Secret::new("12345".into()),
        system_id: None,
    });
    let now = "2025-01-03T12:00:00+00:00[+00:00]"
        .parse()
        .expect("fixture date");
    let message = dialog
        .wrap(builder, &mut rand::rng(), &now)
        .expect("offline envelope");
    let expected = b"HKSAL:3:7+::0123::280:10020030+N++next?+page'\
                     HKSAL:4:7+::0124::280:10020030+N++next?+page'\
                     HKSAL:5:7+::0125::280:10020030+N++next?+page'";
    assert!(
        message
            .reveal()
            .as_bytes()
            .windows(expected.len())
            .any(|s| s == expected)
    );
}

/// Covers the published example, a sparse credit card and the new final amount.
#[test]
fn response_layouts() {
    let domestic = check_fixture::<Hisal6>(DOMESTIC_RESPONSE).report;
    let card = check_fixture::<Hisal7>(b"HISAL:5:7:3+DE89370400440532013000:COBADEFFXXX+Kreditkarte+CHF+D:45,67:CHF:20240229+++++++20240315'").report;
    let garnishable = check_fixture::<Hisal8>(GARNISHABLE_RESPONSE);
    let parts = |v: Decimal| (v.coefficient(), v.scale());
    assert_eq!(parts(domestic.booked.amount.value), (1000, 0));
    assert_eq!(
        domestic.pending.map(|b| parts(b.amount.value)),
        Some((500, 0))
    );
    assert_eq!(parts(card.booked.amount.value), (4567, 2));
    assert_eq!(card.pending, None);
    assert_eq!(parts(garnishable.report.booked.amount.value), (800, 0));
    assert_eq!(garnishable.report.pending, None);
    assert_eq!(
        garnishable.attachable.map(|a| parts(a.value)),
        Some((1234, 2))
    );
}

/// Only the version eight BPD carries the entry-count permission.
#[test]
fn parameter_layouts() {
    let v6 = check_fixture::<Hisals6>(b"HISALS:13:6:5+1+2+1'");
    let v7 = check_fixture::<Hisals7>(b"HISALS:14:7:5+999+3+4'");
    let v8 = check_fixture::<Hisals8>(b"HISALS:15:8:5+1+0+0+N'");
    assert!(!v8.entry_count_allowed);
    for (job, expected) in [
        (v6.job, (1, 2, 1)),
        (v7.job, (999, 3, 4)),
        (v8.job, (1, 0, 0)),
    ] {
        assert_eq!(
            (
                job.max_orders(),
                job.min_signatures(),
                job.security_class as u8
            ),
            expected
        );
    }
}

/// Rejects malformed SAL data independently of wire framing and header parsing.
#[test]
fn rejects_invalid_layouts_and_values() {
    rejects::<Hksal6>(&[
        b"HKSAL:3:6:2+1234567::280:10020030+N'",
        b"HKSAL:3:6+1234567::280:10020030'",
        b"HKSAL:3:6+1234567::280:10020030+Y'",
        b"HKSAL:3:6+1234567::280:10020030+@1@N'",
        b"HKSAL:3:6+1234567::280:10020030+N+0'",
    ]);
    rejects::<Hksal8>(&[b"HKSAL:3:8+DE89370400440532013000:COBADEFFXXX+N+10000'"]);
    rejects::<Hksal7>(&[b"HKSAL:3:7+DE89370400440532013000+N'"]);
    rejects::<Hisal6>(&[
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+X:25,:EUR:20240501'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+C:1.25:EUR:20240501'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+CHF+C:25,:EUR:20240501'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+C:25,:EUR:20240501+++10,:EUR++5,:EUR'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+C:25,:EUR:20240501+++++5,:EUR'",
    ]);
    rejects::<Hisal7>(&[
        b"HISAL:4:7:3+DE89370400440532013000:COBADEFFXXX+Giro+EUR+C:1,:EUR:20240501++++++++1,:EUR'",
    ]);
    rejects::<Hisal8>(&[
        b"HISAL:4:8:3+DE89370400440532013000:COBADEFFXXX+Giro+EUR+C:1,:EUR:20240501++++++++1,:CHF'",
    ]);
    rejects::<Hisals6>(&[b"HISALS:13:6+1+2+1'", b"HISALS:13:6:5+1+4+1'"]);
    rejects::<Hisals7>(&[b"HISALS:13:7:5+1+0+5'", b"HISALS:13:7:5+1+0+1+N'"]);
    rejects::<Hisals8>(&[b"HISALS:13:8:5+1+0+1'", b"HISALS:13:8:5+1+0+1+X'"]);
}

/// Requires a payload validation error rather than a header mismatch.
fn rejects<T: SegmentPayload<DecodeError = Error> + DeserializeOwned>(fixtures: &[&[u8]]) {
    for fixture in fixtures {
        assert!(
            parse_one(fixture).decode_serde_as::<T>().is_err(),
            "Serde accepted {}",
            String::from_utf8_lossy(fixture)
        );
        assert!(
            matches!(
                parse_one(fixture).decode_as::<T>(),
                Err(DecodeError::Payload(_))
            ),
            "accepted {}",
            String::from_utf8_lossy(fixture)
        );
    }
}

/// Preserves leading fractional zeroes and rejects noncanonical wire values.
#[test]
fn exact_monetary_values() {
    for (wire, coefficient, scale) in [
        ("0,0000000000001", 1, 13),
        ("99999999999999,", 99_999_999_999_999, 0),
        ("0,", 0, 0),
    ] {
        let value: Decimal = wire.parse().expect("canonical magnitude");
        assert_eq!((value.coefficient(), value.scale()), (coefficient, scale));
        assert_eq!(value.to_string(), wire);
    }
    for invalid in [
        ",5",
        "1,20",
        "01,",
        "+1,",
        "-1,",
        "1",
        "1.5",
        "0,00000000000001",
    ] {
        assert!(invalid.parse::<Decimal>().is_err(), "accepted {invalid}");
    }
}

/// Checks the booked amount independently of the adjacent pending balance.
#[test]
fn edits_and_validates_the_booked_amount() {
    let mut data = check_fixture::<Hisal6>(DOMESTIC_RESPONSE);
    assert_eq!(data.report.booked.amount.value.coefficient(), 1000);
    data.report.booked.amount.value = "37,25".parse().expect("valid amount");
    let encoded = encode(&data, 7, Some(2)).expect("changed amount and header");
    assert_eq!(
        encoded,
        concat!(
            "HISAL:7:6:2+1234567::280:10020030+Giro Spezial+EUR+C:37,25:EUR:20020701",
            "+D:500,:EUR:20020701+5000,:EUR+7138,35:EUR+1476,98:EUR++20020501:121545'"
        )
        .as_bytes()
    );

    data.report.booked.amount.currency = "JPY".parse().expect("currency");
    assert!(encode(&data, 4, Some(3)).is_err());
    assert!(to_body(&data).is_err());
}
