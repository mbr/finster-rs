//! Checks institution and domestic account groups in their enclosing segments.

use finster::{
    business::sal::Hksal6,
    field::{BankId, NationalAccount},
    parse_message,
    schema::layouts::Hkfrd2,
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses one account fixture with its binary framing intact.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("wire syntax")
        .try_into()
        .expect("one segment");
    segment
}

/// The shared bank shape preserves country digits and does not impose a BLZ profile.
#[test]
fn bank_group_in_institution_request() {
    for body in [b"+028:00?+\xe4".as_slice(), b"+280"] {
        let wire = [b"HKFRD:1:2", body, b"'"].concat();
        let segment = parsed(&wire);
        let request = segment.decode_as::<Hkfrd2>().expect("institution request");
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .write_payload(1, None, &request)
            .expect("write institution request");
        assert_eq!(bytes, wire);
        let bank = (request.kreditinstitutskennung.expect("present bank"),);
        assert_eq!(to_body(&bank).expect("bank group"), body);
        assert_eq!(from_body::<(BankId,)>(&segment), Ok(bank));
    }
}

/// Checks flattening, interior omissions, and shortened tails in a balance enquiry.
#[test]
fn national_group_in_balance_enquiry() {
    for body in [b"+001::280:00123456+N".as_slice(), b"+00?:1:0?+2:028+J"] {
        let wire = [b"HKSAL:1:6", body, b"'"].concat();
        let segment = parsed(&wire);
        let enquiry = segment.decode_as::<Hksal6>().expect("balance enquiry");
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .write_payload(1, None, &enquiry)
            .expect("write balance enquiry");
        assert_eq!(bytes, wire);
        let fields = (enquiry.account, enquiry.all_accounts);
        assert_eq!(to_body(&fields).expect("account group"), body);
        assert_eq!(from_body::<(NationalAccount, bool)>(&segment), Ok(fields));
    }
}

/// Rejects missing components, invalid country, framing, excess slots and width.
#[test]
fn malformed_groups() {
    for body in [
        b"+:A".as_slice(),
        b"+28X",
        b"+028:A:B",
        b"+028:@1@A",
        b"+028:1234567890123456789012345678901",
    ] {
        let segment = parsed(&[b"HKFRD:1:2", body, b"'"].concat());
        assert!(from_body::<(BankId,)>(&segment).is_err());
        assert!(segment.decode_as::<Hkfrd2>().is_err());
    }
    for body in [
        b"+::280:00123456+N".as_slice(),
        b"+001::+J",
        b"+001:@1@X:028+N",
        b"+001::028::X+J",
        b"+001:1234567890123456789012345678901:028+N",
    ] {
        let segment = parsed(&[b"HKSAL:1:6", body, b"'"].concat());
        assert!(from_body::<(NationalAccount, bool)>(&segment).is_err());
        assert!(segment.decode_as::<Hksal6>().is_err());
    }
}

/// Rejects invalid public strings instead of silently padding or trimming them.
#[test]
fn outbound_text_bounds() {
    let bank = BankId {
        country: "028".parse().expect("country"),
        code: Some("é".repeat(30)),
    };
    let account = NationalAccount {
        number: "0001".into(),
        subaccount: None,
        bank,
    };
    assert!(to_body(&(&account,)).is_ok());
    for bad in [
        "".to_owned(),
        " leading".into(),
        "x\n".into(),
        "é".repeat(31),
    ] {
        let mut invalid = account.clone();
        invalid.bank.code = Some(bad.clone());
        assert!(to_body(&(&invalid.bank,)).is_err());
        assert!(to_body(&(invalid,)).is_err());
        let mut invalid = account.clone();
        invalid.number = bad.clone();
        assert!(to_body(&(invalid,)).is_err());
        let mut invalid = account.clone();
        invalid.subaccount = Some(bad);
        assert!(to_body(&(invalid,)).is_err());
    }
}
