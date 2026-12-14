//! Exercises isolated TAN medium discovery during default login (PIN/TAN B.4.3.1.3).

use std::{
    convert::Infallible,
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Waker},
};

use finster::{
    client::{
        Client, Error,
        auth::{AuthError, integration::Authorization},
        login::LoginStep,
    },
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};
use sec::Secret;

/// Acknowledges synchronization and advertises the user's security function.
const SYNC_PREFIX: &str = concat!(
    "HIRMG:2:2+0020::OK'HIRMS:3:2:3+0020::Identified'",
    "HIRMS:4:2:4+1040::New BPD+3920::Allowed:921'HIRMS:5:2:5+0020::Synchronized'",
);

/// Describes the bank and the decoupled method requiring a named medium.
const BPD: &str = concat!(
    "HIBPA:6:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
    "HITANS:7:7:4+1+1+1+N:N:0:921:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:2:N:N:00:2:N:9:2:15:3::J'",
);

/// Permits standalone inventory queries without a TAN in two older versions.
const LEGACY_PARAMS: &str =
    "HITABS:8:2:4+1+1+1'HITABS:9:4:4+1+1+1'HIPINS:10:1:4+1+1+0+:::::HKTAB:N'";

/// The probe completes with an exemption but without a medium inventory.
const EXEMPT_PROBE: &str = concat!(
    "HIRMG:2:2+0020::OK+3076::Exempt+3060::Warnings'HIRMS:3:2:3+0020::Identified'",
    "HIRMS:4:2:4+1040::New BPD+3920::Allowed:921'HITAN:5:7:5+4++noref+nochallenge'",
);

/// A legacy inventory cannot bind even its sole active name to method 921.
const LEGACY_LIST: &str =
    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'HITAB:4:4:3+0+A:1:::::::::::Tablet'";

/// Only status 1 is active; a bilateral entry also identifies its method.
const INVENTORY: &str = concat!(
    "HIRMG:2:2+0010::OK'HIRMS:3:2:5+0020::Media follow'HITAB:4:5:5+0",
    "+B:2:921:::::::::::Spare+B:1:920:::::::::::Other+B:1:921:::::::::::Phone",
);

/// Determines the inventory, caller preference and bank challenge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Case {
    /// A single eligible name can be selected automatically.
    Unique,
    /// Two eligible names require a caller preference.
    Ambiguous,
    /// Multiple entries share a name that cannot identify a device.
    Duplicate,
    /// The caller configured a designation absent from the returned inventory.
    Missing,
    /// The caller selects the second eligible name for an optional designation.
    Preferred,
    /// A user chooses a device and then independently declines login approval.
    Mediated,
    /// A named login permits only user-triggered status queries.
    Manual,
    /// A cached ID permits method and device discovery without synchronization.
    CachedManual,
    /// The bank requests approval during inventory discovery.
    ChallengedInventory,
    /// The exemption does not authorize a TAN-protected inventory order.
    ProtectedOrder,
    /// A legacy standalone inventory does not identify the security function.
    Legacy,
    /// The caller identifies a medium from the legacy standalone inventory.
    LegacyPreferred,
    /// A named cardless generator denotes the app, not the physical card.
    CardlessApp,
}

impl Case {
    /// Whether the probe returns the older standalone order parameters.
    fn legacy(self) -> bool {
        matches!(
            self,
            Self::Legacy | Self::LegacyPreferred | Self::CardlessApp | Self::ProtectedOrder
        )
    }

    /// Whether the caller requests the tablet by name.
    fn preferred(self) -> bool {
        matches!(self, Self::Preferred | Self::LegacyPreferred)
    }
}

