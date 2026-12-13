//! Replays an account-scoped PSD2 dialog through the public methods.

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::{
    PaymentInstrument, Psd2Account, Psd2Settings, RegisteredProduct, RegistrationScope,
    provider::RevocationScope,
    settings::{ExemptionSettingsChange, Psd2SettingsChange},
};
use crate::{
    client::Client, dialog::DialogConfig, field::schema::codes::ThirdPartyRole,
    transport::Transport, wire::parse_message,
};

/// Returns correlated synthetic responses and verifies every outgoing job.
#[derive(Default)]
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = io::Error;

    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        let outer = parse_message(bytes).expect("signed envelope");
        let jobs = parse_message(outer[2].de(0, 0).expect("container")).expect("signed jobs");
        let req = &jobs[1];
        if n > 1 {
            assert_eq!(req.version(), 2);
            assert_eq!(req.de(0, 0), Some(b"DE89370400440532013000".as_slice()));
        }
        let body = match n {
            1 => {
                assert_eq!(req.seg_type(), "HKIDN");
                concat!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIPKBS:4:2:4+1+1+1+J'HIPKAS:5:2:4+1+1+1+J:J:J:N:N:N:N:N:N'",
                    "HIFPBS:6:2:4+1+1+1+J:N:J'HIPVBS:7:2:4+1+1+1+J:N:J:J:1'",
                    "HIPVLS:8:2:4+1+1+1+J:N'HIPCRS:9:2:4+1+1+1'",
                    "HIPINS:10:1:4+1+1+0+:::::HKPKB:N:HKPKA:N:HKFPB:N:HKPVB:N:HKPVL:N:HKPCR:N'",
                    "HIUPA:11:4:4+12345+4+0'HIUPD:12:6:4+1234567::280:10020030+DE89370400440532013000+12345+1+EUR+Holder++Product++HKPKB:1+HKPKA:1+HKFPB:1+HKPVB:1+HKPVL:1+HKPCR:1'"
                )
            }
            2 => {
                assert_eq!(req.seg_type(), "HKPKB");
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIPKB:4:2:3+J+30'"
            }
            3 => {
                assert_eq!(req.seg_type(), "HKPKA");
                assert_eq!(req.de(2, 0), Some(b"10".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted'"
            }
            4 => {
                assert_eq!(req.seg_type(), "HKFPB");
                assert_eq!(req.de(1, 0), Some(b"J".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:a?+b'HIFPB:4:2:3+One+1+Maker+J+id1'"
            }
            5 => {
                assert_eq!(req.seg_type(), "HKFPB");
                assert_eq!(req.de(3, 0), Some(b"a+b".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3010::No statistics'HIFPB:4:2:3+Two+1+Maker+N'"
            }
            6 => {
                assert_eq!(req.seg_type(), "HKPVB");
                assert_eq!(req.de(1, 0), Some(b"N".as_slice()));
                assert_eq!(req.de(2, 0), Some(b"9".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIPVB:4:2:3+Provider+eIDAS+9+opaque'"
            }
            7 => {
                assert_eq!(req.seg_type(), "HKPVL");
                assert_eq!(req.de(4, 0), Some(b"opaque".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Revoked'"
            }
            8 => {
                assert_eq!(req.seg_type(), "HKPCR");
                assert!(req.de(3, 0).is_none());
                return Err(io::ErrorKind::ConnectionReset.into());
            }
            _ => panic!("unexpected business order after transport failure"),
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
async fn executes_scoped_queries_and_mutations_without_replaying_lost_registration() {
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
        client.login().await.expect("login"),
        crate::client::login::LoginStep::Ready(_)
    ));
    let who = Psd2Account::consumer(*client.accounts().next().expect("own account").0);
    assert!(client.psd2_settings(None).await.is_err());
    assert!(
        matches!(client.psd2_settings(Some(&who)).await.expect("settings"),Psd2Settings::V2(p) if p.anzahl_tage_ohne_sca == Some(30))
    );
    client
        .change_psd2_settings(
            Some(&who),
            &Psd2SettingsChange::V2(ExemptionSettingsChange {
                account_access: Some(true),
                days_without_sca: Some(10),
                ..Default::default()
            }),
        )
        .await
        .expect("accepted settings");
    let products = client
        .registered_products(&RegistrationScope::All(who.clone()))
        .await
        .expect("paged products");
    assert!(
        matches!(&products[..],[RegisteredProduct::V2(a),RegisteredProduct::V2(b)] if a.produktname == "One" && b.produktname == "Two")
    );
    let providers = client
        .registered_providers(
            &RegistrationScope::Account(who.clone()),
            Some(ThirdPartyRole::Bilateral),
        )
        .await
        .expect("providers");
    client
        .revoke_provider(&providers[0], RevocationScope::Registration)
        .await
        .expect("revoked");
    let instrument = || PaymentInstrument {
        provider_name: "Issuer".into(),
        registration: "eIDAS".into(),
        card_number: None,
        product_name: None,
    };
    assert!(matches!(
        client.register_payment_instrument(&who, instrument()).await,
        Err(crate::client::Error::Transport(_))
    ));
    assert!(matches!(
        client.register_payment_instrument(&who, instrument()).await,
        Err(crate::client::Error::Poisoned)
    ));
}
