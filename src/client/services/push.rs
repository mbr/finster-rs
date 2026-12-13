//! Manages registered push installations over FinTS, independently of delivery.

use std::collections::HashSet;

use sec::Secret;

use super::{check_unpaged, next_page, records, single_record, status_only};
use crate::{
    client::{Client, Error, operation::Operation},
    field::extensions::push::Product,
    segments::{
        SegmentPayload,
        hi::{Hiprb1, Hiprbs1, Hiprls1, Hipua1, Hipuas1, Hipur1, Hipurs1},
        hk::{Hkprb1, Hkprl1, Hkpua1, Hkpur1},
    },
    transport::Transport,
};

/// Describes optional product metadata to replace along with registered services.
#[derive(Clone, Debug, Default)]
pub struct PushProductChanges {
    /// User-facing product name, not a DK registration number.
    pub name: Option<String>,
    /// Installed product version.
    pub version: Option<String>,
    /// Manufacturer's name.
    pub manufacturer: Option<String>,
}

/// Checks that a registration set contains only distinct advertised services.
fn offered(parameters: &Hipurs1, services: &[String]) -> bool {
    let mut seen = HashSet::new();
    services.len() <= 99
        && services.iter().all(|service| {
            service != "HKTAN" && parameters.services.contains(service) && seen.insert(service)
        })
}

/// Checks that a reply confirms precisely the requested set, ignoring order.
fn confirms(requested: &[String], confirmed: &[String]) -> bool {
    requested.len() == confirmed.len() && requested.iter().all(|code| confirmed.contains(code))
}

