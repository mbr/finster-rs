//! Offline dialog construction and response regressions.

use sec::Secret;

use super::{Dialog, DialogConfig, DialogError, InitRequest, MessageBuilder};
use crate::{dialog::request::Handle, segments::hk::Hksyn3, wire::writer::WriteError};

/// Encodes the default init request and keeps its response handle.
fn init(d: &mut Dialog) -> Handle<InitRequest> {
    d.init_request(&InitRequest::new())
        .expect("valid init message")
        .0
}

/// Creates a dialog with synthetic credentials.
fn dialog(system_id: Option<&str>) -> Dialog {
    Dialog::new(DialogConfig {
        bank_code: "12345678".into(),
        user_id: "tester".into(),
        pin: Secret::new("test".into()),
        system_id: system_id.map(str::to_owned),
    })
}

/// Frames a response with a computed message size.
fn frame(body: &str, trailer: usize) -> Vec<u8> {
    let tail = format!("+300+4711+1+4711:1'{body}HNHBS:{trailer}:1+1'");
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Wraps response segments in a binary payload.
fn wrapped(inner: &str) -> Vec<u8> {
    wrapped_with_security(inner, "PIN:1", "998", "0")
}

/// Builds a reply with independently selected bank envelope fields.
fn wrapped_with_security(inner: &str, profile: &str, function: &str, compression: &str) -> Vec<u8> {
    let key = format!(
        "HNVSK:998:3+{profile}+{function}+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:12345678:tester:V:0:0+{compression}'"
    );
    frame(
        &format!("{key}HNVSD:999:1+@{}@{inner}'", inner.len()),
        2 + inner.matches('\'').count(),
    )
}

/// Checks that no part of the dialog transitioned.
fn assert_initial(d: &Dialog) {
    assert_eq!(d.dialog_id, "0");
    assert_eq!(d.system_id(), None);
    assert_eq!(d.sequencer.message_number, 1);
    assert_eq!(d.sequencer.security_ref_number, 1);
}

#[test]
fn sync_commits_ids_and_advances_once() {
    let mut d = dialog(None);
    let handle = init(&mut d);
    let responses = d
        .handle(&wrapped("HIRMG:2:2+0010::OK'HISYN:3:4:5+new'"))
        .expect("sync");
    assert_eq!(
        responses
            .get(&handle)
            .expect("typed sync")
            .system_id
            .as_deref(),
        Some("new")
    );
    assert_eq!(d.dialog_id, "4711");
    assert_eq!(d.system_id(), Some("new"));
    assert_eq!(d.sequencer.message_number, 2);
    assert_eq!(d.sequencer.security_ref_number, 2);
}

/// Bank rejection messages use Latin-1, not UTF-8.
#[test]
fn decodes_latin1_bank_error() {
    let mut d = dialog(None);
    let handle = init(&mut d);
    let mut data = frame("HIRMG:2:2+9800::Ung!ltig'", 3);
    let umlaut = data.iter_mut().find(|b| **b == b'!').expect("placeholder");
    *umlaut = 0xfc;
    let responses = d.handle(&data).expect("parsed rejection");
    let error = responses.get(&handle).expect_err("rejection");
    assert_eq!(error.to_string(), "bank error 9800: Ung\u{fc}ltig");
    assert!(
        matches!(error, DialogError::BankError { message, .. } if message.text() == Some("Ung\u{fc}ltig"))
    );
}

/// The push-service return text stays secret through response grouping and init.
#[test]
fn push_token_is_not_diagnostic_prose() {
    let mut d = dialog(Some("existing"));
    let handle = init(&mut d);
    let responses = d
        .handle(&wrapped(
            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3090::private-password?+1'",
        ))
        .expect("init with push token");
    let segments = responses.by_reference.get(&3).expect("bound response");
    let init = responses.get(&handle).expect("typed init");
    let code = &init.codes[0];
    assert_eq!(code.message.code(), "3090");
    assert!(code.message.text().is_none());
    assert_eq!(
        code.message.push_token().expect("push password").reveal(),
        "private-password+1"
    );
    let error = DialogError::BankError {
        message: code.message.clone(),
        feedback: responses.bank_feedback(),
    };
    for rendered in [
        format!("{code:?}"),
        format!("{segments:?}"),
        format!("{init:#?}"),
        format!("{}", code.message),
        format!("{error:?}"),
        error.to_string(),
    ] {
        assert!(!rendered.contains("private-password"));
        assert!(rendered.contains("3090"));
    }
}

/// A bank may frame its feedback with a PIN header and an empty trailer.
const SIGNED: &str = concat!(
    "HNSHK:2:4+PIN:1+999+R42+1+1+1::2+42+1:20240229:010203+1:999:1+6:10:16+280:12345678:tester:S:0:0'",
    "HIRMG:3:2+0100::Closed'HNSHA:4:2+R42'",
);

/// The signature profile, unlike the plaintext container, follows the request.
#[test]
fn accepts_optional_bank_signature_with_matching_controls() {
    for (profile, inner) in [
        (1, SIGNED.to_owned()),
        (2, SIGNED.replace("PIN:1+999", "PIN:2+921")),
        (2, "HIRMG:2:2+0100::Closed'".into()),
    ] {
        let mut d = dialog(None);
        let reply = d.handle_profile(&wrapped(&inner), profile).expect("close");
        assert_eq!(reply.global_codes[0].message.code(), "0100");
        assert_eq!(d.message_number(), 2);
    }
}

/// A different two-step function is not a match even within PIN:2.
#[test]
fn bank_signature_follows_the_negotiated_function() {
    let mut d = dialog(None);
    let (builder, _) = d
        .identification_builder(&InitRequest::new(), 0)
        .expect("login");
    d.wrap_with_auth(builder, &mut rand::rng(), &jiff::Zoned::now(), "921", None)
        .expect("two-step request");
    let other = SIGNED.replace("PIN:1+999", "PIN:2+900");
    assert!(matches!(
        d.handle_profile(&wrapped(&other), 2),
        Err(DialogError::InconsistentFrame)
    ));
    assert_initial(&d);
    let matching = SIGNED.replace("PIN:1+999", "PIN:2+921");
    d.handle_profile(&wrapped(&matching), 2)
        .expect("matching signature");
    d.restart();
    d.handle(&wrapped(SIGNED)).expect("fresh one-step dialog");
}

/// Invalid bank framing must not confirm close or advance either counter.
#[test]
fn rejects_orphan_misplaced_or_invalid_bank_signatures() {
    for inner in [
        "HIRMG:2:2+0100::Closed'HNSHA:3:2+R42'".to_owned(),
        SIGNED.replace("HNSHA:4:2+R42'", ""),
        SIGNED.replace("HNSHA:4:2+R42'", "HNSHA:4:2+R42'HIRMS:5:2:3+0020::OK'"),
        SIGNED.replace("HNSHA:4:2+R42'", "HNSHA:4:2+R42'HNSHA:5:2+R42'"),
        SIGNED.replace("HNSHK:2:4", "HNSHK:2:3"),
        SIGNED.replace("PIN:1+999", "RDH:1+1"),
        SIGNED.replace("PIN:1+999", "PIN:2+921"),
        SIGNED.replace("HNSHA:4:2+R42", "HNSHA:4:2+R43"),
        SIGNED.replace("HNSHA:4:2", "HNSHA:4:2:3"),
        SIGNED.replace("R42'", "R42++pin:tan'"),
        SIGNED.replace("R42'", "R42+@3@abc'"),
    ] {
        let mut d = dialog(None);
        assert!(matches!(
            d.handle(&wrapped(&inner)),
            Err(DialogError::InconsistentFrame | DialogError::InvalidEnvelope(_))
        ));
        assert_initial(&d);
    }
}

/// The plaintext bank wrapper need not mirror a two-step request's profile.
#[test]
fn two_step_accepts_both_pin_reply_profiles() {
    for profile in ["PIN:1", "PIN:2"] {
        let mut d = dialog(None);
        let data = wrapped_with_security("HIRMG:2:2+0010::OK'", profile, "998", "0");
        d.handle_profile(&data, 2).expect("plaintext PIN/TAN reply");
        assert_eq!(d.sequencer.message_number, 2);
        assert_eq!(d.warned_reply_profile, profile == "PIN:1");
        d.restart();
        assert!(!d.warned_reply_profile);
    }
}

/// The two-step exception is directional and limited to plaintext PIN/TAN.
#[test]
fn rejects_incompatible_bank_envelopes_without_advancing() {
    for (request, profile, function, compression) in [
        (1, "PIN:2", "998", "0"),
        (2, "PIN:3", "998", "0"),
        (2, "RDH:1", "998", "0"),
        (2, "PIN:1", "999", "0"),
        (2, "PIN:1", "998", "1"),
    ] {
        let mut d = dialog(None);
        let data = wrapped_with_security("HIRMG:2:2+0010::OK'", profile, function, compression);
        assert!(matches!(
            d.handle_profile(&data, request),
            Err(DialogError::InconsistentFrame | DialogError::InvalidContainer(_))
        ));
        assert_initial(&d);
        assert!(!d.warned_reply_profile);
    }
}

#[test]
fn malformed_inner_payload_leaves_state_unchanged() {
    let mut d = dialog(None);
    assert!(d.handle(&wrapped("broken'")).is_err());
    assert_initial(&d);
}

/// Binary-framed status text and unbound per-segment status are not successes.
#[test]
fn malformed_feedback_does_not_advance_the_dialog() {
    for feedback in [
        "HIRMG:2:2+0010::@2@OK'",
        "HIRMG:2:2+0010::OK'HIRMS:3:2+9010::Rejected'",
    ] {
        let mut d = dialog(None);
        init(&mut d);
        assert!(matches!(
            d.handle(&wrapped(feedback)),
            Err(DialogError::InvalidFeedback(_))
        ));
        assert_initial(&d);
    }
}

#[test]
fn rejected_init_leaves_state_unchanged() {
    let mut d = dialog(None);
    let handle = init(&mut d);
    let responses = d
        .handle(&wrapped(
            "HIRMG:2:2+3060::Warning'HISYN:3:4:5+new'HIRMS:4:2:3+9010::Rejected'",
        ))
        .expect("parsed response");
    assert!(matches!(
        responses.get(&handle),
        Err(DialogError::BankError { .. })
    ));
    assert_initial(&d);
}

#[test]
fn global_rejection_is_a_typed_error_even_without_segment_codes() {
    for data in [
        frame("HIRMG:2:2+9800::Aborted'", 3),
        wrapped("HIRMG:2:2+9800::Aborted'"),
    ] {
        let mut d = dialog(None);
        let handle = init(&mut d);
        let responses = d.handle(&data).expect("parsed rejection");
        assert!(
            matches!(responses.get(&handle), Err(DialogError::BankError { message, .. }) if message.code() == "9800" && message.text() == Some("Aborted"))
        );
        assert_initial(&d);
    }
}

#[test]
fn malformed_response_requires_header_and_global_status() {
    for data in [
        b"HNVSD:999:1+@18@HIRMG:2:2+0010::X''".to_vec(),
        wrapped("HIRMS:2:2:3+0020::OK'"),
        frame("HIRMG:2:2+0010::OK'", 3),
    ] {
        let mut d = dialog(Some("existing"));
        assert!(d.handle(&data).is_err());
        assert_eq!(d.dialog_id, "0");
        assert_eq!(d.sequencer.message_number, 1);
    }
}

/// The individual header and trailer may parse yet disagree about the message.
#[test]
fn inconsistent_envelope_does_not_advance_the_dialog() {
    let mut wrong_size = wrapped("HIRMG:2:2+0010::OK'");
    wrong_size[10] = b'9';
    let mut wrong_trailer = wrapped("HIRMG:2:2+0010::OK'");
    let last_digit = wrong_trailer.len() - 2;
    wrong_trailer[last_digit] = b'2';
    for input in [wrong_size, wrong_trailer] {
        let mut d = dialog(None);
        assert!(matches!(
            d.handle(&input),
            Err(DialogError::InconsistentFrame)
        ));
        assert_initial(&d);
    }
    for container in [
        "HNVSD:999:1+HIRMG?:2?:2?+0010?:?:OK?''",
        "HNVSD:998:1+@18@HIRMG:2:2+0010::X''",
        "HNVSD:999:2+@18@HIRMG:2:2+0010::X''",
    ] {
        let mut d = dialog(None);
        assert!(matches!(
            d.handle(&frame(container, 3)),
            Err(DialogError::InvalidContainer(_))
        ));
        assert_initial(&d);
    }
}

#[test]
fn sync_requires_an_assigned_id() {
    for detail in [
        "",
        "HISYN:3:4:5+'",
        "HISYN:3:4:5+0'",
        "HISYN:3:4:5++42'",
        "HISYN:3:4:4+wrong'",
        "HISYN:3:4:5+new'HISYN:4:4:5+duplicate'",
    ] {
        let mut d = dialog(None);
        init(&mut d);
        assert!(
            d.handle(&wrapped(&format!("HIRMG:2:2+0010::OK'{detail}")))
                .is_err()
        );
        assert_initial(&d);
    }
}

/// A stray rejection cannot fall outside the typed handle's error checks.
#[test]
fn init_correlates_all_feedback_and_parameter_references_before_commit() {
    for extra in [
        "HIRMS:4:2:9+9210::Rejected'",
        "HIRMS:4:2:9+0020::OK'",
        "HIUPA:4:4:3+tester+4+0'",
    ] {
        let mut d = dialog(None);
        init(&mut d);
        let inner = format!("HIRMG:2:2+3060::Warning'HISYN:3:4:5+new'{extra}");
        assert!(matches!(
            d.handle(&wrapped(&inner)),
            Err(DialogError::InconsistentFrame)
        ));
        assert_initial(&d);
    }
}

/// The cached-ID path must not expose a bank-supplied replacement ID.
#[test]
fn cached_init_rejects_unsolicited_sync_and_wrong_handle() {
    let mut d = dialog(Some("existing"));
    let cached = init(&mut d);
    assert!(matches!(
        d.handle(&wrapped("HIRMG:2:2+0010::OK'HISYN:3:4:3+unsolicited'")),
        Err(DialogError::InconsistentFrame)
    ));
    assert_eq!(d.system_id(), Some("existing"));
    assert_eq!(d.id(), "0");
    assert_eq!(d.message_number(), 1);

    let mut sync = dialog(None);
    init(&mut sync);
    let reply = sync
        .handle(&wrapped("HIRMG:2:2+0010::OK'HISYN:3:4:5+new'"))
        .expect("bound sync reply");
    assert!(matches!(
        reply.get(&cached),
        Err(DialogError::InconsistentFrame)
    ));
}

#[test]
fn init_with_known_id_accepts_global_only_success() {
    let mut d = dialog(Some("existing"));
    let handle = init(&mut d);
    let responses = d.handle(&wrapped("HIRMG:2:2+0010::OK'")).expect("init");
    assert_eq!(responses.get(&handle).expect("typed init").system_id, None);
    assert_eq!(d.system_id(), Some("existing"));
}

/// Latin-1 encoding applies inside the binary wrapper, including to the PIN.
#[test]
fn outbound_init_encodes_known_fields_and_rejects_bad_pin() {
    let mut d = dialog(None);
    d.pin = Secret::new("p\u{e4}+ss".into());
    let req = InitRequest::with_product("Gr\u{fc}n", "3.2");
    let (_, msg) = d.init_request(&req).expect("encodable init");
    let bytes = msg.reveal().as_bytes();
    for expected in [b"+Gr\xfcn+3.2'".as_slice(), b"+p\xe4?+ss'"] {
        assert!(bytes.windows(expected.len()).any(|w| w == expected));
    }
    let size = std::str::from_utf8(&bytes[10..22]).expect("ASCII length");
    assert_eq!(size.parse::<usize>().expect("digits"), bytes.len());

    let mut invalid = dialog(None);
    invalid.pin = Secret::new("private\u{20ac}".into());
    assert!(matches!(
        invalid.init_request(&req),
        Err(WriteError::Payload(_))
    ));
    assert!(invalid.pending_init.is_none());
}

/// Formals B.8 reserves 998/999; signature and message trailers need positions.
#[test]
fn last_business_segment_leaves_room_for_both_trailers() {
    let mut builder = MessageBuilder::new();
    builder.next_seg_num = 995;
    assert_eq!(builder.push(Hksyn3::new_system_id()), Ok(995));
    let len = builder.payload.len();
    assert!(builder.push(Hksyn3::new_system_id()).is_err());
    assert_eq!(builder.payload.len(), len);
    assert_eq!(builder.next_seg_num, 996);
}

/// The message number must fit `num ..4` before conversion to a header field.
#[test]
fn message_counter_cannot_wrap_to_a_valid_wire_number() {
    let mut d = dialog(None);
    d.sequencer.message_number = 65_537;
    assert!(d.init_request(&InitRequest::new()).is_err());
}

/// Checks that business segments follow the message and signature headers.
#[test]
fn builders_number_business_segments_from_three() {
    for mut builder in [MessageBuilder::new(), MessageBuilder::default()] {
        assert_eq!(builder.push(Hksyn3::new_system_id()), Ok(3));
        assert_eq!(builder.push(Hksyn3::new_system_id()), Ok(4));
        assert_eq!(builder.payload, b"HKSYN:3:3+0'HKSYN:4:3+0'");
    }
}