/// Responds only to the exchanges allowed for the advertised inventory.
#[derive(Clone)]
struct Peer {
    /// Number of requests received, shared with the test.
    calls: Arc<AtomicUsize>,
    /// Script for the inventory and subsequent identification.
    case: Case,
}

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let inventory = format!(
            "{INVENTORY}{}'",
            if self.case == Case::Duplicate {
                "+B:1:921:::::::::::Phone"
            } else if matches!(
                self.case,
                Case::Ambiguous | Case::Preferred | Case::Mediated | Case::CachedManual
            ) {
                "+B:1:921:::::::::::Tablet"
            } else {
                ""
            }
        );
        let bpd = match self.case {
            Case::Manual | Case::CachedManual => BPD.replace(":15:3::J'", ":0:0::N'"),
            Case::Preferred => BPD.replace(":00:2:N:9", ":00:1:N:9"),
            _ => BPD.to_owned(),
        };
        let sync = if self.case.legacy() {
            format!("{SYNC_PREFIX}{BPD}{LEGACY_PARAMS}HISYN:11:4:5+new-system'")
        } else {
            format!("{SYNC_PREFIX}{bpd}HITABS:8:5:4+1+1+1'HISYN:9:4:5+new-system'")
        };
        let mut exempt_probe = format!(
            "{EXEMPT_PROBE}{BPD}{LEGACY_PARAMS}DIPINS:11:1:4+1'DIPAES:12:1:4+1'XITSTS:13:2:4+opaque'"
        );
        if self.case == Case::ProtectedOrder {
            exempt_probe = exempt_probe.replace("HKTAB:N", "HKTAB:J");
        }
        let discovery = format!(
            "HIRMG:2:2+0020::OK'HIRMS:3:2:3+0020::Identified'HIRMS:4:2:4+1040::New BPD+3920::Allowed:921'XITSTS:5:1:4+opaque'{bpd}"
        );
        let closed = "HIRMG:2:2+0100::Closed'";
        let (id, reply_id, n, function, jobs, body): (_, _, _, _, &[&str], _) = match (
            call, self.case,
        ) {
            (0, Case::CachedManual) => (
                "0",
                "permissions",
                1,
                "999",
                &["HKIDN", "HKVVB"],
                discovery.as_str(),
            ),
            (1, Case::CachedManual) => ("permissions", "permissions", 2, "999", &["HKEND"], closed),
            (0, _) => (
                "0",
                "sync",
                1,
                "999",
                &["HKIDN", "HKVVB", "HKSYN"],
                sync.as_str(),
            ),
            (1, _) => ("sync", "sync", 2, "999", &["HKEND"], closed),
            (2, Case::ChallengedInventory) => (
                "0",
                "media",
                1,
                "921",
                &["HKIDN", "HKVVB", "HKTAN"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:5+3955::Approve in app'HITAN:4:7:5+4++ref+Approve inventory'HITAB:5:5:5+0+B:1:921:::::::::::Phone'",
            ),
            (2, _) => (
                "0",
                "media",
                1,
                "921",
                &["HKIDN", "HKVVB", "HKTAN"],
                if self.case.legacy() {
                    exempt_probe.as_str()
                } else {
                    inventory.as_str()
                },
            ),
            (3, Case::CardlessApp) => (
                "media",
                "media",
                2,
                "921",
                &["HKTAB"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'HITAB:4:4:3+0+G:1:CARD:01:::::::::Reader+G:1:::::::::::Phone'",
            ),
            (3, case) if case.legacy() => ("media", "media", 2, "921", &["HKTAB"], LEGACY_LIST),
            (4, case) if case.legacy() => ("media", "media", 3, "921", &["HKEND"], closed),
            (3, _) => ("media", "media", 2, "921", &["HKEND"], closed),
            (
                4,
                Case::Unique | Case::Preferred | Case::Mediated | Case::Manual | Case::CachedManual,
            )
            | (5, Case::Legacy | Case::LegacyPreferred | Case::CardlessApp) => (
                "0",
                "login",
                1,
                "921",
                &["HKIDN", "HKVVB", "HKTAN"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:5+3955::Approve in app'HITAN:4:7:5+4++ref+Approve login'",
            ),
            (5, Case::Manual | Case::CachedManual) => (
                "login",
                "login",
                2,
                "921",
                &["HKTAN"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3956::Pending'HITAN:4:7:3+S++ref+nochallenge'",
            ),
            (6, Case::Manual | Case::CachedManual) => (
                "login",
                "login",
                3,
                "921",
                &["HKTAN"],
                concat!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Done'HITAN:4:7:3+S++ref'HIUPA:5:4:4+12345+4+0'",
                    "HIUPD:6:6:4+1234567::280:10020030++12345+1+EUR+Holder++Current++HKSAL:1'",
                ),
            ),
            _ => panic!("unexpected exchange {call} for {:?}", self.case),
        };
        let outer = parse_message(wire).expect("signed frame");
        let profile = if function == "999" { "1" } else { "2" };
        assert_eq!(outer[0].de(2, 0), Some(id.as_bytes()));
        assert_eq!(outer[0].de(3, 0), Some(n.to_string().as_bytes()));
        assert_eq!(outer[1].de(0, 1), Some(profile.as_bytes()));
        let inner =
            parse_message(outer[2].de(0, 0).expect("job container")).expect("signed orders");
        let [signature, orders @ .., trailer] = inner.as_slice() else {
            panic!("missing signature")
        };
        assert_eq!(
            (signature.seg_type(), trailer.seg_type()),
            ("HNSHK", "HNSHA")
        );
        assert_eq!(signature.de(1, 0), Some(function.as_bytes()));
        assert_eq!(trailer.de(2, 1), None);
        assert!(orders.iter().map(|s| s.seg_type()).eq(jobs.iter().copied()));
        if self.case == Case::CachedManual && jobs.first() == Some(&"HKIDN") {
            assert_eq!(orders[0].de(2, 0), Some(b"owned-system".as_slice()));
        }
        if jobs == ["HKTAN"] {
            let query = &orders[0];
            assert_eq!(query.version(), 7);
            assert_eq!(query.de(0, 0), Some(b"S".as_slice()));
            assert_eq!(query.de(4, 0), Some(b"ref".as_slice()));
            assert_eq!(query.de(5, 0), Some(b"N".as_slice()));
            assert!(query.deg(10).is_none());
        }
        if jobs == ["HKTAB"] {
            let query = &orders[0];
            assert_eq!((query.seg_num(), query.version()), (3, 4));
            assert_eq!(query.de(0, 0), Some(b"1".as_slice()));
            assert_eq!(query.de(1, 0), Some(b"A".as_slice()));
            assert!(query.deg(2).is_none());
        }
        if jobs == ["HKEND"] {
            assert_eq!(orders[0].de(0, 0), Some(id.as_bytes()));
        }
        if let [ident, prepare, tan] = orders
            && tan.seg_type() == "HKTAN"
        {
            let (order, name) = if call == 2 {
                assert_eq!(prepare.de(0, 0), Some(b"0".as_slice()));
                ("HKTAB", "noreference")
            } else if self.case.preferred()
                || matches!(
                    self.case,
                    Case::Legacy | Case::Mediated | Case::CachedManual
                )
            {
                ("HKIDN", "Tablet")
            } else {
                ("HKIDN", "Phone")
            };
            if self.case != Case::CachedManual {
                assert_eq!(ident.de(2, 0), Some(b"new-system".as_slice()));
            }
            assert_eq!((tan.seg_num(), tan.version()), (5, 7));
            assert_eq!(tan.de(0, 0), Some(b"4".as_slice()));
            assert_eq!(tan.de(1, 0), Some(order.as_bytes()));
            assert_eq!(tan.de(10, 0), Some(name.as_bytes()));
        }
        let last = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+{reply_id}+{n}+{reply_id}:{n}'HNVSK:998:3+PIN:{profile}+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{last}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Checks the displayed choices before selecting the tablet after probe close.
async fn choose_tablet<'a>(step: LoginStep<'a, Peer>, peer: &Peer) -> LoginStep<'a, Peer> {
    let LoginStep::ChooseDevice(choice) = step else {
        panic!("expected a device choice")
    };
    assert_eq!(peer.calls.load(Ordering::Relaxed), 4);
    let names: Vec<_> = choice
        .candidates()
        .iter()
        .map(|name| name.reveal().as_str())
        .collect();
    assert_eq!(names, ["Phone", "Tablet"]);
    choice.select(1).await.expect("choose tablet")
}

/// No query reuses confirmation from device selection or a previous query.
#[tokio::test]
async fn manual_login_requests_confirmation_even_after_pending() {
    for (case, retry) in [
        (Case::Manual, false),
        (Case::Manual, true),
        (Case::CachedManual, true),
    ] {
        let peer = Peer {
            case,
            calls: Arc::default(),
        };
        let mut client = Client::new(
            peer.clone(),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: (case == Case::CachedManual).then(|| "owned-system".into()),
            },
        );
        let step = client.login().await.expect("start login");
        let step = if case == Case::CachedManual {
            choose_tablet(step, &peer).await
        } else {
            step
        };
        let LoginStep::ConfirmOnDevice(first) = step else {
            panic!("expected approval")
        };
        assert!(first.manual());
        assert_eq!(
            first
                .details()
                .challenge
                .as_ref()
                .expect("challenge")
                .reveal(),
            "Approve login"
        );
        assert_eq!(peer.calls.load(Ordering::Relaxed), 5);
        let LoginStep::ConfirmOnDevice(next) = first.poll().await.expect("pending response") else {
            panic!("expected another status step")
        };
        assert!(next.manual());
        assert!(next.details().challenge.is_none());
        assert_eq!(peer.calls.load(Ordering::Relaxed), 6);
        if retry {
            assert!(matches!(
                next.poll().await.expect("bank acknowledged approval"),
                LoginStep::Ready(_)
            ));
            let id = if case == Case::CachedManual {
                "owned-system"
            } else {
                "new-system"
            };
            assert_eq!(client.system_id(), Some(id));
            assert_eq!(
                client
                    .accounts()
                    .map(|(_, row)| row.product.as_deref())
                    .collect::<Vec<_>>(),
                [Some("Current")]
            );
        } else {
            drop(next);
            assert!(matches!(client.login().await, Err(Error::Poisoned)));
            assert!(matches!(client.close().await, Err(Error::Poisoned)));
        }
        assert_eq!(
            peer.calls.load(Ordering::Relaxed),
            if retry { 7 } else { 6 }
        );
    }
}

