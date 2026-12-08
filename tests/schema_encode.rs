//! Checks generated outbound layouts against literal FinTS wire bytes.

use finster::{
    parse_message,
    schema::{
        Body, Layout,
        layouts::{
            HkdvkV2, HkfrdV2, HkipeV1, HkspaV2, KontoverbindungInternationalV1, KontoverbindungV3,
            KreditinstitutskennungV1,
        },
    },
    wire::writer::MessageWriter,
};

/// Builds a transfer with interior omissions and a nested trailing optional field.
fn transfer(data: Vec<u8>) -> HkipeV1 {
    HkipeV1 {
        kontoverbindung_international: KontoverbindungInternationalV1 {
            iban: None,
            bic: None,
            konto_depotnummer: None,
            unterkontomerkmal: None,
            kreditinstitutskennung: Some(KreditinstitutskennungV1 {
                laenderkennzeichen: "028".into(),
                kreditinstitutscode: None,
            }),
        },
        summenfeld: None,
        sepa_descriptor: " \u{00e4}+@ ".into(),
        sepa_pain_message: data,
    }
}

/// Checks binary framing, text escaping, group spans and omitted trailing DEs.
#[test]
fn frames_generated_transfer() {
    for (data, frame) in [
        (&b""[..], &b"@0@"[..]),
        (&b"@+:'\x00\xff"[..], &b"@6@@+:'\x00\xff"[..]),
    ] {
        let encoded = Body::new(transfer(data.to_vec()))
            .encode(7, None)
            .expect("valid transfer");
        let expected = [&b"HKIPE:7:1+::::028:++\xe4?+?@+"[..], frame, b"'"].concat();
        assert_eq!(encoded, expected);
        let message = parse_message(&encoded).expect("generated wire");
        let decoded = Body::decode(&message[0])
            .expect("valid layout")
            .expect("registered");
        assert_eq!(
            decoded
                .get::<HkipeV1>()
                .expect("transfer layout")
                .sepa_pain_message,
            data
        );
    }
}

/// Checks the exact response reference and omission of optional tail positions.
#[test]
fn preserves_bank_reference() {
    let wire = b"HIEKA:4:3:2+1+20240229+@1@'+line\r\nline'";
    let message = parse_message(wire).expect("statement wire");
    let body = Body::decode(&message[0])
        .expect("valid layout")
        .expect("registered");
    assert_eq!(body.encode(4, Some(2)).expect("response"), wire);
    assert!(body.encode(4, Some(1000)).is_err());
    assert!(body.encode(4, None).is_err());
}

/// Interior repetitions reserve their full table width before a later field.
#[test]
fn pads_bounded_repetitions() {
    let body = Body::new(HkspaV2 {
        kontoverbindung: vec![KontoverbindungV3 {
            konto_depotnummer: "123".into(),
            unterkontomerkmal: None,
            kreditinstitutskennung: KreditinstitutskennungV1 {
                laenderkennzeichen: "280".into(),
                kreditinstitutscode: Some("10020030".into()),
            },
        }],
        maximale_anzahl_eintraege: Some(5),
        aufsetzpunkt: None,
    });
    let mut expected = b"HKSPA:7:2+123::280:10020030".to_vec();
    expected.extend_from_slice(&[b'+'; 998]);
    expected.extend_from_slice(b"+5'");
    assert_eq!(body.encode(7, None).expect("bounded accounts"), expected);
}

/// Rejection after several successful fields must not append a partial segment.
#[test]
fn validation_is_atomic() {
    let mut buffer = b"preceding message".to_vec();
    let mut writer = MessageWriter::new(&mut buffer);
    let mut layout = transfer(Vec::new());
    assert!(layout.encode(&mut writer, 0, None).is_err());
    assert!(layout.encode(&mut writer, 1, Some(1)).is_err());
    layout.sepa_descriptor = "\u{20ac}".into();
    assert!(layout.encode(&mut writer, 1, None).is_err());
    layout.kontoverbindung_international.kreditinstitutskennung = None;
    layout.sepa_descriptor = "valid".into();
    assert!(layout.encode(&mut writer, 1, None).is_err());
    assert_eq!(buffer, b"preceding message");
}

/// Exercises repetition limits and length bounds before wire escaping.
#[test]
fn rejects_unrepresentable_fields() {
    let years = HkfrdV2 {
        kreditinstitutskennung: None,
        konto_depotnummer: None,
        jahr_der_gueltigkeit: vec![2024; 10],
    };
    assert!(Body::new(years).encode(1, None).is_err());
    for limit in [0, 10000] {
        let rate = HkdvkV2 {
            fremdwaehrung: None,
            abrechnungswaehrung: "EUR".into(),
            maximale_anzahl_eintraege: Some(limit),
            aufsetzpunkt: None,
        };
        assert!(Body::new(rate).encode(1, None).is_err());
    }
}
