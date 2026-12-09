//! Balance inquiry fixtures from FinTS Messages C.2.1.2 and Formals H.2.2.

use finster::{
    dialog::{Dialog, DialogConfig, MessageBuilder},
    field::{
        BankId, CountryCode, NationalAccount,
        business::{encode, sal::Account},
    },
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hisal6, Hisal7, Hisal8, Hisals7, Hisals8},
        hk::{Hksal6, Hksal7, Hksal8},
    },
    wire::ParsedSegment,
};
use sec::Secret;

/// The published domestic balance response, with PDF line wrapping removed.
const DOMESTIC_RESPONSE: &[u8] = b"HISAL:4:6:3+1234567::280:10020030+Giro Spezial+EUR+C:1000,:EUR:20020701+D:500,:EUR:20020701+5000,:EUR+7138,35:EUR+1476,98:EUR++20020501:121545'";

/// Parses exactly one well-framed segment without consulting its SAL schema.
fn parse_one(bytes: &[u8]) -> ParsedSegment {
    let [segment]: [_; 1] = parse_message(bytes)
        .expect("valid wire")
        .try_into()
        .expect("one segment");
    segment
}

/// Distinguishes the domestic account group from the combined account layout.
#[test]
fn request_accounts() {
    let domestic = parse_one(b"HKSAL:3:6+1234567::280:10020030+N'")
        .decode_as::<Hksal6>()
        .expect("domestic account");
    assert_eq!(domestic.account.number, "1234567");
    let combined =
        parse_one(b"HKSAL:3:8+DE89370400440532013000:COBADEFFXXX:532013000:01:280:37040044+N'")
            .decode_as::<Hksal8>()
            .expect("combined account");
    assert!(matches!(combined.account, Account::Both { .. }));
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

/// The card maturity date and the later attachable amount occupy distinct slots.
#[test]
fn response_layouts() {
    let card = parse_one(b"HISAL:5:7:3+DE89370400440532013000:COBADEFFXXX+Kreditkarte+CHF+D:45,67:CHF:20240229+++++++20240315'")
        .decode_as::<Hisal7>()
        .expect("card response");
    assert_eq!(card.report.due, Some(jiff::civil::date(2024, 3, 15)));
    let garnishable = parse_one(b"HISAL:5:8:3+::1234567::280:10020030+Giro+EUR+D:800,:EUR:20240531:091005++500,:EUR+0,:EUR++300,:EUR+20240530:182000++12,34:EUR'")
        .decode_as::<Hisal8>()
        .expect("garnishable response");
    assert_eq!(
        garnishable.attachable.expect("attachable amount").value,
        "12,34".parse().expect("amount")
    );
}

/// Only version eight requires the entry-count permission.
#[test]
fn parameter_layouts() {
    let params = parse_one(b"HISALS:15:8:5+1+0+0+N'")
        .decode_as::<Hisals8>()
        .expect("entry-count permission");
    assert!(!params.entry_count_allowed);
    rejects::<Hisals7>(&[b"HISALS:13:7:5+1+0+1+N'"]);
    rejects::<Hisals8>(&[b"HISALS:13:8:5+1+0+1'"]);
}

/// Enforces the reference policy for customer requests and bank responses.
#[test]
fn checks_business_references() {
    rejects::<Hisals8>(&[b"HISALS:1:8+1+2+1+J'"]);
    rejects::<Hksal7>(&[b"HKSAL:2:7:1+DE89370400440532013000:COBADEFFXXX+N'"]);
}

/// Enforces account completeness, entry limits, currencies and overdraft rules.
#[test]
fn rejects_invalid_layouts_and_values() {
    rejects::<Hksal6>(&[b"HKSAL:3:6+1234567::280:10020030+N+0'"]);
    rejects::<Hksal8>(&[b"HKSAL:3:8+DE89370400440532013000:COBADEFFXXX+N+10000'"]);
    rejects::<Hksal7>(&[b"HKSAL:3:7+DE89370400440532013000+N'"]);
    rejects::<Hisal6>(&[
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+X:25,:EUR:20240501'",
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
}

/// Requires a payload validation error rather than a header mismatch.
fn rejects<T: SegmentPayload>(fixtures: &[&[u8]]) {
    for fixture in fixtures {
        assert!(
            matches!(
                parse_one(fixture).decode_as::<T>(),
                Err(DecodeError::Payload(_))
            ),
            "expected invalid payload in {}",
            String::from_utf8_lossy(fixture)
        );
    }
}

/// Checks the booked amount independently of the adjacent pending balance.
#[test]
fn edits_and_validates_the_booked_amount() {
    let mut data = parse_one(DOMESTIC_RESPONSE)
        .decode_as::<Hisal6>()
        .expect("published example");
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
}
