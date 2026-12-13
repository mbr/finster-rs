//! Exercises automatic method selection and single-use business approval.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Waker},
};

use finster::{
    client::{Client, Error, auth::AuthError, login::LoginStep, operation::Step},
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};
use sec::Secret;

/// The synchronization both assigns a system ID and advertises a user method.
const SYNC: &str = concat!(
    "HIRMG:2:2+0020::OK+3075::Method information+3060::Warnings'",
    "HIRMS:3:2:3+0020::Identified'",
    "HIRMS:4:2:4+1040::New BPD+3920::Allowed:920:921+0940::Parameters follow'",
    "HIRMS:5:2:5+0020::Synchronized'",
    "HIBPA:6:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
    "HITANS:7:6:4+1+1+1+N:N:0:921:2:ID:::Other:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'",
    "HITANS:8:7:4+1+1+1+N:N:0:920:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N:1'",
    "HISALS:9:7:4+1+1+1'HIPINS:10:1:4+1+1+0+:::::HKSAL:J'",
    "HISYN:11:4:5+new-system'",
);

/// The business dialog grants balance access but requires a process-4 order.
const INIT: &str = concat!(
    "HIRMG:2:2+0020::OK+3076::Exempt+3060::Warnings'HIRMS:3:2:3+0020::Identified'",
    "HIRMS:4:2:4+1040::New BPD+3920::Allowed:920:921+0940::Info+1050::New UPD+3020::Corrected'",
    "HITAN:5:7:5+4++noref+nochallenge'HIUPA:6:4:4+12345+4+0'",
    "HIUPD:7:6:4+1234567::280:10020030++12345+1+EUR+Holder++Current++HKSAL:1'",
    "HIUPD:8:6:4+1234568::280:10020030++12345+1+EUR+Holder++Savings++HKSAL:1'",
);

/// A balance may be released only after the referenced exemption is accepted.
const BALANCE: &str = concat!(
    "HIRMG:2:2+0010::OK'HIRMS:3:2:4+3076::Exempt'HITAN:4:7:4+4++noref+nochallenge'",
    "HIRMS:5:2:3+0020::Executed'HISAL:6:7:3+::1234567::280:10020030+Current+EUR+C:17,52:EUR:20240531'",
);