/// Headless login may resolve a sole app without a method slot, but not
/// override a configured name or skip the actual approval challenge.
#[tokio::test]
async fn headless_login_selects_only_a_single_eligible_device() {
    for (case, preference, expected) in [
        (Case::Unique, None, Ok(5)),
        (Case::CardlessApp, None, Ok(6)),
        (Case::Legacy, None, Ok(6)),
        (Case::Preferred, Some("Tablet"), Ok(5)),
        (Case::Ambiguous, None, Err(4)),
        (Case::Duplicate, None, Err(4)),
        (Case::Duplicate, Some("Phone"), Err(4)),
        (Case::Missing, Some("Stale"), Err(4)),
        (Case::CardlessApp, Some("Stale"), Err(5)),
    ] {
        let peer = Peer {
            case,
            calls: Arc::default(),
        };
        let mut client = Client::new(
            peer.clone(),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: None,
            },
        );
        let mut auth = Authorization::headless();
        if let Some(name) = preference {
            auth = auth.with_medium(Secret::new(name.into()));
        }
        client
            .set_authorization(auth)
            .expect("configure authorization");
        match (expected, client.login().await) {
            (Ok(calls), Ok(LoginStep::ConfirmOnDevice(step))) => {
                assert!(!step.manual());
                assert_eq!(peer.calls.load(Ordering::Relaxed), calls);
            }
            (
                Err(calls),
                Err(Error::Authorization(AuthError::MediumSelectionRequired { candidates })),
            ) => {
                assert!(!candidates.is_empty());
                assert_eq!(peer.calls.load(Ordering::Relaxed), calls);
            }
            _ => panic!("unexpected headless login result for {case:?}"),
        }
    }
}

