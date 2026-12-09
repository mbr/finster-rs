//! Checks generated outbound layouts against literal FinTS wire bytes.

mod schema_support;

use finster::{
    field::{Amount, BankId, NationalAccount},
    parse_message,
    schema::{
        codes::{CustomerDecision, DirectDebitReturnReason, SepaCancellation},
        layouts::{
            Hieka3, Hiipe1, Hkdsw1, Hkdvk2, Hkfrd2, Hkipe1, Hkspa2, Hkwek1,
            KontoverbindungInternationalV1, PositiverBetragV1,
        },
    },
    segments::Segment,
    wire::writer::MessageWriter,
};
use schema_support::{decode, encoded};

/// Builds a transfer with interior omissions and a nested trailing optional field.
fn transfer(data: Vec<u8>) -> Hkipe1 {
    Hkipe1 {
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
        let mut encoded = Vec::new();
        Segment::new(7, transfer(data.to_vec()))
            .write_to(&mut MessageWriter::new(&mut encoded))
            .expect("valid transfer");
        let expected = [&b"HKIPE:7:1+::::028:++\xe4?+?@+"[..], frame, b"'"].concat();
        assert_eq!(encoded, expected);
        let message = parse_message(&encoded).expect("generated wire");
        assert!(message[0].decode_as::<Hiipe1>().is_err());
        let payload = message[0].decode_as::<Hkipe1>().expect("transfer layout");
        assert_eq!(payload.sepa_pain_message, data);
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
    assert_eq!(encoded!(layout, 7, None).expect("transfer"), wire);
    let amount = decode::<Hkipe1>(wire)
        .expect("transfer layout")
        .summenfeld
        .expect("amount");
    assert_eq!((amount.value.coefficient(), amount.value.scale()), (1, 3));
}

/// Verifies closed dictionary codes and the positive-only amount use site.
#[test]
fn preserves_reviewed_domains() {
    let decision = Hkwek1 {
        ergebnis_kundeninteraktion: CustomerDecision::Rejected,
        bestaetigungstext: Some("Text".into()),
        bestaetigungscode: None,
        auftragsreferenz: None,
    };
    assert_eq!(
        encoded!(decision, 3, None).expect("decision"),
        b"HKWEK:3:1+2+Text'"
    );
    let mut objection = Hkdsw1 {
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
    assert!(encoded!(objection, 3, None).is_err());
}

/// HIIPE permits deletion and recall, not every dictionary cancellation code.
#[test]
fn enforces_cancellation_subset_in_both_directions() {
    for (code, wire, accepted) in [
        (SepaCancellation::Recall, b"HIIPE:2:1:1+ID+4'", true),
        (SepaCancellation::Revocation, b"HIIPE:2:1:1+ID+2'", false),
    ] {
        let response = Hiipe1 {
            auftragsidentifikation: "ID".into(),
            sepaccode: Some(code),
        };
        let bytes = encoded!(response, 2, Some(1));
        let decoded = decode::<Hiipe1>(wire);
        if accepted {
            assert_eq!(bytes.expect("permitted method"), wire);
            let body = decoded.expect("valid method");
            assert_eq!(body.sepaccode, Some(code));
        } else {
            assert!(bytes.is_err() && decoded.is_err());
        }
    }
}

/// Checks the exact response reference and omission of optional tail positions.
#[test]
fn preserves_bank_reference() {
    let wire = b"HIEKA:4:3:2+1+20240229+@1@'+line\r\nline'";
    let body = decode::<Hieka3>(wire).expect("statement layout");
    assert_eq!(encoded!(body, 4, Some(2)).expect("response"), wire);
    assert!(encoded!(body, 4, Some(1000)).is_err());
    assert!(encoded!(body, 4, None).is_err());
}

/// Interior repetitions reserve their full table width before a later field.
#[test]
fn pads_bounded_repetitions() {
    let body = Hkspa2 {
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
    };
    let mut expected = b"HKSPA:7:2+123::280:10020030".to_vec();
    expected.extend_from_slice(&[b'+'; 998]);
    expected.extend_from_slice(b"+5'");
    assert_eq!(encoded!(body, 7, None).expect("bounded accounts"), expected);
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
    let years = Hkfrd2 {
        kreditinstitutskennung: None,
        konto_depotnummer: None,
        jahr_der_gueltigkeit: vec![2024; 10],
    };
    assert!(encoded!(years, 1, None).is_err());
    for limit in [0, 10000] {
        let rate = Hkdvk2 {
            fremdwaehrung: None,
            abrechnungswaehrung: "EUR".parse().expect("currency"),
            maximale_anzahl_eintraege: Some(limit),
            aufsetzpunkt: None,
        };
        assert!(encoded!(rate, 1, None).is_err());
    }
}
