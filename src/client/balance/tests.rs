//! Scripted single-account enquiries. The peer checks the signed order bytes
//! before advancing its page, so an incorrect layout cannot pass by decoding
//! a canned response in isolation.

use std::convert::Infallible;

use sec::Secret;

use crate::{client::Client, dialog::DialogConfig, parse_message, transport::Transport};

/// Returns a locally framed PIN/TAN response, without network I/O.
fn response(number: u16, body: &str) -> Vec<u8> {
    let trailer = body.matches('\'').count() + 2;
    let tail = format!(
        "+300+4711+{number}+4711:{number}'HNVSK:998:3+PIN:1+998+1+1::2+1:20250101:120000+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:user:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{number}'",
        body.len()
    );
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Advertises just the tested layout and answers the exact selected account.
struct Peer(u16);

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let envelope = parse_message(request).expect("valid request frame");
        let inner =
            parse_message(envelope[2].de(0, 0).expect("signed container")).expect("inner frame");
        let v = self.0;
        let n = std::str::from_utf8(envelope[0].de(3, 0).expect("sequence"))
            .expect("ASCII")
            .parse()
            .expect("number");
        let account = if v == 6 {
            "00123::280:10020030"
        } else {
            "::00123::280:10020030"
        };
        let status = "HIRMG:2:2+0010::OK'";
        let body = match n {
            1 => {
                assert_eq!(inner[2].seg_type(), "HKVVB");
                assert_eq!(
                    (inner[2].de(0, 0), inner[2].de(1, 0)),
                    (Some(b"0".as_slice()), Some(b"0".as_slice()))
                );
                let extra = if v == 8 { "+N" } else { "" };
                format!(
                    "{status}HIBPA:3:3:4+17+280:10020030+Bank+1+1+300'HISALS:4:{v}:4+1+1+0{extra}'HIPINS:5:1:4+1+1+0+:::::HKSAL:N'HIUPA:6:4:4+user+0+1'HIUPD:7:6:4+00123::280:10020030++user+1+EUR+Holder'"
                )
            }
            2 | 3 => {
                let job = &inner[1];
                assert_eq!(
                    (job.seg_type(), job.version(), job.seg_num()),
                    ("HKSAL", v, 3)
                );
                assert_eq!(job.de(1, 0), Some(b"N".as_slice()));
                assert_eq!(
                    job.de(0, if v == 6 { 0 } else { 2 }),
                    Some(b"00123".as_slice())
                );
                if n == 2 && v == 8 {
                    format!("{status}HIRMS:3:2:3+3040::More:next?+page'")
                } else {
                    if v == 8 {
                        assert_eq!(job.de(3, 0), Some(b"next+page".as_slice()));
                    } else {
                        assert_eq!(n, 2);
                    }
                    let extra = if v == 8 { "++++++++4,01:EUR" } else { "" };
                    format!(
                        "{status}HIRMS:3:2:3+0020::OK'HISAL:4:{v}:3+{account}+Checking+EUR+D:12,07:EUR:20250201{extra}'"
                    )
                }
            }
            _ => panic!("unexpected retry"),
        };
        Ok(response(n, &body))
    }
}

/// Version six is domestic; version eight follows the returned continuation
/// and preserves attachment data. Unlisted jobs are online decisions here.
#[tokio::test]
async fn negotiated_layout_controls_the_exchange_and_result() {
    for version in [6, 8] {
        let mut client = Client::new(
            Peer(version),
            DialogConfig {
                bank_code: "10020030".into(),
                pin: Secret::new("12345".into()),
                user_id: "user".into(),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("initialized dialog"),
            crate::client::login::LoginStep::Ready(_)
        ));
        assert_eq!(
            (
                client.capabilities().bpd_version(),
                client.capabilities().upd_version()
            ),
            (17, 0)
        );
        let id = *client.accounts().next().expect("account").0;
        let report = client.balance(&id).await.expect("complete balance");
        assert_eq!(report.booked.to_string(), "-12.07 EUR");
        assert_eq!(report.booked.as_of.date, jiff::civil::date(2025, 2, 1));
        assert_eq!(
            report.attachable.map(|a| a.value.coefficient()),
            (version == 8).then_some(401)
        );
    }
}
