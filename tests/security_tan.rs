//! Independent wire examples for the two-step TAN layouts in PIN/TAN B.5.

use finster::{
    parse_message,
    security::{
        SecurityError,
        tan::{self, Account, Hktan, Process, Tan, Version},
    },
    wire::writer::MessageWriter,
};
use sec::Secret;

/// Parses a single fixture through the production lexer, retaining binary tags.
fn decoded(wire: &[u8]) -> Result<Tan, SecurityError> {
    let segments = parse_message(wire).expect("lexically valid fixture");
    tan::decode(&segments[0])
}

/// Creates synthetic sensitive text.
fn secret(s: &str) -> Secret<String> {
    Secret::new(s.to_owned())
}

/// Checks all process codes against independently specified request bodies.
#[test]
fn writes_request_processes_and_optional_positions() {
    let mut hash = Hktan::new(Version::V6, Process::Hash);
    hash.order_type = Some("HKCCS".into());
    hash.account = Some(Account {
        iban: Some(secret("IBAN")),
        bic: Some(secret("BIC")),
        ..Account::default()
    });
    hash.order_hash = Some(Secret::new(b"+\x00'".to_vec()));
    hash.further_tan = Some(false);
    hash.sms_account = Some(Account {
        account: Some(secret("123")),
        country: Some(secret("280")),
        bank: Some(secret("10020030")),
        ..Account::default()
    });
    hash.challenge_class = Some(7);
    hash.parameters = vec![Some(secret("P:1")), None, Some(secret("P3"))];
    hash.medium = Some(secret("Ger\u{e4}t"));
    let mut submit = Hktan::new(Version::V7, Process::Submit);
    submit.order_reference = Some(secret("ref"));
    submit.further_tan = Some(true);
    submit.cancel = Some(false);
    submit.reader_response = Some(tan::ReaderResponse {
        atc: secret("7"),
        data: [b"'", b"+", b"?", b"@"].map(|b| Secret::new(b.to_vec())),
    });
    let mut additional = Hktan::new(Version::V6, Process::Additional);
    additional.order_reference = Some(secret("r+"));
    let mut start = Hktan::new(Version::V7, Process::Start);
    start.order_type = Some("HKIDN".into());
    let mut poll = Hktan::new(Version::V7, Process::Status);
    poll.order_reference = Some(secret("ref"));
    poll.further_tan = Some(false);
    for (r, expected) in [
        (
            hash,
            b"HKTAN:4:6+1+HKCCS+IBAN:BIC+@3@+\x00'++N++::123::280:10020030+7+P?:1::P3+Ger\xe4t'"
                .as_slice(),
        ),
        (submit, b"HKTAN:4:7+2++++ref+J+N+++++7:@1@':@1@+:@1@?:@1@@'"),
        (additional, b"HKTAN:4:6+3++++r?+'"),
        (start, b"HKTAN:4:7+4+HKIDN'"),
        (poll, b"HKTAN:4:7+S++++ref+N'"),
    ] {
        let mut out = vec![];
        r.write_to(&mut MessageWriter::new(&mut out), 4)
            .expect("valid request");
        assert_eq!(out, expected);
        let Tan::Request(parsed) = decoded(expected).expect("request schema") else {
            panic!("wrong family")
        };
        assert_eq!(parsed.process, r.process);
        if r.process == Process::Hash {
            assert_eq!(parsed.parameters[2].as_ref().expect("third").reveal(), "P3");
            assert_eq!(parsed.order_hash.expect("order hash").reveal(), b"+\x00'");
        }
        if r.process == Process::Submit {
            assert_eq!(
                parsed.reader_response.expect("reader data").data[3].reveal(),
                b"@"
            );
        }
    }
}

/// Checks response layout, reference escaping, Latin-1 text and opaque HHD_UC.
#[test]
fn reads_response_processes_and_reencodes_bank_reference() {
    let challenge = b"HITAN:6:7:4+4++secret?+ref+Pr\xfcfen<br>?: Wert+@4@\x00'+:+20240229:235959+secret reader'";
    for (wire, process) in [
        (b"HITAN:6:6:4+1+@2@+:++challenge'".as_slice(), Process::Hash),
        (b"HITAN:6:6:4+2++OK'", Process::Submit),
        (b"HITAN:6:7:4+3++OK+more'", Process::Additional),
        (challenge, Process::Start),
        (b"HITAN:6:7:4+S++pending'", Process::Status),
    ] {
        let Tan::Response(r) = decoded(wire).expect("response schema") else {
            panic!("wrong family")
        };
        assert_eq!(r.process, process);
        if process == Process::Start {
            assert_eq!(
                r.challenge.as_ref().expect("challenge").reveal(),
                "Pr\u{fc}fen<br>: Wert"
            );
            assert_eq!(r.hhd_uc.as_ref().expect("HHD_UC").reveal(), b"\x00'+:");
            assert!(!format!("{r:?}").contains("secret"));
        }
        let mut out = vec![];
        r.write_to(&mut MessageWriter::new(&mut out), 6, Some(4))
            .expect("valid response");
        assert_eq!(out, wire);
    }
}

