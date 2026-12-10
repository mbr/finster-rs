//! Exercises isolated TAN medium discovery during default login (PIN/TAN B.4.3.1.3).

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use finster::{
    client::{
        Client, Error,
        auth::{AuthError, integration::Authorization},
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
    /// The caller explicitly selects the second eligible name.
    Preferred,
    /// The bank requests approval during inventory discovery.
    ChallengedInventory,
    /// A legacy standalone inventory does not identify the security function.
    Legacy,
    /// The caller identifies a medium from the legacy standalone inventory.
    LegacyPreferred,
    /// A named cardless generator denotes the app, not the physical card.
    CardlessApp,
}

impl Case {
    /// Whether an exempt probe needs a follow-up inventory query.
    fn legacy(self) -> bool {
        matches!(
            self,
            Self::Legacy | Self::LegacyPreferred | Self::CardlessApp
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
            if matches!(self.case, Case::Ambiguous | Case::Preferred) {
                "+B:1:921:::::::::::Tablet"
            } else {
                ""
            }
        );
        let sync = if self.case.legacy() {
            format!("{SYNC_PREFIX}{BPD}{LEGACY_PARAMS}HISYN:11:4:5+new-system'")
        } else {
            format!("{SYNC_PREFIX}{BPD}HITABS:8:5:4+1+1+1'HISYN:9:4:5+new-system'")
        };
        let exempt_probe = format!(
            "{EXEMPT_PROBE}{BPD}{LEGACY_PARAMS}DIPINS:11:1:4+1'DIPAES:12:1:4+1'XITSTS:13:2:4+opaque'"
        );
        let closed = "HIRMG:2:2+0100::Closed'";
        let (id, reply_id, n, function, jobs, body): (_, _, _, _, &[&str], _) = match (
            call, self.case,
        ) {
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
            (4, Case::Unique | Case::Preferred)
            | (5, Case::LegacyPreferred | Case::CardlessApp) => (
                "0",
                "login",
                1,
                "921",
                &["HKIDN", "HKVVB", "HKTAN"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:5+3955::Approve in app'HITAN:4:7:5+4++ref+Approve login'",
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
            } else if self.case.preferred() {
                ("HKIDN", "Tablet")
            } else {
                ("HKIDN", "Phone")
            };
            assert_eq!(ident.de(2, 0), Some(b"new-system".as_slice()));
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

/// Closes discovery before starting named SCA or requesting a user selection.
#[tokio::test]
async fn named_login_uses_only_an_unchallenged_inventory_and_a_selected_medium() {
    for case in [
        Case::Unique,
        Case::Ambiguous,
        Case::Preferred,
        Case::ChallengedInventory,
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
        if case.preferred() {
            client
                .set_authorization(
                    Authorization::default().with_medium(Secret::new("Tablet".into())),
                )
                .expect("configure medium before login");
        }
        let err = client.login().await.expect_err("login must not complete");
        match (case, err) {
            (
                Case::Ambiguous | Case::Legacy,
                Error::Authorization(AuthError::MediumSelectionRequired { candidates }),
            ) => {
                let mut names: Vec<_> = candidates.iter().map(|s| s.reveal().as_str()).collect();
                names.sort_unstable();
                let expected: &[&str] = if case.legacy() {
                    &["Tablet"]
                } else {
                    &["Phone", "Tablet"]
                };
                assert_eq!(names, expected);
            }
            (
                Case::Unique | Case::Preferred | Case::LegacyPreferred | Case::CardlessApp,
                Error::Authorization(AuthError::HandlerUnavailable),
            ) => (),
            (Case::ChallengedInventory, Error::Authorization(AuthError::Unexpected(_))) => (),
            (_, other) => panic!("unexpected login error: {other:?}"),
        }
        assert!(matches!(client.close().await, Err(Error::State)));
        assert_eq!(
            peer.calls.load(Ordering::Relaxed),
            match case {
                Case::ChallengedInventory => 3,
                Case::Ambiguous => 4,
                Case::LegacyPreferred | Case::CardlessApp => 6,
                _ => 5,
            }
        );
    }
}
