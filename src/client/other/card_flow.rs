//! Exercises the public card lifecycle through a scripted bank connection.

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use crate::{
    client::{Client, Error},
    dialog::DialogConfig,
    transport::Transport,
    wire::parse_message,
};

/// The third exchange simulates losing the reply to a submitted block.
#[derive(Default)]
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = io::Error;

    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        let outer = parse_message(bytes).expect("signed envelope");
        let jobs = parse_message(outer[2].de(0, 0).expect("container")).expect("inner jobs");
        let request = &jobs[1];
        let body = match n {
            1 => {
                assert_eq!(request.seg_type(), "HKIDN");
                concat!(
                    "HIRMG:2:2+0010::OK'",
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIAZKS:4:2:4+1+1+1'HIKASS:5:2:4+1+1+1+2;Test Card'",
                    "HIPINS:6:1:4+1+1+0+:::::HKAZK:N:HKKAS:N'",
                    "HIUPA:7:4:4+12345+4+0'",
                    "HIUPD:8:6:4+0123::280:10020030++12345+1+EUR+Holder++++HKAZK:1+HKKAS:1'"
                )
            }
            2 => {
                assert_eq!((request.seg_type(), request.version()), ("HKAZK", 2));
                concat!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'",
                    "HIAZK:4:2:3+2+Test Card+000456+01+Sample++20301231'"
                )
            }
            3 => {
                assert_eq!((request.seg_type(), request.version()), ("HKKAS", 2));
                assert_eq!(request.de(2, 0), Some(b"000456".as_slice()));
                assert_eq!(request.de(3, 0), Some(b"01".as_slice()));
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            _ => panic!("a block with an unknown outcome must not be replayed"),
        };
        let trailer = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

#[tokio::test]
async fn lost_block_reply_is_not_replayed() {
    let mut client = Client::new(
        Peer::default(),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("init"),
        crate::client::login::LoginStep::Ready(_)
    ));
    let account = *client
        .capabilities()
        .accounts()
        .next()
        .expect("card account")
        .0;
    let cards = client.card_details(&account).await.expect("card list");
    let [card] = cards.as_slice() else {
        panic!("expected one card")
    };
    assert!(matches!(
        client.block_card(card).await,
        Err(Error::Transport(_))
    ));
    assert!(client.block_card(card).await.is_err());
}
