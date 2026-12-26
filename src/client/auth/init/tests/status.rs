//! Checks dialog initialization across a standalone decoupled status request.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use super::{config, response};
use crate::{
    client::{
        Client, Error,
        capabilities::{Capabilities, PermissionStatus},
        login::LoginStep,
    },
    parse_message,
    transport::Transport,
};

/// Advertises a single app with no waiting period.
fn bank(reference: u16, first: u16) -> String {
    format!(
        "HIBPA:{first}:3:{reference}+3+280:10020030+Bank+1+1:2:3+300+100'\
         HITANS:{}:7:{reference}+1+1+1+N:N:0:900:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:0:0::J'",
        first + 1
    )
}

/// Answers discovery and identification exactly once before the status query.
struct Peer<'a> {
    /// Next exchange in the script.
    step: AtomicUsize,
    /// Response to the standalone `HKTAN`.
    status: &'a str,
}

impl Transport for Peer<'_> {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let outer = parse_message(request).expect("frame");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("signed payload");
        let [signature, orders @ .., trailer] = inner.as_slice() else {
            panic!("missing signature")
        };
        let step = self.step.fetch_add(1, Ordering::Relaxed);
        assert_eq!(
            signature.de(1, 0),
            Some(if step < 2 { &b"999"[..] } else { &b"900"[..] })
        );
        assert_eq!(trailer.de(2, 1), None);
        Ok(match step {
            0 => {
                assert!(orders.iter().map(|s| s.seg_type()).eq(["HKIDN", "HKVVB"]));
                response(
                    "probe",
                    1,
                    1,
                    &format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:4+3920::Allowed:900'{}",
                        bank(4, 4)
                    ),
                )
            }
            1 => {
                assert_eq!(orders[0].seg_type(), "HKEND");
                response("probe", 2, 1, "HIRMG:2:2+0100::Closed'")
            }
            2 => {
                assert!(
                    orders
                        .iter()
                        .map(|s| s.seg_type())
                        .eq(["HKIDN", "HKVVB", "HKTAN"])
                );
                response(
                    "login",
                    1,
                    2,
                    "HIRMG:2:2+3060::Warnings'HIRMS:3:2:5+3955::Approve+0030::Required'HITAN:4:7:5+4++ref+Check app'",
                )
            }
            3 => {
                assert!(orders.iter().map(|s| s.seg_type()).eq(["HKTAN"]));
                assert_eq!(orders[0].de(0, 0), Some(b"S".as_slice()));
                assert_eq!(orders[0].de(4, 0), Some(b"ref".as_slice()));
                response("login", 2, 2, self.status)
            }
            _ => panic!("unexpected replay"),
        })
    }
}

/// Runs a cached-ID login and checks that failure never activates the dialog.
async fn login(status: &str) -> Result<Arc<Capabilities>, Error> {
    let peer = Peer {
        step: AtomicUsize::default(),
        status,
    };
    let mut client = Client::new(peer, config(Some("owned")));
    let LoginStep::ConfirmOnDevice(step) = client.login().await.expect("app challenge") else {
        panic!("missing challenge")
    };
    let result = match step.poll().await {
        Ok(LoginStep::Ready(caps)) => Ok(caps),
        Ok(_) => panic!("unexpected further challenge"),
        Err(error) => Err(error),
    };
    if result.is_err() {
        assert!(matches!(client.close().await, Err(Error::Poisoned)));
        assert_eq!(client.accounts().count(), 0);
    }
    result
}

/// Sparda announces replacement UPD on the status order without sending BPD.
/// Both reference conventions must preserve the unlisted-order policy.
#[tokio::test]
async fn replacement_upd_matches_its_announcement() {
    let status = concat!(
        "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+3050::Updated+0900::Approved+0020::OK'",
        "HIUPA:4:4:3+12345+1+0'HIUPD:5:6:3+01::280:10020030++12345+++Holder'",
        "HITAN:6:7:3+S++ref'",
    );
    let original = concat!(
        "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+0020::OK'HIRMS:4:2:4+3050::Updated'",
        "HIUPA:5:4:4+12345+1+0'HIUPD:6:6:4+01::280:10020030++12345+++Holder'",
        "HITAN:7:7:3+S++ref'",
    );
    for reply in [status, original] {
        for (mode, permission) in [
            (0, PermissionStatus::Forbidden),
            (1, PermissionStatus::CheckOnline),
        ] {
            let wire = reply.replace("+12345+1+0'", &format!("+12345+1+{mode}'"));
            let caps = login(&wire).await.expect("replacement UPD");
            let (id, _) = caps.accounts().next().expect("account");
            assert_eq!(caps.account_permission(id, "HKSAL"), Ok(permission));
        }
    }
    for wrong in [
        status.replace("HIUPA:4:4:3", "HIUPA:4:4:4"),
        "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+3050::Updated+0020::OK'HITAN:4:7:3+S++ref'".into(),
        status.replace("3050::", "3050:1:"),
        original
            .replace("HIUPA:5:4:4", "HIUPA:5:4:3")
            .replace("HIUPD:6:6:4", "HIUPD:6:6:3"),
    ] {
        assert!(login(&wrong).await.is_err(), "{wrong}");
    }
}

