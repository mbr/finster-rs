//! Lists accounts and their booked balances on standard output.

use finster::{
    client::{Client, Error},
    transport::Transport,
};

/// Prints the product and account identifier even when balances are unavailable.
pub(super) async fn run<T: Transport>(client: &mut Client<T>) -> Result<(), Error> {
    let accounts: Vec<_> = client
        .accounts()
        .map(|(id, account)| {
            let identifier = account
                .iban
                .as_ref()
                .map(|iban| iban.as_str().to_owned())
                .or_else(|| {
                    account
                        .account
                        .as_ref()
                        .map(|national| match &national.subaccount {
                            Some(subaccount) => format!("{}/{}", national.number, subaccount),
                            None => national.number.clone(),
                        })
                });
            (*id, account.product.clone(), identifier)
        })
        .collect();
    if accounts.is_empty() {
        println!("The bank returned no accounts.");
    }
    for (index, (id, product, identifier)) in accounts.into_iter().enumerate() {
        print!(
            "{}. {}",
            index + 1,
            product.as_deref().unwrap_or("Account").escape_debug()
        );
        if let Some(identifier) = identifier {
            print!(" ({})", identifier.escape_debug());
        }
        println!();
        match super::session::headless::run(client.balance(&id)).await {
            Ok(balance) => println!("   Booked balance: {}", balance.booked),
            Err(Error::NotAllowed { codes }) if codes.is_empty() => {
                println!("   Balance unavailable: not permitted.")
            }
            Err(Error::NotSupported { codes }) if codes.is_empty() => {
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
        sync::atomic::{AtomicUsize, Ordering},
    };

    use finster::{client::login::LoginStep, dialog::DialogConfig, parse_message};
    use sec::Secret;

    use super::{Client, Error, Transport, run};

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
            assert!(matches!(client.login().await, Ok(LoginStep::Ready)));
            match (denial, run(&mut client).await) {
                (None, Ok(())) => (),
                (Some("9380"), Err(Error::NotAllowed { codes })) => {
                    assert_eq!(codes, ["9050", "9380"])
                }
                (Some("9185"), Err(Error::NotSupported { codes })) => {
                    assert_eq!(codes, ["9050", "9185"])
                }
                result => panic!("unexpected balance outcome: {result:?}"),
            }
            assert_eq!(calls.load(Ordering::Relaxed), 2);
        }
    }
}