impl<T: Transport> Client<T> {
    /// Reads the selected BPD layout, including its job-specific constraints.
    fn push_parameters<P: SegmentPayload>(&self) -> Result<P, Error> {
        self.capabilities()
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported(P::TYPE))?
            .decode_as()
            .map_err(Error::Decode)
    }

    /// Checks the user-wide permission and selects the management job version.
    fn push_job(&self, job: &'static str) -> Result<(), Error> {
        self.capabilities().check_general(job)?;
        self.version(job, &[1])?;
        Ok(())
    }

    /// Registers an installation and returns its bearer token and expiry.
    pub fn register_push(
        &mut self,
        product: Product,
        services: Vec<String>,
    ) -> Operation<impl Future<Output = Result<Hipur1, Error>>> {
        self.steps.clone().run(async move {
            self.push_job("HKPUR")?;
            if !self.capabilities().general_listed("HKPUR") {
                return Err(Error::Unsupported("HKPUR not offered in UPD"));
            }
            let bpd = self.push_parameters::<Hipurs1>()?;
            if services.is_empty() || !offered(&bpd, &services) {
                return Err(Error::Unsupported("push registration services"));
            }
            let response = self
                .exchange(Hkpur1 {
                    product,
                    services: services.clone(),
                })
                .await?;
            check_unpaged(&response)?;
            let reply = single_record::<Hipur1>(&response)?;
            if !confirms(&services, &reply.services) {
                return Err(Error::Protocol("unexpected registered services"));
            }
            Ok(reply)
        })
    }

    /// Replaces all services and optionally updates the installation metadata.
    ///
    /// Supply the current service set to refresh the token without changing
    /// subscriptions. An empty set removes the registration and its token.
    pub fn change_push_services(
        &mut self,
        system_name: String,
        token: Secret<String>,
        changes: PushProductChanges,
        services: Vec<String>,
    ) -> Operation<impl Future<Output = Result<Hipua1, Error>>> {
        self.steps.clone().run(async move {
            self.push_job("HKPUA")?;
            self.push_parameters::<Hipuas1>()?;
            if self.capabilities().tan_required("HKPUA")? != Some(false) {
                return Err(Error::Unsupported(
                    "push update requires a non-TAN HIPINS rule",
                ));
            }
            let bpd = self.push_parameters::<Hipurs1>()?;
            if !offered(&bpd, &services) {
                return Err(Error::Unsupported("push replacement services"));
            }
            let request = Hkpua1 {
                system_name,
                token,
                services: services.clone(),
                name: changes.name,
                version: changes.version,
                manufacturer: changes.manufacturer,
            };
            let response = self.exchange(request).await?;
            check_unpaged(&response)?;
            let reply = single_record::<Hipua1>(&response)?;
            let confirmed = match &reply {
                Hipua1::Deregistered => services.is_empty(),
                Hipua1::Registered(state) => confirms(&services, &state.services),
            };
            if !confirmed {
                return Err(Error::Protocol("unexpected push registration state"));
            }
            Ok(reply)
        })
    }

    /// Lists the user's registered installations across all response pages.
    pub fn registered_push_products(
        &mut self,
        page_size: Option<u16>,
    ) -> Operation<impl Future<Output = Result<Vec<Product>, Error>>> {
        self.steps.clone().run(async move {
            self.push_job("HKPRB")?;
            let bpd = self.push_parameters::<Hiprbs1>()?;
            if page_size.is_some_and(|size| !bpd.allow_max_entries || !(1..=9999).contains(&size)) {
                return Err(Error::Unsupported("push registry page size"));
            }
            let mut products = Vec::new();
            let mut continuation = None;
            let mut seen = HashSet::new();
            loop {
                let response = self
                    .exchange(Hkprb1 {
                        max_entries: page_size,
                        continuation,
                    })
                    .await?;
                let page = records::<Hiprb1>(&response)?;
                continuation = next_page(&response, &mut seen)?;
                let no_data = response.codes.iter().any(|c| c.message.code() == "3010");
                if page.is_empty() != no_data || (no_data && continuation.is_some()) {
                    return Err(Error::Protocol("inconsistent push registry records"));
                }
                products.extend(page.into_iter().map(|row| row.product));
                if continuation.is_none() {
                    break;
                }
            }
            Ok(products)
        })
    }

    /// Requests removal by installation name and requires a bank acknowledgment.
    pub fn deregister_push_product(
        &mut self,
        system_name: String,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            self.push_job("HKPRL")?;
            self.push_parameters::<Hiprls1>()?;
            if self.capabilities().tan_required("HKPRL")? != Some(true) {
                return Err(Error::Unsupported("push deregistration requires TAN"));
            }
            status_only(&self.exchange(Hkprl1 { system_name }).await?)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{PushProductChanges, confirms, offered};
    use crate::{
        client::{Client, Error},
        dialog::DialogConfig,
        parse_message,
        segments::{
            hi::{Hipur1, Hipurs1},
            hk::Hkprb1,
        },
        transport::Transport,
    };

    /// Synthetic registry which pages reads and drops the registration-change reply.
    #[derive(Default)]
    struct Registry(AtomicUsize);

    impl Transport for Registry {
        type Error = io::Error;

        async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let number = self.0.fetch_add(1, Ordering::Relaxed) + 1;
            let outer = parse_message(request).expect("signed envelope");
            let inner = outer
                .iter()
                .find(|s| s.seg_type() == "HNVSD")
                .expect("container")
                .de(0, 0)
                .expect("payload");
            let (order, response) = match number {
                1 => (
                    "HKVVB",
                    concat!(
                        "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                        "HIPRBS:4:1:4+1+1+1+N'HIPURS:5:1:4+1+1+1+wss?://endpoint:9:N:INFO'",
                        "HIPUAS:6:1:4+1+1+1'HIPINS:7:1:4+1+1+0+:::::HKPRB:N:HKPUA:N:HKPUR:N'",
                        "HIUPA:8:4:4+12345+4+0'HIUPD:9:6:4+++12345+++Holder++++HKPRB:1+HKPUA:1+HKPUR:1'"
                    ),
                ),
                2 => (
                    "HKPRB:3:1",
                    "HIRMS:3:2:3+3040::More:page?+2'HIPRB:4:1:3+App+1+Bank+First'",
                ),
                3 => (
                    "HKPRB:3:1",
                    "HIRMS:3:2:3+0020::OK'HIPRB:4:1:3+App+1+Bank+Last'",
                ),
                4 => (
                    "HKPUR:3:1+App+1+Bank+First+INFO'",
                    "HIRMS:3:2:3+0020::registered'HIPUR:4:1:3+token++INFO'",
                ),
                5 => {
                    assert!(inner.windows(5).any(|w| w == b"HKPUA"));
                    return Err(io::Error::other("reply lost"));
                }
                _ => panic!("unexpected replay"),
            };
            assert!(inner.windows(order.len()).any(|w| w == order.as_bytes()));
            if matches!(number, 2 | 3) {
                let request = parse_message(inner)
                    .expect("signed payload")
                    .iter()
                    .find(|seg| seg.seg_type() == "HKPRB")
                    .expect("registry request")
                    .decode_as::<Hkprb1>()
                    .expect("registry layout");
                assert_eq!(request.max_entries, None);
                assert_eq!(
                    request.continuation.as_deref(),
                    (number == 3).then_some("page+2")
                );
            }
            let body = format!("HIRMG:2:2+0010::OK'{response}");
            let trailer = body.matches('\'').count() + 2;
            let key = "HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'";
            let tail = format!(
                "+300+4711+{number}+4711:{number}'{key}HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{number}'",
                body.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Pages only the referenced products and never replays a lost mutation.
    #[tokio::test]
    async fn registry_paging_and_lost_change() {
        let mut client = Client::new(
            Registry::default(),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("dialog"),
            crate::client::login::LoginStep::Ready(_)
        ));
        assert!(client.registered_push_products(Some(8)).await.is_err());
        let products = client
            .registered_push_products(None)
            .await
            .expect("paged registry");
        assert!(
            products
                .iter()
                .map(|p| p.system_name.as_str())
                .eq(["First", "Last"])
        );
        let registration = client
            .register_push(products[0].clone(), vec!["INFO".into()])
            .await
            .expect("explicit registration");
        let result = client
            .change_push_services(
                "First".into(),
                registration.token,
                PushProductChanges::default(),
                vec![],
            )
            .await;
        assert!(matches!(result, Err(Error::Transport(_))));
    }

    /// Compares the bank's offering and confirmation to the complete replacement set.
    #[test]
    fn checks_registration_as_a_set() {
        let segments = parse_message(
            b"HIPURS:4:1+1+1+1+wss?://endpoint:9:N:HKISS:INFO'HIPUR:5:1:3+token++INFO+HKISS'",
        )
        .expect("bank fixture");
        let parameters = segments[0].decode_as::<Hipurs1>().expect("parameters");
        let confirmation = segments[1].decode_as::<Hipur1>().expect("reply");
        let requested = ["HKISS".to_owned(), "INFO".to_owned()];
        assert!(offered(&parameters, &requested));
        assert!(confirms(&requested, &confirmation.services));
        assert!(!confirms(&requested[..1], &confirmation.services));
        assert!(!offered(&parameters, &["INFO".into(), "INFO".into()]));
        assert!(!offered(&parameters, &["HKTAN".into()]));
        assert!(!offered(&parameters, &["HKCAZ".into()]));
    }
}
