//! Balance inquiry fixtures from FinTS Messages C.2.1.2 and Formals H.2.2.

use finster::{
    business::sal::{Account, BalanceAccount, Sal},
    field::{BankId, CountryCode, Decimal, NationalAccount},
    parse_message,
    wire::{ParsedSegment, serialize_segments},
};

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
fn check_fixture(bytes: &[u8]) -> Sal {
    let segment = parse_one(bytes);
    let sal = Sal::decode(&segment).expect("valid SAL body");
    let encoded = sal
        .encode(segment.seg_num(), segment.reference())
        .expect("valid SAL encoding");
    assert_eq!(serialize_segments(&[encoded]), bytes);
    sal
}

/// Covers domestic, international and combined account groups and pagination.
#[test]
fn request_layouts() {
    for (fixture, expected) in [
        (
            b"HKSAL:3:6+1234567::280:10020030+N'".as_slice(),
            (6, false, None, None),
        ),
        (
            b"HKSAL:3:7+DE89370400440532013000:COBADEFFXXX+J++page?+2'",
            (7, true, None, Some("page+2")),
        ),
        (
            b"HKSAL:3:8+DE89370400440532013000:COBADEFFXXX:532013000:01:280:37040044+N+9999+next'",
            (8, false, Some(9999), Some("next")),
        ),
    ] {
        let Sal::Request {
            account,
            all_accounts,
            max_entries,
            continuation,
            ..
        } = check_fixture(fixture)
        else {
            panic!("expected a request")
        };
        assert_eq!(
            (
                account.version(),
                all_accounts,
                max_entries,
                continuation.as_deref()
            ),
            expected
        );
    }
}

/// Builds a modern request using only domestic identifiers and a free-form token.
#[test]
fn constructs_domestic_kti_request() {
    let request = Sal::Request {
        account: BalanceAccount::V7(Account::National(NationalAccount {
            number: "0123".into(),
            subaccount: None,
            bank: BankId {
                country: CountryCode::GERMANY,
                code: Some("10020030".into()),
            },
        })),
        all_accounts: false,
        max_entries: None,
        continuation: Some("next+page".into()),
    };
    let raw = request.encode(3, None).expect("domestic KTI");
    assert_eq!(
        serialize_segments(&[raw]),
        b"HKSAL:3:7+::0123::280:10020030+N++next?+page'"
    );
}

/// Covers the published example, a sparse credit card and the new final amount.
#[test]
fn response_layouts() {
    for (fixture, expected) in [
        (DOMESTIC_RESPONSE, (6, (1000, 0), Some((500, 0)), None)),
        (b"HISAL:5:7:3+DE89370400440532013000:COBADEFFXXX+Kreditkarte+CHF+D:45,67:CHF:20240229+++++++20240315'".as_slice(), (7, (4567, 2), None, None)),
        (GARNISHABLE_RESPONSE, (8, (800, 0), None, Some((1234, 2)))),
    ] {
        let Sal::Response { data } = check_fixture(fixture) else { panic!("expected a response") };
        let version = data.account.version();
        let parts = |v: Decimal| (v.coefficient(), v.scale());
        assert_eq!((version, parts(data.booked.amount.value), data.pending.as_ref().map(|b| parts(b.amount.value)), data.attachable.as_ref().map(|a| parts(a.value))), expected);
    }
}

/// Only the version eight BPD carries the entry-count permission.
#[test]
fn parameter_layouts() {
    for (fixture, expected) in [
        (b"HISALS:13:6:5+1+2+1'".as_slice(), (6, 1, 2, 1, None)),
        (b"HISALS:14:7:5+999+3+4'", (7, 999, 3, 4, None)),
        (b"HISALS:15:8:5+1+0+0+N'", (8, 1, 0, 0, Some(false))),
    ] {
        let Sal::Parameters {
            version,
            job,
            entry_count_allowed,
        } = check_fixture(fixture)
        else {
            panic!("expected bank parameters")
        };
        assert_eq!(
            (
                version,
                job.max_orders(),
                job.min_signatures(),
                job.security_class as u8,
                entry_count_allowed
            ),
            expected
        );
    }
}

/// Rejects malformed SAL data independently of wire framing and header parsing.
#[test]
fn rejects_invalid_layouts_and_values() {
    for fixture in [
        b"HKXYZ:3:6+1234567::280:10020030+N'".as_slice(),
        b"HKSAL:3:9+DE89370400440532013000:COBADEFFXXX+N'",
        b"HKSAL:3:6:2+1234567::280:10020030+N'",
        b"HISALS:13:6+1+2+1'",
        b"HKSAL:3:6+1234567::280:10020030'",
        b"HKSAL:3:6+1234567::280:10020030+Y'",
        b"HKSAL:3:6+1234567::280:10020030+@1@N'",
        b"HKSAL:3:6+1234567::280:10020030+N+0'",
        b"HKSAL:3:8+DE89370400440532013000:COBADEFFXXX+N+10000'",
        b"HKSAL:3:7+DE89370400440532013000+N'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+X:25,:EUR:20240501'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+C:1.25:EUR:20240501'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+CHF+C:25,:EUR:20240501'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+C:25,:EUR:20240501+++10,:EUR++5,:EUR'",
        b"HISAL:4:6:3+1234567::280:10020030+Giro+EUR+C:25,:EUR:20240501+++++5,:EUR'",
        b"HISAL:4:7:3+DE89370400440532013000:COBADEFFXXX+Giro+EUR+C:1,:EUR:20240501++++++++1,:EUR'",
        b"HISALS:13:6:5+1+4+1'",
        b"HISALS:13:7:5+1+0+5'",
        b"HISALS:13:7:5+1+0+1+N'",
        b"HISALS:13:8:5+1+0+1'",
        b"HISALS:13:8:5+1+0+1+X'",
    ] {
        let segment = parse_one(fixture);
        assert!(
            Sal::decode(&segment).is_err(),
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
    let mut sal = check_fixture(DOMESTIC_RESPONSE);
    let Sal::Response { data, .. } = &mut sal else {
        panic!("expected a balance response")
    };
    assert_eq!(data.booked.amount.value.coefficient(), 1000);
    data.booked.amount.value = "37,25".parse().expect("valid amount");
    let encoded = sal.encode(7, Some(2)).expect("changed amount and header");
    assert_eq!(
        serialize_segments(&[encoded]),
        concat!(
            "HISAL:7:6:2+1234567::280:10020030+Giro Spezial+EUR+C:37,25:EUR:20020701",
            "+D:500,:EUR:20020701+5000,:EUR+7138,35:EUR+1476,98:EUR++20020501:121545'"
        )
        .as_bytes()
    );

    let Sal::Response { data, .. } = &mut sal else {
        unreachable!()
    };
    data.booked.amount.currency = "JPY".parse().expect("currency");
    assert!(sal.encode(4, Some(3)).is_err());
}
