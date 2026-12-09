//! Offline fixtures for bank product selection and request encoding.

use super::{FormDelivery, FormOrder, block_request, card_list};
use crate::{
    dialog::request::{ResponseCode, ResponseSegments},
    segments::{Segment, SegmentPayload, hi::Hivdbs3, hk::Hkazk2},
    wire::{parse_message, writer::MessageWriter},
};

/// Decodes a single fixture segment with its header binding.
fn fixture<S: SegmentPayload>(wire: &[u8]) -> S {
    parse_message(wire).expect("message")[0]
        .decode_as()
        .expect("fixture")
}

/// Encodes an outgoing request at a known number.
fn request_bytes<S: SegmentPayload>(request: S) -> Vec<u8> {
    let mut buffer = Vec::new();
    Segment::new(3, request)
        .write_to(&mut MessageWriter::new(&mut buffer))
        .expect("request");
    buffer
}

#[test]
fn inquiry_requires_a_complete_list_or_explicit_no_cards_feedback() {
    let mut reply = ResponseSegments {
        codes: vec![],
        data: parse_message(b"HIAZK:4:2:3+1+Student+0001'HIAZK:5:2:3+1+Student+0002'")
            .expect("card records"),
    };
    assert_eq!(card_list(&reply).expect("two cards").len(), 2);
    reply
        .codes
        .push(ResponseCode::new("3040".into(), "partial".into()));
    assert!(card_list(&reply).is_err());
    reply.codes[0] = ResponseCode::new("3010".into(), "no cards".into());
    assert!(card_list(&reply).is_err());
    reply.data.clear();
    assert!(card_list(&reply).expect("explicit no cards").is_empty());
    reply.codes.clear();
    assert!(card_list(&reply).is_err());
}

#[test]
fn block_preserves_the_specific_card_and_checks_the_bank_product() {
    let inquiry: Hkazk2 = fixture(b"HKAZK:3:2+0123::280:12345678'");
    let card = fixture(b"HIAZK:4:2:3+2+Test Card+000456+01+Sample++20301231'");
    let national = inquiry.kontoverbindung_auftraggeber;
    assert!(
        block_request(
            national.clone(),
            &card,
            &fixture(b"HIKASS:9:2:4+1+1+1+2;Other'")
        )
        .is_none()
    );
    let request = block_request(
        national,
        &card,
        &fixture(b"HIKASS:9:2:4+1+1+1+2;Test Card'"),
    )
    .expect("allowed product");
    assert_eq!(
        request_bytes(request),
        b"HKKAS:3:2+0123::280:12345678+2+000456+01+Sample+20301231'"
    );
}

#[test]
fn form_order_uses_the_selected_forms_imprint_permission() {
    let parameters: Hivdbs3 = fixture(b"HIVDBS:8:3:4+1+1+1+1:Deposit Slip:N:2:Transfer:J'");
    let inquiry: Hkazk2 = fixture(b"HKAZK:3:2+0123::280:12345678'");
    let order = |code| FormOrder {
        code,
        quantity: Some(12),
        imprint: Some(true),
        delivery: FormDelivery::Branch,
    };
    assert!(
        order(1)
            .request(inquiry.kontoverbindung_auftraggeber.clone(), &parameters)
            .is_none()
    );
    assert!(
        order(3)
            .request(inquiry.kontoverbindung_auftraggeber.clone(), &parameters)
            .is_none()
    );
    let request = order(2)
        .request(inquiry.kontoverbindung_auftraggeber, &parameters)
        .expect("offered imprinted form");
    assert_eq!(
        request_bytes(request),
        b"HKVDB:3:3+0123::280:12345678+1+2+12+J'"
    );
}
