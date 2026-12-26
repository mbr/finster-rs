//! Exercises ING's legacy PIN-only access across separate signed dialogs.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::{config, response};
use crate::{
    client::{
        Client, Error,
        auth::{AuthError, integration::Authorization},
        capabilities::Capabilities,
        login::LoginStep,
    },
    parse_message,
    segments::hk::Hkccs1,
    transport::Transport,
};

/// The bank permits one-step in general, but not for this user.
const PARAMETERS: &str = concat!(
    "HIRMG:2:2+0020::OK'HIRMS:3:2:4+3920::Allowed:900+3050::Parameters'",
    "HIBPA:4:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
    "HITANS:5:1:4+1+1+0+J:N:0:0:900:2:ID:Index:6:1:Code:3:1:N:N'",
    "HISALS:6:7:4+1+1+1'HIPINS:7:1:4+1+1+0+:::::HKSAL:N:HKCAZ:N:HKCCS:N'",
);

/// A new account directory returned only in the business dialog.
const USER: &str = concat!(
    "HIUPA:8:4:4+12345+4+0'",
    "HIUPD:9:6:4+1234567::280:10020030++12345+1+EUR+Holder++Current++HKSAL:1'",
);

/// Demands a separate business login even when the probe includes UPD.
struct Peer {
    /// Whether the initial identification is a permission probe rather than sync.
    cached: bool,
    /// Reply to the first business identification.
    login: String,
    /// Number of signed messages sent, including dialog ends.
    calls: AtomicUsize,
}

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Infallible> {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let outer = parse_message(request).expect("frame");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("payload");
        let [signature, orders @ .., trailer] = inner.as_slice() else {
            panic!("missing signature")
        };
        let (id, number, jobs, body): (_, _, &[&str], _) = match call {
            0 if self.cached => (
                "probe",
                1,
                &["HKIDN", "HKVVB"],
                format!(
                    "{PARAMETERS}HIUPA:8:4:4+12345+1+0'HIUPD:9:6:4+9::280:10020030++12345+1+EUR+Holder'"
                ),
            ),
            0 => (
                "probe",
                1,
                &["HKIDN", "HKVVB", "HKSYN"],
                format!("{PARAMETERS}HIRMS:8:2:5+0020::Synced'HISYN:9:4:5+system'"),
            ),
            1 => ("probe", 2, &["HKEND"], "HIRMG:2:2+0100::Closed'".into()),
            2 => ("jobs", 1, &["HKIDN", "HKVVB"], self.login.clone()),
            3 => (
                "jobs",
                2,
                &["HKSAL"],
                concat!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Done'",
                    "HISAL:4:7:3+::1234567::280:10020030+Current+EUR+C:1,52:EUR:20240531'",
                )
                .into(),
            ),
            4 => ("jobs", 3, &["HKEND"], "HIRMG:2:2+0100::Closed'".into()),
            _ => panic!("unexpected exchange"),
        };
        let (profile, function) = if call < 2 { (1, "999") } else { (2, "900") };
        assert_eq!(
            outer[0].de(2, 0),
            Some(if number == 1 { "0" } else { id }.as_bytes())
        );
        assert_eq!(outer[1].de(0, 1), Some(profile.to_string().as_bytes()));
        assert_eq!(signature.de(0, 1), outer[1].de(0, 1));
        assert_eq!(signature.de(1, 0), Some(function.as_bytes()));
        assert_eq!(trailer.de(2, 1), None);
        assert!(orders.iter().map(|s| s.seg_type()).eq(jobs.iter().copied()));
        if call == 2 {
            assert_eq!(orders[0].de(2, 0), Some(b"system".as_slice()));
            assert_eq!(orders[1].de(1, 0), Some(b"0".as_slice()));
        }
        Ok(response(id, number, profile, &body))
    }
}

/// Creates a synthetic headless client with or without a saved system ID.
fn client(cached: bool, login: String) -> Client<Peer> {
    let peer = Peer {
        cached,
        login,
        calls: AtomicUsize::default(),
    };
    let mut client = Client::new(peer, config(cached.then_some("system")));
    client
        .set_authorization(Authorization::headless())
        .expect("new client");
    client
}

/// Requires an unchallenged business login and an explicitly TAN-free read.
async fn read_balance(mut client: Client<Peer>) {
    let LoginStep::Ready(caps) = client.login().await.expect("legacy login") else {
        panic!("unexpected challenge")
    };
    assert_eq!(caps.upd_version(), 4);
    assert_eq!(caps.accounts().count(), 1);
    client
        .preflight_authorization("HKCAZ")
        .expect("TAN-free turnover");
    let (id, account) = caps.accounts().next().expect("business account");
    assert_eq!(
        account.account.as_ref().expect("national account").number,
        "1234567"
    );
    client.balance(id).await.expect("TAN-free balance");
    client.close().await.expect("close");
    assert_eq!(client.transport.calls.load(Ordering::Relaxed), 5);
}