/// Requires a header reference only on the reply, independent of order reference.
#[test]
fn enforces_request_and_response_references() {
    for version in [6, 7] {
        let request = format!("HKTAN:4:{version}:2+4+HKIDN'");
        assert!(decoded(request.as_bytes()).is_err());

        for missing in ["", ":"] {
            let response = format!("HITAN:6:{version}{missing}+2++order-ref'");
            assert!(decoded(response.as_bytes()).is_err());
        }
        let response = format!("HITAN:6:{version}:4+2++order-ref'");
        let Tan::Response(reply) = decoded(response.as_bytes()).expect("referenced reply") else {
            panic!("expected HITAN");
        };
        let mut out = b"prefix".to_vec();
        assert!(
            reply
                .write_to(&mut MessageWriter::new(&mut out), 6, None)
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }
}

/// Rejects invalid versions, conditions, cardinalities, framing and field values.
#[test]
fn rejects_malformed_payloads() {
    for wire in [
        b"HKTAN:1:5+4'".as_slice(),
        b"HITAN:1:8+4++r+c'",
        b"HITANS:1:7+4'",
        b"HKTAN:1:6+S++++r+N'",
        b"HITAN:1:6:4+S++r'",
        b"HKTAN:1:7+9'",
        b"HKTAN:1:7:1+4'",
        b"HKTAN:1:7+1+++++N'",
        b"HKTAN:1:7+4+hkidn'",
        b"HKTAN:1:7+2'",
        b"HKTAN:1:7+2++++r'",
        b"HKTAN:1:7+S++++r+X'",
        b"HKTAN:1:7+4+++++N'",
        b"HKTAN:1:7+4++++++J'",
        b"HKTAN:1:7+1+HKCCS+IBAN+++N'",
        b"HKTAN:1:7+1+HKCCS+++r+N++++p'",
        b"HKTAN:1:7+1+HKCCS++++N+++01'",
        b"HKTAN:1:7+1+HKCCS++hash++N'",
        b"HKTAN:1:7+1+@5@HKCCS++++N'",
        b"HKTAN:1:7+1+HKCCS++@0@++N'",
        b"HKTAN:1:7+2++++r+N++++++1:@1@A:@1@B:@1@C:D'",
        b"HITAN:1:7:4+4++r'",
        b"HITAN:1:7:4+2+@2@xx+r'",
        b"HITAN:1:7:4+4+bad:shape+r+c'",
        b"HITAN:1:7:4+4++r:extra+c'",
        b"HITAN:1:7:4+4++r+@4@text'",
        b"HITAN:1:7:4+4++r+c+text'",
        b"HITAN:1:7:4+4++r+c++20230229:235959'",
        b"HITAN:1:7:4+4++r+c++20240229:246001'",
        b"HITAN:1:7:4+4++r+c+++medium+extra'",
    ] {
        assert!(decoded(wire).is_err(), "accepted fixture: {wire:?}");
    }
}

/// Checks the inclusive challenge and hash length limits on original wire bytes.
#[test]
fn enforces_challenge_and_order_hash_limits() {
    for len in [2048, 2049] {
        let mut wire = b"HITAN:6:7:4+4++r+".to_vec();
        wire.resize(wire.len() + len, 0xfc);
        wire.push(b'\'');
        assert_eq!(decoded(&wire).is_ok(), len == 2048);
    }
    for len in [256, 257] {
        let mut wire = format!("HKTAN:6:6+1+HKIDN++@{len}@").into_bytes();
        wire.resize(wire.len() + len, b'+');
        wire.extend_from_slice(b"++N'");
        assert_eq!(decoded(&wire).is_ok(), len == 256);
    }
}

/// Checks rollback for late validation failures without logging the rejected value.
#[test]
fn writer_failure_preserves_prefix_and_redacts_values() {
    let mut r = Hktan::new(Version::V7, Process::Submit);
    r.order_reference = Some(secret("private-reference"));
    r.further_tan = Some(false);
    r.medium = Some(secret(&"private".repeat(5)));
    let mut out = b"prefix".to_vec();
    let e = r
        .write_to(&mut MessageWriter::new(&mut out), 3)
        .expect_err("oversize medium");
    assert_eq!(out, b"prefix");
    assert!(!format!("{r:?} {e:?} {e}").contains("private"));
}
