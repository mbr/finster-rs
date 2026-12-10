//! Scripted PIN/TAN peer using synthetic records in the layouts of Security
//! PIN/TAN F.2.2, F.2.4 and F.2.5 and Messages C.2.1.2.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use finster::{parse_message, transport::Transport};

/// The peer advertises two versions in descending order, but not version 8.
const PARAMETERS: &str = concat!(
    "HIRMG:2:2+0010::Nachricht entgegengenommen+1040::Neue BPD'",
    "HIBPA:3:3:4+3+280:10020030+Musterbank+1+1:2:3+300+100'",
    "HISALS:4:7:4+1+1+1'HISALS:5:6:4+1+1+1'",
    "HIPINS:6:1:4+1+1+0+:::::HKSAL:N'",
    "HIUPA:7:4:4+12345+4+0'",
    "HIUPD:8:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro Spezial++HKSAL:1'",
    "HIUPD:9:6:4+1234568::280:10020030++12345+10+EUR+Holder++Sparen++HKKAZ:1'",
);

/// The selected account uses the combined account DEG, with no IBAN or BIC.
const ENQUIRY: &[u8] = b"HKSAL:3:7+::1234567::280:10020030+N'";

/// Formats lengths independently of the client's envelope encoder.
fn reply(number: usize, inner: &str) -> Vec<u8> {
    let trailer = inner.matches('\'').count() + 2;
    let tail = format!(
        "+300+4711+{number}+4711:{number}'\
         HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'\
         HNVSD:999:1+@{}@{inner}'HNHBS:{trailer}:1+{number}'",
        inner.len()
    );
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Verifies outbound orders and returns a report for the scripted account.
#[derive(Clone)]
pub(super) struct Peer {
    /// Number of attempts observed by this peer and its clones.
    calls: Arc<AtomicUsize>,
    /// Booked and pending balances differ in both sign and magnitude.
    balance: String,
}

impl Peer {
    /// Selects the account named in the bank's otherwise successful reply.
    pub(super) fn reporting(account: &str) -> Self {
        let balance = format!(
            "HIRMG:2:2+0010::Nachricht entgegengenommen'\
            HIRMS:3:2:3+0020::Auftrag ausgefuehrt'\
            HISAL:4:7:3+::{account}::280:10020030+Giro Spezial+EUR+D:42,07:EUR:20240531+C:1,23:EUR:20240531'"
        );
        Self {
            calls: Arc::default(),
            balance,
        }
    }

    /// Returns the number of wire exchanges attempted.
    pub(super) fn count(&self) -> usize {
        self.calls.load(Ordering::Relaxed)
    }
}

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let number = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
        let (dialog, jobs, body) = match number {
            1 => ("0", &["HKIDN", "HKVVB"][..], PARAMETERS),
            2 => ("4711", &["HKSAL"][..], self.balance.as_str()),
            3 => (
                "4711",
                &["HKEND"][..],
                "HIRMG:2:2+0100::Dialog beendet+1040::Neue BPD'HIRMS:3:2:3+0020::Auftrag ausgefuehrt'",
            ),
            _ => panic!("unexpected exchange {number}"),
        };
        let outer = parse_message(request).expect("wire envelope");
        let [header, key, container, trailer] = outer.as_slice() else {
            panic!("expected a four-segment PIN/TAN envelope")
        };
        assert_eq!(
            [
                header.seg_type(),
                key.seg_type(),
                container.seg_type(),
                trailer.seg_type()
            ],
            ["HNHBK", "HNVSK", "HNVSD", "HNHBS"]
        );
        assert_eq!(header.de(2, 0), Some(dialog.as_bytes()));
        assert_eq!(header.de(3, 0), Some(number.to_string().as_bytes()));
        assert_eq!(trailer.de(0, 0), header.de(3, 0));
        assert!(container.is_binary(0, 0));
        let bytes = container.de(0, 0).expect("binary job container");
        let inner = parse_message(bytes).expect("signed payload");
        let [signature, orders @ .., end] = inner.as_slice() else {
            panic!("missing signature")
        };
        assert_eq!((signature.seg_type(), end.seg_type()), ("HNSHK", "HNSHA"));
        assert_eq!(signature.de(2, 0), end.de(0, 0));
        assert!(orders.iter().map(|s| s.seg_type()).eq(jobs.iter().copied()));
        match number {
            2 => assert!(bytes.windows(ENQUIRY.len()).any(|w| w == ENQUIRY)),
            3 => assert_eq!(orders[0].de(0, 0), Some(dialog.as_bytes())),
            _ => (),
        }
        Ok(reply(number, body))
    }
}
