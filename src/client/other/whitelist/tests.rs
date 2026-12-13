//! Exercises C.11.4 through a scripted PIN/TAN peer without network access.

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::{AllowlistBeneficiary, AllowlistChanges, AllowlistStatus, deletion, entries};
use crate::{
    client::Client,
    dialog::{DialogConfig, request::ResponseSegments},
    field::schema::layouts::ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
    parse_message,
    transport::Transport,
};

/// Supplies a two-page inventory and independently acknowledges three mutations.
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
                    "HIPWBS:4:2:4+1+1+1+N:N'HIPWES:5:2:4+1+1+1+N'HIPWAS:6:2:4+1+1+1+N:J:N:N'HIPWLS:7:1:4+1+1+1+N:N:J'",
                    "HIPINS:8:1:4+1+1+0+:::::HKPWB:N:HKPWE:N:HKPWA:N:HKPWL:N'",
                    "HIUPA:9:4:4+12345+4+0'",
                    "HIUPD:10:6:4+++12345+++Holder++++HKPWB:1+HKPWE:1+HKPWA:1+HKPWL:1'"
                )
            }
            2 => {
                assert_eq!((request.seg_type(), request.version()), ("HKPWE", 2));
                assert_eq!(request.de(3, 0), Some(b"DE12500105170648489890".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::OK'HIPWE:4:2:3+id1'"
            }
            3 => {
                assert_eq!((request.seg_type(), request.version()), ("HKPWB", 2));
                assert!(request.de(2, 0).is_none());
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:a?+b'HIPWB:4:2:3+id1+Rent+Owner+DE12500105170648489890'"
            }
            4 => {
                assert_eq!(request.seg_type(), "HKPWB");
                assert_eq!(request.de(2, 0), Some(b"a+b".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIPWB:4:2:3+id2+Bill+Supplier+DE12500105170648489890'"
            }
            5 => {
                assert_eq!((request.seg_type(), request.version()), ("HKPWA", 2));
                assert_eq!(request.de(1, 0), Some(b"id1".as_slice()));
                assert_eq!(request.de(2, 0), Some(b"New".as_slice()));
                assert!(request.de(3, 0).is_none());
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted'"
            }
            6 => {
                assert_eq!((request.seg_type(), request.version()), ("HKPWL", 1));
                assert_eq!(request.de(1, 0), Some(b"id2".as_slice()));
                assert_eq!(request.de(5, 0), Some(b"N".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'"
            }
            _ => panic!("unexpected allowlist request"),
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
async fn roundtrips_user_scoped_allowlist_with_per_field_permissions() {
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
    let invalid = AllowlistBeneficiary::Consumer {
        iban: "DE99".parse().expect("FinTS text field"),
        bic: None,
    };
    assert!(
        client
            .add_allowlist_entry(None, "Rent".into(), "Owner".into(), invalid)
            .await
            .is_err()
    );
    let id = client
        .add_allowlist_entry(
            None,
            "Rent".into(),
            "Owner".into(),
            AllowlistBeneficiary::Consumer {
                iban: "DE12500105170648489890".parse().expect("iban"),
                bic: None,
            },
        )
        .await
        .expect("create")
        .expect("bank id");
    let entries = client.allowlist(None).await.expect("paged inventory");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].entry().id, id);
    let mut stale = entries[1].clone();
    stale.snapshot ^= 1;
    assert!(client.delete_allowlist_entry(&stale).await.is_err());
    assert!(
        client
            .amend_allowlist_entry(
                &entries[0],
                AllowlistChanges {
                    beneficiary_name: Some("Wrong field".into()),
                    ..Default::default()
                }
            )
            .await
            .is_err()
    );
    assert_eq!(
        client
            .amend_allowlist_entry(
                &entries[0],
                AllowlistChanges {
                    name: Some("New".into()),
                    ..Default::default()
                }
            )
            .await
            .expect("amend"),
        AllowlistStatus::Accepted
    );
    assert_eq!(
        client
            .delete_allowlist_entry(&entries[1])
            .await
            .expect("delete"),
        AllowlistStatus::Executed
    );
}

#[test]
fn sparse_v1_inventory_cannot_satisfy_required_delete_echo() {
    let response = ResponseSegments {
        codes: vec![],
        data: parse_message(b"HIPWB:4:1:3+id1'").expect("bank response"),
    };
    let entries = entries(&response, 1).expect("sparse inventory");
    let parameters = ParameterEintragAusEinerPsd2WhitelistLoeschenV1 {
        eigene_kontoverbindung_erforderlich: false,
        senden_der_whitelistdaten_erforderlich: true,
        alle_eintraege_loeschen_erlaubt: true,
    };
    assert!(deletion(&parameters, None, &entries[0]).is_none());
}