/// Accepts only the requested operations and one standalone TAN submission.
struct Peer {
    /// Number of requests signed and sent by the client.
    calls: Arc<AtomicUsize>,
    /// Challenges initialization instead of granting the login exemption.
    challenge_login: bool,
}

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        if call == 5 {
            tokio::task::yield_now().await;
        }
        let (id, reply_id, n, function, jobs, body): (_, _, _, _, &[&str], _) = match call {
            0 => ("0", "sync", 1, "999", &["HKIDN", "HKVVB", "HKSYN"], SYNC),
            1 => (
                "sync",
                "sync",
                2,
                "999",
                &["HKEND"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0100::Closed'",
            ),
            2 => (
                "0",
                "jobs",
                1,
                "920",
                &["HKIDN", "HKVVB", "HKTAN"],
                if self.challenge_login {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:5+0030::Approve'HITAN:4:7:5+4++ref+Approve login'"
                } else {
                    INIT
                },
            ),
            3 if !self.challenge_login => ("jobs", "jobs", 2, "920", &["HKSAL", "HKTAN"], BALANCE),
            4 if !self.challenge_login => (
                "jobs",
                "jobs",
                3,
                "920",
                &["HKSAL", "HKTAN"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:4+0030::Approve'HITAN:4:7:4+4++ref+Approve enquiry'",
            ),
            5 if !self.challenge_login => (
                "jobs",
                "jobs",
                4,
                "920",
                &["HKTAN"],
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+2++ref'HISAL:5:7:3+::1234567::280:10020030+Current+EUR+C:18,52:EUR:20240531'",
            ),
            _ => panic!("unexpected exchange after challenge"),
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
        assert_eq!(signature.de(1, 0), Some(function.as_bytes()));
        assert_eq!(trailer.de(2, 1), (call == 5).then_some(&b"123456"[..]));
        assert!(orders.iter().map(|s| s.seg_type()).eq(jobs.iter().copied()));
        if call == 1 {
            assert_eq!(orders[0].de(0, 0), Some(id.as_bytes()));
        }
        if call == 2 {
            assert_eq!(orders[0].de(2, 0), Some(b"new-system".as_slice()));
            assert_eq!(orders[1].de(0, 0), Some(b"3".as_slice()));
            assert_eq!(orders[1].de(1, 0), Some(b"0".as_slice()));
        }
        if let Some(tan) = orders.last().filter(|s| s.seg_type() == "HKTAN") {
            assert_eq!(tan.version(), 7);
            if call == 5 {
                assert_eq!(tan.de(0, 0), Some(&b"2"[..]));
                assert_eq!(tan.de(4, 0), Some(&b"ref"[..]));
            } else {
                assert_eq!(tan.de(0, 0), Some(b"4".as_slice()));
                assert_eq!(tan.de(1, 0), Some(jobs[0].as_bytes()));
            }
        }
        let last = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+{reply_id}+{n}+{reply_id}:{n}'HNVSK:998:3+PIN:{profile}+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{last}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// A logged-in client whose second balance enquiry will require a TAN.
async fn logged_in(calls: &Arc<AtomicUsize>) -> Client<Peer> {
    let mut client = Client::new(
        Peer {
            calls: calls.clone(),
            challenge_login: false,
        },
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: None,
        },
    );
    assert!(matches!(
        client.login().await.expect("login"),
        LoginStep::Ready(_)
    ));
    client
}

/// Dropping the step, the unpolled answer or an in-flight reply logs once and
/// blocks the next call without sending any further messages.
#[tokio::test]
async fn unfinished_authorization_poisons_the_client() {
    for phase in 0..3 {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut client = logged_in(&calls).await;
        let id = *client.accounts().next().expect("account").0;
        client.balance(&id).await.expect("exemption");
        let Step::EnterTan(request) = client.balance(&id).start().await.expect("enquiry") else {
            panic!("missing challenge");
        };
        let errors = Arc::new(AtomicUsize::new(0));
        let count = errors.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::ERROR)
            .with_writer(move || {
                count.fetch_add(1, Ordering::Relaxed);
                std::io::sink()
            })
            .finish();
        tracing::subscriber::with_default(subscriber, || match phase {
            0 => drop(request),
            1 => drop(request.submit(Secret::new("123456".into()))),
            _ => {
                let mut answer = std::pin::pin!(request.submit(Secret::new("123456".into())));
                assert!(
                    answer
                        .as_mut()
                        .poll(&mut Context::from_waker(Waker::noop()))
                        .is_pending()
                );
            }
        });
        assert_eq!(errors.load(Ordering::Relaxed), 1);
        assert!(matches!(client.balance(&id).await, Err(Error::Poisoned)));
        assert!(matches!(client.close().await, Err(Error::Poisoned)));
        assert_eq!(
            calls.load(Ordering::Relaxed),
            if phase == 2 { 6 } else { 5 }
        );
    }
}

/// A challenge can interrupt the same operation that previously ran unattended.
#[tokio::test]
async fn balance_resumes_with_a_typed_result_and_no_second_enquiry() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut client = logged_in(&calls).await;
    let id = *client.accounts().next().expect("account").0;
    let Step::Complete(first) = client.balance(&id).start().await.expect("exemption") else {
        panic!("unexpected challenge");
    };
    assert_eq!(first.booked.to_string(), "17.52 EUR");
    let Step::EnterTan(request) = client.balance(&id).start().await.expect("enquiry") else {
        panic!("missing challenge");
    };
    assert_eq!(
        request.details().challenge.as_ref().expect("text").reveal(),
        "Approve enquiry"
    );
    assert_eq!(calls.load(Ordering::Relaxed), 5);
    let Step::Complete(second) = request
        .submit(Secret::new("123456".into()))
        .await
        .expect("approval")
    else {
        panic!("unexpected challenge");
    };
    assert_eq!(second.booked.to_string(), "18.52 EUR");
    assert_eq!(calls.load(Ordering::Relaxed), 6);
}

/// Accepts exemptions with the synchronized method but never answers a challenge.
#[tokio::test]
async fn sync_method_serves_exempt_orders_and_stops_on_challenge() {
    for challenge_login in [false, true] {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut client = Client::new(
            Peer {
                calls: calls.clone(),
                challenge_login,
            },
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: None,
            },
        );
        if challenge_login {
            let LoginStep::EnterTan(step) = client.login().await.expect("login needs approval")
            else {
                panic!("expected a TAN prompt")
            };
            assert_eq!(
                step.details().challenge.as_ref().expect("prompt").reveal(),
                "Approve login"
            );
            drop(step);
        } else {
            assert!(matches!(
                client.login().await.expect("exempt login"),
                LoginStep::Ready(_)
            ));
            let id = *client.accounts().next().expect("authenticated account").0;
            assert_eq!(
                client
                    .balance(&id)
                    .await
                    .expect("exempt balance")
                    .booked
                    .to_string(),
                "17.52 EUR"
            );
            let err = client
                .balance(&id)
                .await
                .expect_err("next balance needs approval");
            assert!(
                matches!(err, Error::Authorization(AuthError::InteractionRequired)),
                "{err:?}"
            );
        }
        assert!(matches!(client.login().await, Err(Error::Poisoned)));
        assert!(matches!(client.close().await, Err(Error::Poisoned)));
        assert_eq!(
            calls.load(Ordering::Relaxed),
            if challenge_login { 3 } else { 5 }
        );
    }
}