/// DKB binds the entire snapshot to the standalone `HKTAN`. Keep that
/// reference on indexed parameters and still check the pinned method.
#[tokio::test]
async fn status_bound_parameters_keep_their_references() {
    let status = format!(
        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3920::Allowed:900+0020::OK'\
         HITAN:4:7:3+S++ref'{}HIUPA:7:4:3+12345+1+0'\
         HIUPD:8:6:3+01::280:10020030++12345+++Holder'",
        bank(3, 5)
    );
    let caps = login(&status).await.expect("status snapshot");
    assert_eq!(
        caps.parameter("HITANS", 7).expect("method").reference(),
        Some(3)
    );
    assert_eq!(caps.allowed_functions(), Some([900].as_slice()));
    assert_eq!(caps.accounts().count(), 1);
    let approved = status
        .replace("0010", "3060::Warnings+0010")
        .replace("0020::", "0900::");
    login(&approved)
        .await
        .expect("approved login with warnings");
    for wrong in [
        status.replace("HIUPD:8:6:3", "HIUPD:8:6:4"),
        status.replace("HITANS:6:7:3", "HITANS:6:7:4"),
        status.replace("HIBPA:5:3:3", "HIBPA:5:3:4"),
        status.replace("HIUPA:7:4:3", "HIUPA:7:4:5"),
        status.replace("Allowed:900", "Allowed:901"),
        status.replace("Allowed:900", "Allowed:900:900"),
        status.replace("280:10020030+Bank", "280:10020031+Bank"),
        status.replace("0020::", "3956::"),
        status.replace("+S++", "+4++"),
    ] {
        assert!(login(&wrong).await.is_err(), "{wrong}");
    }
}

/// DKB acknowledges the login message and returns personalized parameters,
/// but reports only `0900` on the status order.
#[tokio::test]
async fn approval_with_acknowledged_personalized_login() {
    let status = concat!(
        "HIRMG:2:2+0010::Received'HIRMS:3:2:3+0900::Approved'",
        "HITAN:4:7:3+S++ref+'HIUPA:5:4:4+12345+0+0'",
    );
    login(status).await.expect("acknowledged login");
    for wrong in [
        status.replace("0010", "0940"),
        status.replace("0010", "0901"),
        status.replace("0900", "0090"),
        status.replace("0900", "0901"),
        status.replace("0900", "3913"),
        status.replace("0900::", "0900:1:"),
        status.replace("0900::", "3956::Pending+0900::"),
        status.replace("HIRMS:3:2:3", "HIRMS:3:2:4"),
        status.replace("S++ref+", "S++other+"),
        status.replace("S++ref+", "S++ref+New"),
        status.replace("S++ref+", "2++ref+"),
        status.replace("12345", "other"),
        status.replace("HIUPA:5:4:4+12345+0+0'", ""),
        status.replace("HIUPA:5:4:4+12345+0+0'", &bank(4, 5)),
    ] {
        assert!(login(&wrong).await.is_err(), "{wrong}");
    }
}

/// DKB summarizes a permitted-method warning on final login with `3060`.
#[tokio::test]
async fn method_warning_explains_login_summary() {
    let status = concat!(
        "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+0020::OK'",
        "HIRMS:4:2:4+3920::Allowed:900'HITAN:5:7:3+S++ref'HIUPA:6:4:4+12345+1+0'",
    );
    let caps = login(status).await.expect("explained warning");
    assert_eq!(caps.allowed_functions(), Some([900].as_slice()));
    for wrong in [
        "0940::Notice",
        "3920::Allowed:900+3999::Other",
        "3920::Allowed:998",
        "3920::Allowed:901",
    ] {
        assert!(
            login(&status.replace("3920::Allowed:900", wrong))
                .await
                .is_err()
        );
    }
}