/// Closes discovery before starting named SCA or requesting a user selection.
#[tokio::test]
async fn named_login_uses_only_an_unchallenged_inventory_and_a_selected_medium() {
    for case in [
        Case::Unique,
        Case::Ambiguous,
        Case::Duplicate,
        Case::Missing,
        Case::Preferred,
        Case::Mediated,
        Case::ChallengedInventory,
        Case::ProtectedOrder,
        Case::Legacy,
        Case::LegacyPreferred,
        Case::CardlessApp,
    ] {
        let peer = Peer {
            case,
            calls: Arc::default(),
        };
        let mut client = Client::new(
            peer.clone(),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: None,
            },
        );
        if case.preferred() || case == Case::Missing {
            let name = if case == Case::Missing {
                "Missing"
            } else {
                "Tablet"
            };
            client
                .set_authorization(Authorization::default().with_medium(Secret::new(name.into())))
                .expect("configure medium before login");
        }
        match (case, client.login().await) {
            (
                Case::Ambiguous | Case::Duplicate | Case::Legacy,
                Ok(LoginStep::ChooseDevice(step)),
            ) => {
                let names: Vec<_> = step
                    .candidates()
                    .iter()
                    .map(|s| s.reveal().as_str())
                    .collect();
                let expected: &[&str] = match case {
                    Case::Legacy => &["Tablet"],
                    Case::Duplicate => &["Phone", "Phone"],
                    _ => &["Phone", "Tablet"],
                };
                assert_eq!(names, expected);
                if case == Case::Legacy {
                    drop(step);
                } else {
                    let index = if case == Case::Duplicate {
                        0
                    } else {
                        names.len()
                    };
                    assert!(matches!(
                        step.select(index).await,
                        Err(Error::Authorization(
                            AuthError::MediumSelectionRequired { .. }
                        ))
                    ));
                }
            }
            (
                Case::Missing,
                Err(Error::Authorization(AuthError::MediumSelectionRequired { .. })),
            ) => (),
            (Case::ChallengedInventory, Err(Error::Authorization(AuthError::Unexpected(_))))
            | (Case::ProtectedOrder, Err(Error::Authorization(AuthError::Unsupported(_)))) => (),
            (
                Case::Unique
                | Case::Preferred
                | Case::LegacyPreferred
                | Case::CardlessApp
                | Case::Mediated,
                Ok(step),
            ) => {
                let step = if case == Case::Mediated {
                    choose_tablet(step, &peer).await
                } else if case == Case::CardlessApp {
                    let LoginStep::ChooseDevice(choice) = step else {
                        panic!("cardless app requires an explicit selection")
                    };
                    assert_eq!(choice.candidates().len(), 1);
                    assert_eq!(choice.candidates()[0].reveal(), "Phone");
                    choice.select(0).await.expect("choose the app")
                } else {
                    step
                };
                let LoginStep::ConfirmOnDevice(status) = step else {
                    panic!("expected confirmation")
                };
                assert_eq!(
                    status
                        .details()
                        .challenge
                        .as_ref()
                        .expect("challenge")
                        .reveal(),
                    "Approve login"
                );
                assert!(!status.manual());
                assert_eq!(status.delay().as_secs(), 15);
                if case == Case::Unique {
                    let mut delayed = std::pin::pin!(status.poll());
                    assert!(
                        delayed
                            .as_mut()
                            .poll(&mut Context::from_waker(Waker::noop()))
                            .is_pending()
                    );
                } else {
                    drop(status);
                }
            }
            _ => panic!("unexpected login result for {case:?}"),
        }
        assert!(matches!(client.login().await, Err(Error::Poisoned)));
        assert!(matches!(client.close().await, Err(Error::Poisoned)));
        assert_eq!(
            peer.calls.load(Ordering::Relaxed),
            match case {
                Case::ChallengedInventory | Case::ProtectedOrder => 3,
                Case::Ambiguous | Case::Duplicate | Case::Missing => 4,
                Case::LegacyPreferred | Case::CardlessApp => 6,
                _ => 5,
            }
        );
    }
}
