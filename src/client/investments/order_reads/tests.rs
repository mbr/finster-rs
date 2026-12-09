//! Synthetic order-display and history replies from the C.4.2 wire tables.

use super::{ListedOrder, OrderCopy, OrderReference, OrderState, SwiftDocument};
use crate::{
    parse_message,
    segments::{
        SegmentPayload,
        hi::{Hioan2, Hioan3, Hioan4, Hiwoh3},
    },
};

/// Decodes a single correlated fixture with the given wire layout.
fn reply<R: SegmentPayload>(wire: &[u8]) -> R {
    parse_message(wire).expect("valid fixture")[0]
        .decode_as()
        .expect("valid record")
}

#[test]
fn listings_label_the_negotiated_order_format_and_preserve_binary() {
    let body = "+001::280:12345678+@6@/COPY'+7+J+N+request+number+20250201'";
    for version in [2, 3, 4] {
        let wire = format!("HIOAN:7:{version}:3{body}");
        let wire = wire.as_bytes();
        let listed = match version {
            2 => ListedOrder::try_from(reply::<Hioan2>(wire)),
            3 => ListedOrder::try_from(reply::<Hioan3>(wire)),
            _ => ListedOrder::try_from(reply::<Hioan4>(wire)),
        }
        .expect("display record");
        assert_eq!(listed.depot.number, "001");
        assert_eq!(listed.order.state, Some(OrderState::PartiallyExecuted));
        assert!(listed.order.split);
        assert_eq!(listed.amendable, Some(false));
        let bytes = b"/COPY'".to_vec();
        assert_eq!(
            listed.order.document,
            if version == 4 {
                SwiftDocument::Mt502ExtendedSrg2002(bytes)
            } else {
                SwiftDocument::Mt502Srg2002(bytes)
            }
        );
        assert_eq!(listed.order.effective.expect("date").time, None);
        assert!(matches!(
            listed.order.reference,
            OrderReference::Both { .. }
        ));
    }
}

#[test]
fn history_requires_a_reference_but_accepts_just_an_order_number() {
    let row = reply::<Hiwoh3>(b"HIWOH:8:3:3+2+N+@5@/COPY++007+20250201:120000'");
    let order = OrderCopy::try_from(row).expect("historical order");
    assert_eq!(order.reference, OrderReference::OrderNumber("007".into()));
    assert_eq!(
        order.document,
        SwiftDocument::Mt502Srg2002(b"/COPY".to_vec())
    );
    assert!(order.effective.expect("timestamp").time.is_some());
    let bad = reply::<Hiwoh3>(b"HIWOH:8:3:3+2+N+@5@/COPY'");
    assert!(OrderCopy::try_from(bad).is_err());
    assert!(OrderReference::OrderNumber(" ".into()).validate().is_err());
}
