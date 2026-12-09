//! Literal Formals administrative segment fixtures, independent of the codec.

use finster::{
    administration::{
        NumberedPayload,
        misc::{
            Access, Hikim2, Hikom4, Hikoms4, Hkend1, Hkidn2, Hkkom4, Hksyn3, Hkvvb3, MiscError,
        },
    },
    field::{
        BankId,
        job::{JobParameters, SecurityClass},
    },
    parse_message,
    segments::{DecodeError, Segment, SegmentPayload},
    wire::writer::MessageWriter,
};
use serde::{Serialize, de::DeserializeOwned};

/// Domestic institution used in the Formals H.2 examples.
fn bank() -> BankId {
    BankId {
        country: "280".parse().expect("country"),
        code: Some("10020030".into()),
    }
}

/// Checks independent typed and byte expectations in both directions.
fn fixture<T>(body: T, number: u16, reference: Option<u16>, literal: &[u8])
where
    T: NumberedPayload<DecodeError = MiscError>
        + Serialize
        + DeserializeOwned
        + std::fmt::Debug
        + PartialEq,
{
    let mut bytes = Vec::new();
    body.encode(&mut MessageWriter::new(&mut bytes), number, reference)
        .expect("encode fixture");
    assert_eq!(bytes, literal);
    assert_eq!(decode::<T>(literal).expect("decode fixture"), body);
    let mut serde_bytes = Vec::new();
    MessageWriter::new(&mut serde_bytes)
        .write_payload(number, reference, &body)
        .expect("serde encode");
    assert_eq!(serde_bytes, bytes);
    let parsed = parse_message(literal).expect("fixture syntax");
    assert_eq!(
        parsed[0].decode_serde_as::<T>().expect("serde decode"),
        body
    );
}

/// Decodes the first segment without involving the typed writer.
fn decode<T: SegmentPayload>(bytes: &[u8]) -> Result<T, DecodeError<T::DecodeError>> {
    parse_message(bytes).expect("valid common syntax")[0].decode_as::<T>()
}

/// Checks the identification, processing preparation and synchronization tables.
#[test]
fn initialization_requests() {
    fixture(
        Hkidn2 {
            bank: bank(),
            customer: "12345".into(),
            system: "2".into(),
            system_required: true,
        },
        5,
        None,
        b"HKIDN:5:2+280:10020030+12345+2+1'",
    );
    fixture(
        Hkvvb3 {
            bpd: 999,
            upd: 0,
            language: 3,
            product: "Produkt+X".into(),
            version: "3.1".into(),
        },
        4,
        None,
        b"HKVVB:4:3+999+0+3+Produkt?+X+3.1'",
    );
    fixture(Hksyn3 { mode: 2 }, 5, None, b"HKSYN:5:3+2'");
}

/// Reuses a decoded request payload directly in a newly numbered segment.
#[test]
fn reencode_decoded_request() {
    let payload = decode::<Hkvvb3>(b"HKVVB:4:3+999+0+3+Produkt?+X+3.1'").expect("decode");
    let mut bytes = Vec::new();
    Segment::new(8, payload)
        .write_to(&mut MessageWriter::new(&mut bytes))
        .expect("write");
    assert_eq!(bytes, b"HKVVB:8:3+999+0+3+Produkt?+X+3.1'");
}

/// Checks Latin-1, escaped delimiters and the HIKIM padding exception.
#[test]
fn announcement_and_dialog_end() {
    fixture(
        Hikim2 {
            subject: "Gebühr".into(),
            text: "  Neu:\r\n5+2  ".into(),
        },
        10,
        None,
        b"HIKIM:10:2+Geb\xfchr+  Neu?:\r\n5?+2  '",
    );
    fixture(Hkend1 { id: "4711".into() }, 11, None, b"HKEND:11:1+4711'");
}

/// Exercises all I.5 communication segments, including the F group conditions.
#[test]
fn communication_access() {
    fixture(
        Hkkom4 {
            from: None,
            to: None,
            limit: None,
            continuation: None,
        },
        2,
        None,
        b"HKKOM:2:4'",
    );
    fixture(
        Hkkom4 {
            from: None,
            to: Some(bank()),
            limit: None,
            continuation: Some("weiter?".into()),
        },
        2,
        None,
        b"HKKOM:2:4++280:10020030++weiter??'",
    );
    fixture(
        Hikoms4 {
            job: JobParameters::new(1, 0, SecurityClass::NoService).expect("valid limits"),
        },
        11,
        Some(5),
        b"HIKOMS:11:4:5+1+0+0'",
    );
    fixture(
        Hikom4 {
            bank: bank(),
            language: 1,
            access: vec![
                Access::TOnline {
                    address: "12345678".into(),
                    suffix: "00".into(),
                },
                Access::Tcp {
                    address: "www.bankname.de".into(),
                    filter: "UUE".into(),
                    version: Some(1),
                },
                Access::Https("https://bank.de".into()),
            ],
        },
        3,
        Some(2),
        b"HIKOM:3:4:2+280:10020030+1+1:12345678:00+2:www.bankname.de::UUE:1+3:https?://bank.de'",
    );
}

/// Each malformed literal must fail in the typed codec, not the lexer.
fn rejects<T: SegmentPayload + DeserializeOwned>(fixtures: &[&[u8]]) {
    for literal in fixtures {
        let parsed = parse_message(literal).expect("fixture syntax");
        assert!(
            parsed[0].decode_serde_as::<T>().is_err(),
            "serde accepted {}",
            String::from_utf8_lossy(literal)
        );
        assert!(
            decode::<T>(literal).is_err(),
            "accepted {}",
            String::from_utf8_lossy(literal)
        );
    }
}

