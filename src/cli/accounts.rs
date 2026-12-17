//! Lists accounts and their booked balances on standard output.

use finster::{
    client::{Client, Error},
    transport::Transport,
};

/// Prints the product and account identifier even when balances are unavailable.
pub(super) async fn run<T: Transport>(client: &mut Client<T>) -> Result<(), Error> {
    let caps = client.capabilities().clone();
    let mut accounts = caps.accounts().peekable();
    if accounts.peek().is_none() {
        println!("The bank returned no accounts.");
    }
    for (index, (id, account)) in accounts.enumerate() {
        let product = account.product.as_deref().unwrap_or("Account");
        print!("{}. {}", index + 1, product.escape_debug());
        if let Some(iban) = &account.iban {
            print!(" ({})", iban.as_str().escape_debug());
        } else if let Some(national) = &account.account {
            print!(" ({}", national.number.escape_debug());
            if let Some(subaccount) = &national.subaccount {
                print!("/{}", subaccount.escape_debug());
            }
            print!(")");
        }
        println!();
        match super::session::headless::run(client.balance(id)).await {
            Ok(balance) => println!("   Booked balance: {}", balance.booked),
            Err(Error::NotAllowed { feedback }) if feedback.is_empty() => {
                println!("   Balance unavailable: not permitted.")
            }
            Err(Error::NotSupported { feedback }) if feedback.is_empty() => {
                println!("   Balance unavailable: not supported.")
            }
            Err(error) => return Err(error),
        }
        println!();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::{
            Arc, Mutex,
            atomic::{AtomicUsize, Ordering},
        },
    };

    use finster::{client::login::LoginStep, dialog::DialogConfig, parse_message};
    use sec::Secret;

    use super::{Client, Error, Transport, run};
    use crate::session::headless::write_feedback;

    /// Prohibits the first balance locally or rejects it on submission.
    struct Peer<'a> {
        /// Number of requests including identification.
        calls: &'a AtomicUsize,
        /// Bank rejection code, absent for a local prohibition.
        denial: Option<&'static str>,
    }

    impl Transport for Peer<'_> {
        type Error = Infallible;

        async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
            let outer = parse_message(request).expect("message");
            let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("orders");
            let body = match n {
                1 => {
                    assert_eq!(inner[1].seg_type(), "HKIDN");
                    let job = if self.denial.is_some() {
                        "HKSAL"
                    } else {
                        "HKKAZ"
                    };
                    format!(
                        "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1+300'\
                         HISALS:4:6:4+1+1+0'HIPINS:5:1:4+1+1+0+:::::HKSAL:N'\
                         HIUPA:6:4:4+user+4+0'\
                         HIUPD:7:6:4+001::280:10020030++user+1+EUR+Holder++First++{job}:1'\
                         HIUPD:8:6:4+002::280:10020030++user+1+EUR+Holder++Second++HKSAL:1'"
                    )
                }
                2 => {
                    assert_eq!(inner[1].seg_type(), "HKSAL");
                    let account = inner[1].de(0, 0).expect("account");
                    if let Some(code) = self.denial {
                        assert_eq!(account, b"001");
                        format!("HIRMG:2:2+9050::Rejected'HIRMS:3:2:3+{code}::Denied'")
                    } else {
                        assert_eq!(account, b"002");
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'\
                         HISAL:4:6:3+002::280:10020030+Second+EUR+C:12,07:EUR:20250201'"
                            .into()
                    }
                }
                _ => panic!("unexpected follow-up"),
            };
            let trailer = body.matches('\'').count() + 2;
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20250101:120000+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:user:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
                body.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Local decisions leave the next account usable; bank errors must surface.
    #[tokio::test]
    async fn only_skips_local_balance_denials() {
        for denial in [None, Some("9380"), Some("9185")] {
            let calls = AtomicUsize::default();
            let mut client = Client::new(
                Peer {
                    calls: &calls,
                    denial,
                },
                DialogConfig {
                    bank_code: "10020030".into(),
                    user_id: "user".into(),
                    pin: Secret::new("test".into()),
                    system_id: Some("2".into()),
                },
            );
            let output = Arc::new(Mutex::new(Vec::new()));
            let sink = output.clone();
            client.on_feedback(move |entries| {
                write_feedback(&mut *sink.lock().expect("output"), entries).expect("feedback");
            });
            assert!(matches!(client.login().await, Ok(LoginStep::Ready(_))));
            match (denial, run(&mut client).await) {
                (None, Ok(())) => (),
                (Some(code @ "9380"), Err(Error::NotAllowed { feedback }))
                | (Some(code @ "9185"), Err(Error::NotSupported { feedback })) => {
                    assert!(
                        feedback
                            .iter()
                            .map(|f| f.entry.message.code())
                            .eq(["9050", code])
                    );
                }
                result => panic!("unexpected balance outcome: {result:?}"),
            }
            assert_eq!(calls.load(Ordering::Relaxed), 2);
            let expected = match denial {
                Some(code) => {
                    format!("Bank 9050: \"Rejected\"\nBank {code} (segment 3): \"Denied\"\n")
                }
                None => "Bank 0010: \"OK\"\nBank 0020 (segment 3): \"Executed\"\n".to_owned(),
            };
            assert_eq!(
                *output.lock().expect("output"),
                format!("Bank 0010: \"OK\"\n{expected}").as_bytes()
            );
        }
    }
}
