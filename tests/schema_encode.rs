//! Checks generated outbound layouts against literal FinTS wire bytes.

use finster::{
    field::{Amount, BankId, NationalAccount},
    parse_message,
    schema::{
        Body, Layout,
        codes::{CustomerDecision, DirectDebitReturnReason, SepaCancellation},
        layouts::{
            HiipeV1, HkdswV1, HkdvkV2, HkfrdV2, HkipeV1, HkspaV2, HkwekV1,
            KontoverbindungInternationalV1, PositiverBetragV1,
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
            kreditinstitutskennung: Some(BankId {
                country: "028".parse().expect("country"),
                code: None,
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

/// Checks typed account identifiers and amount against an independent packet.
#[test]
fn transfer_with_amount_and_account() {
    let mut layout = transfer(vec![42]);
    layout.kontoverbindung_international.iban = Some("DE001".parse().expect("IBAN field"));
    layout.kontoverbindung_international.bic = Some("TESTDEBB".parse().expect("BIC field"));
    layout.summenfeld = Some(Amount {
        value: "0,001".parse().expect("decimal"),
        currency: "EUR".parse().expect("currency"),
    });
    let wire = b"HKIPE:7:1+DE001:TESTDEBB:::028:+0,001:EUR+\xe4?+?@+@1@*'";
    assert_eq!(Body::new(layout).encode(7, None).expect("transfer"), wire);
    let segments = parse_message(wire).expect("transfer packet");
    let body = Body::decode(&segments[0])
        .expect("valid")
        .expect("registered");
    let amount = body
        .get::<HkipeV1>()
        .expect("transfer layout")
        .summenfeld
        .expect("amount");
    assert_eq!((amount.value.coefficient(), amount.value.scale()), (1, 3));
}

/// Verifies closed dictionary codes and the positive-only amount use site.
#[test]
fn preserves_reviewed_domains() {
    let decision = HkwekV1 {
        ergebnis_kundeninteraktion: CustomerDecision::Rejected,
        bestaetigungstext: Some("Text".into()),
        bestaetigungscode: None,
        auftragsreferenz: None,
    };
    assert_eq!(
        Body::new(decision).encode(3, None).expect("decision"),
        b"HKWEK:3:1+2+Text'"
    );
    let mut objection = HkdswV1 {
        kontoverbindung_international_kunde: None,
        buchungszeitpunkt: None,
        betrag: Some(PositiverBetragV1 {
            wert: "1,".parse().expect("decimal"),
            waehrung: "EUR".parse().expect("currency"),
        }),
        kontoverbindung_international_zahlungsempfaenger: None,
        name_zahlungsempfaenger: None,
        code_zur_identifizierung_des_geschaefts: None,
        endezuendeidentifikation: None,
        mandatsreferenz: None,
        glaeubigerid: None,
        rueckgabegrund: Some(DirectDebitReturnReason::NoMandate),
        verwendungszweck_sepa: None,
        auftragsidentifikation: Some("ID".into()),
    };
    let mut buf = vec![];
    objection
        .encode(&mut MessageWriter::new(&mut buf), 3, None)
        .expect("objection");
    assert_eq!(buf, b"HKDSW:3:1+++1,:EUR+++++++MD01++ID'");
    objection.betrag.as_mut().expect("amount").wert = "0,".parse().expect("decimal");
    assert!(Body::new(objection).encode(3, None).is_err());
}

/// HIIPE permits deletion and recall, not every dictionary cancellation code.
#[test]
fn enforces_cancellation_subset_in_both_directions() {
    for (code, wire, accepted) in [
        (SepaCancellation::Recall, b"HIIPE:2:1:1+ID+4'", true),
        (SepaCancellation::Revocation, b"HIIPE:2:1:1+ID+2'", false),
    ] {
        let response = HiipeV1 {
            auftragsidentifikation: "ID".into(),
            sepaccode: Some(code),
        };
        let bytes = Body::new(response).encode(2, Some(1));
        let message = parse_message(wire).expect("packet");
        let decoded = Body::decode(&message[0]);
        if accepted {
            assert_eq!(bytes.expect("permitted method"), wire);
            let body = decoded.expect("valid method").expect("registered layout");
            assert_eq!(
                body.get::<HiipeV1>().expect("response").sepaccode,
                Some(code)
            );
        } else {
            assert!(bytes.is_err() && decoded.is_err());
        }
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
        kontoverbindung: vec![NationalAccount {
            number: "123".into(),
            subaccount: None,
            bank: BankId {
                country: "280".parse().expect("country"),
                code: Some("10020030".into()),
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
            abrechnungswaehrung: "EUR".parse().expect("currency"),
            maximale_anzahl_eintraege: Some(limit),
            aufsetzpunkt: None,
        };
        assert!(Body::new(rate).encode(1, None).is_err());
    }
}