/// Rejects invalid identification, preparation and synchronization fields.
#[test]
fn invalid_initialization() {
    rejects::<Hkidn2>(&[
        b"HKIDN:3:2+280:123X1234+c+0+1'",
        b"HKIDN:3:2+280:12341234+c+0+2'",
        b"HKIDN:3:2+280:12341234+c+@1@0+1'",
    ]);
    rejects::<Hkvvb3>(&[
        b"HKVVB:4:3+01+0+0+p+v'",
        b"HKVVB:4:3+1+0+4+p+v'",
        b"HKVVB:4:3+1+0+0+p+123456'",
        b"HKVVB:4:2+1+0+0+p+v'",
    ]);
    rejects::<Hksyn3>(&[b"HKSYN:5:3+3'", b"HKSYN:5:3+1:2'", b"HKSYN:5:3+1+'"]);
}

/// Enforces the distinct `an` and `txt` profiles and permitted references.
#[test]
fn invalid_announcement_and_end() {
    rejects::<Hikim2>(&[
        b"HIKIM:1:2+bad\nsubject+text'",
        b"HIKIM:1:2+s+\x80'",
        b"HIKIM:1:2+s+@3@abc'",
        b"HIKIM:1:2+s'",
    ]);
    rejects::<Hkend1>(&[
        b"HKEND:1:1:2+4711'",
        b"HKEND:1:1+1234567890123456789012345678901'",
        b"HKEND:1:1+'",
    ]);
}

/// Rejects invalid range, service, cardinality and parameter combinations.
#[test]
fn invalid_communication() {
    rejects::<Hkkom4>(&[
        b"HKKOM:2:4+280:10020030+250:X'",
        b"HKKOM:2:4+280:10020030+280:00000000'",
        b"HKKOM:2:4+++0'",
        b"HKKOM:2:4+@0@'",
    ]);
    rejects::<Hikom4>(&[
        b"HIKOM:3:4:2+280:10020030+0+3:a'",
        b"HIKOM:3:4:2+280:10020030+1'",
        b"HIKOM:3:4:2+280:10020030+1+1:a'",
        b"HIKOM:3:4:2+280:10020030+1+2:a:suffix:UUE'",
        b"HIKOM:3:4:2+280:10020030+1+2:a::ZIP'",
        b"HIKOM:3:4:2+280:10020030+1+2:a::MIM+2:b::UUE'",
        b"HIKOM:3:4:2+280:10020030+1+3:a:@0@'",
        b"HIKOM:3:4:2+280:10020030+1+2:a::MIM:1000'",
        b"HIKOM:3:4:2+280:10020030+1+3:a::UUE'",
        b"HIKOM:3:4:2+280:10020030+1+3:a+3:b+3:c+3:d+3:e+3:f+3:g+3:h+3:i+3:j'",
    ]);
    rejects::<Hikoms4>(&[
        b"HIKOMS:11:4+1+0+0'",
        b"HIKOMS:11:4:5+1000+0+0'",
        b"HIKOMS:11:4:5+1+4+0'",
        b"HIKOMS:11:4:5+1+0+5'",
    ]);
}

/// Reads unshortened optional tails but emits the shortened form.
#[test]
fn optional_communication_tails() {
    let omitted = parse_message(b"HKKOM:2:4+:+:+12'").expect("empty bank slots");
    let legacy = omitted[0].decode_as::<Hkkom4>().expect("omitted bounds");
    assert_eq!(
        omitted[0]
            .decode_serde_as::<Hkkom4>()
            .expect("omitted bounds"),
        legacy
    );
    fixture(legacy, 2, None, b"HKKOM:2:4+++12'");
    let body = decode::<Hkkom4>(b"HKKOM:2:4+280:10020030++99+'").expect("optional tail");
    let request = parse_message(b"HKKOM:2:4+280:10020030++99+'").expect("request syntax");
    assert_eq!(
        request[0]
            .decode_serde_as::<Hkkom4>()
            .expect("explicit tail"),
        body
    );
    fixture(body, 2, None, b"HKKOM:2:4+280:10020030++99'");
    let body =
        decode::<Hikom4>(b"HIKOM:3:4:2+280:10020030+2+3:host:::'").expect("optional filter fields");
    let response =
        parse_message(b"HIKOM:3:4:2+280:10020030+2+3:host:::'").expect("response syntax");
    assert_eq!(
        response[0]
            .decode_serde_as::<Hikom4>()
            .expect("explicit tail"),
        body
    );
    fixture(body, 3, Some(2), b"HIKOM:3:4:2+280:10020030+2+3:host'");
}

/// Validation failures must not append a partial outbound segment.
#[test]
fn invalid_writes_are_atomic() {
    rejects_write(Hksyn3 { mode: 3 }, None);
    rejects_write(Hkend1 { id: " ".into() }, None);
    rejects_write(
        Hikim2 {
            subject: "s".into(),
            text: "x".repeat(2049),
        },
        None,
    );
    rejects_write(
        Hikom4 {
            bank: bank(),
            language: 1,
            access: vec![],
        },
        Some(1),
    );
}

/// Confirms a failed write preserves previously encoded bytes.
fn rejects_write(body: impl NumberedPayload + Serialize, reference: Option<u16>) {
    let mut out = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(1, reference, &body)
            .is_err()
    );
    assert_eq!(out, b"prefix");
    assert!(
        body.encode(&mut MessageWriter::new(&mut out), 1, reference)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