/// ING permits legacy function `900` after sync, not one-step business orders.
#[tokio::test]
async fn sync_pins_legacy_function_for_business() {
    let login = concat!(
        "HIRMG:2:2+0020::OK'HIRMS:3:2:4+3920::Allowed:900'",
        "HIUPA:4:4:4+12345+4+0'",
        "HIUPD:5:6:4+1234567::280:10020030++12345+1+EUR+Holder++Current++HKSAL:1'",
    );
    read_balance(client(false, login.into())).await;
}

/// ING can return personal data during discovery, never permission to use it.
#[tokio::test]
async fn cached_id_discards_probe_upd_before_legacy_login() {
    read_balance(client(true, format!("{PARAMETERS}{USER}"))).await;
}

/// ING legacy access cannot submit TAN jobs or even TAN-free mutations.
#[tokio::test]
async fn legacy_rejects_tan_and_payment_before_submission() {
    let login = format!("{PARAMETERS}{USER}").replace("HKSAL:N", "HKSAL:J");
    let mut client = client(true, login);
    let LoginStep::Ready(caps) = client.login().await.expect("legacy login") else {
        panic!("unexpected challenge")
    };
    let id = caps.accounts().next().expect("account").0;
    assert!(matches!(
        client.balance(id).await,
        Err(Error::Authorization(AuthError::Unsupported(_)))
    ));
    assert!(client.preflight_authorization("HKKAZ").is_err());
    let payment = parse_message(b"HKCCS:3:1+I:B+desc+@1@x'").expect("order")[0]
        .decode_as::<Hkccs1>()
        .expect("transfer");
    assert!(matches!(
        client.authorized_exchange(payment).await,
        Err(Error::Authorization(AuthError::Unsupported(_)))
    ));
    assert_eq!(client.transport.calls.load(Ordering::Relaxed), 3);
}

/// ING discovery cannot substitute for fresh permissions or answer a challenge.
#[tokio::test]
async fn legacy_business_login_must_be_confirmed() {
    let login = format!("{PARAMETERS}{USER}");
    for invalid in [
        PARAMETERS.to_owned(),
        login.replace("3920::Allowed:900+", ""),
        login.replace("Allowed:900", "Allowed:999"),
        login.replace("0020::OK", "0020::OK+0030::Approve"),
        login.replace("ID:Index", "OTHER:Index"),
    ] {
        let mut client = client(true, invalid);
        client.login().await.expect_err("not authorized");
        assert!(client.accounts().next().is_none());
        assert_eq!(client.transport.calls.load(Ordering::Relaxed), 3);
    }
}

/// ING legacy selection must not override a device or an incompatible layout.
#[test]
fn legacy_reports_unsupported_bindings() {
    let caps = |wire: &str| {
        Capabilities::from_init(&parse_message(wire.as_bytes()).expect("parameters"))
            .expect("capabilities")
    };
    let mut named = Authorization::headless().with_medium(Secret::new("Device".into()));
    assert!(matches!(
        named.after_sync(&caps(PARAMETERS)),
        Err(AuthError::Unsupported(_))
    ));
    let mut pinned = Authorization::two_step(921).expect("function");
    let bank = caps(PARAMETERS);
    assert!(pinned.select_discovered(&bank, &bank).is_err());
    assert_eq!(pinned.requested_function(), Some(921));
    let duplicate =
        format!("{PARAMETERS}HITANS:8:1:4+1+1+0+J:N:0:0:900:2:ID:Index:6:1:Code:3:1:N:N'");
    let modern = format!(
        "{PARAMETERS}HITANS:8:7:4+1+1+1+N:N:0:921:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N:1'"
    );
    for invalid in [duplicate, modern] {
        assert!(
            Authorization::headless()
                .after_sync(&caps(&invalid))
                .is_err()
        );
    }
    let archived = PARAMETERS.replace(
        "1:4+1+1+0+J:N:0:0:900:2:ID:Index:6:1:Code:3:1:N:N",
        "2:4+1+1+0+J:N:0:900:2:ID:Index:6:1:Code:3:1:N:4:0:N:N:N",
    );
    assert!(
        matches!(Authorization::headless().after_sync(&caps(&archived)), Err(AuthError::Unsupported(reason)) if reason.contains("legacy"))
    );
}
