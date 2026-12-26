//! Account contract information and SEPA account discovery.

use super::{Pages, inquiry_account, national, records};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::ResponseSegments,
    field::{
        Bic, Iban, NationalAccount,
        business::{sal::Account, transactions::Inquiry},
        schema::layouts::{KontoverbindungInternationalV1, KontoverbindungZvInternationalV1},
    },
    segments::{hi, hk},
    transport::Transport,
    wire::ParsedSegment,
};

/// Contract information in the negotiated layout, including version-specific details.
pub enum AccountInformation {
    /// Contract with domestic account identifiers.
    V2(hi::Hikif2),
    /// Contract with international account identifiers.
    V3(hi::Hikif3),
    /// Contract with scalar interest rates.
    V4(hi::Hikif4),
    /// Contract with mixed interest-rate layouts.
    V5(hi::Hikif5),
    /// Contract with rate schedules.
    V6(hi::Hikif6),
    /// Contract with extended savings terms and charges.
    V7(hi::Hikif7),
}

/// Fields shared by the historical and current contract layouts.
#[derive(Clone, Copy, Debug)]
pub struct ContractSummary<'a> {
    /// Bank classification of the account.
    pub account_type: u64,
    /// First holder name line.
    pub holder: &'a str,
    /// Second holder name line, when supplied.
    pub holder_line_2: Option<&'a str>,
    /// Bank's product designation.
    pub product: Option<&'a str>,
    /// Contract currency, when supplied.
    pub currency: Option<&'a crate::field::CurrencyCode>,
}

impl AccountInformation {
    /// Returns the account identified by this report.
    pub fn account(&self) -> Result<Account, Error> {
        Ok(match self {
            Self::V2(r) => Account::National(r.kontoverbindung.clone()),
            Self::V3(r) => inquiry_account(&r.kontoverbindung_international)?,
            Self::V4(r) => r.contract.account.clone(),
            Self::V5(r) => r.contract.account.clone(),
            Self::V6(r) => r.contract.account.clone(),
            Self::V7(r) => r.contract.account.clone(),
        })
    }

    /// Borrows common display fields without discarding the version-specific contract.
    pub fn summary(&self) -> ContractSummary<'_> {
        macro_rules! legacy {
            ($r:ident) => {
                ContractSummary {
                    account_type: $r.kontoart,
                    holder: &$r.name_kontoinhaber_1,
                    holder_line_2: $r.name_kontoinhaber_2.as_deref(),
                    product: $r.kontoproduktbezeichnung.as_deref(),
                    currency: $r.kontowaehrung.as_ref(),
                }
            };
        }
        macro_rules! modern {
            ($c:ident) => {
                ContractSummary {
                    account_type: $c.contract.account_type.into(),
                    holder: &$c.contract.holder,
                    holder_line_2: $c.contract.holder_line_2.as_deref(),
                    product: $c.contract.product.as_deref(),
                    currency: $c.contract.currency.as_ref(),
                }
            };
        }
        match self {
            Self::V2(r) => legacy!(r),
            Self::V3(r) => legacy!(r),
            Self::V4(r) => modern!(r),
            Self::V5(r) => modern!(r),
            Self::V6(r) => modern!(r),
            Self::V7(r) => modern!(r),
        }
    }
}

/// Account discovery and addressing permissions from `HISPAS`.
struct SepaPolicy {
    /// Whether HKSPA can name individual national accounts.
    individual: bool,
    /// Whether KTI can include the national account fields.
    national: bool,
}

/// Reads the individual-account and national-identifier flags from `HISPAS`.
fn sepa_policy(segment: &ParsedSegment) -> Result<SepaPolicy, Error> {
    macro_rules! policy {
        ($p:ty) => {{
            let p = segment
                .decode_as::<$p>()
                .map_err(Error::Decode)?
                .parameter_sepakontoverbindung_anfordern;
            SepaPolicy {
                individual: p.einzelkontenabruf_erlaubt,
                national: p.nationale_kontoverbindung_erlaubt,
            }
        }};
    }
    Ok(match segment.version() {
        1 => policy!(hi::Hispas1),
        2 => policy!(hi::Hispas2),
        3 => policy!(hi::Hispas3),
        _ => return Err(Error::Unsupported("HISPAS version")),
    })
}

/// Checks whether the bank allows including other accounts in this inquiry.
fn allows_all(segment: &ParsedSegment) -> Result<bool, Error> {
    macro_rules! allows {
        ($p:ty) => {
            segment
                .decode_as::<$p>()
                .map_err(Error::Decode)?
                .alle_konten_erlaubt
        };
    }
    Ok(match segment.version() {
        2 | 3 => true,
        4 => allows!(hi::Hikifs4),
        5 => allows!(hi::Hikifs5),
        6 => allows!(hi::Hikifs6),
        7 => allows!(hi::Hikifs7),
        _ => return Err(Error::Unsupported("HIKIFS version")),
    })
}

/// Collects every account group and checks the conditional international fields.
fn sepa_page(
    response: &ResponseSegments,
    request_version: u16,
) -> Result<Vec<KontoverbindungZvInternationalV1>, Error> {
    if response.data.is_empty() && !super::has_no_entries(response) {
        return Err(Error::Protocol("missing HISPA"));
    }
    let mut rows = Vec::new();
    for segment in &response.data {
        // Messages C.10.1 prints version 1 for every HISPA body, but E.1
        // also lists the versions matching the corresponding HKSPA orders.
        rows.extend(match (request_version, segment.version()) {
            (_, 1) => {
                segment
                    .decode_as::<hi::Hispa1>()
                    .map_err(Error::Decode)?
                    .sepakontoverbindung
            }
            (2, 2) => {
                segment
                    .decode_as::<hi::Hispa2>()
                    .map_err(Error::Decode)?
                    .sepakontoverbindung
            }
            (3, 3) => {
                segment
                    .decode_as::<hi::Hispa3>()
                    .map_err(Error::Decode)?
                    .sepakontoverbindung
            }
            _ => return Err(Error::Protocol("unexpected HISPA version for HKSPA")),
        });
    }
    if !rows.is_empty() && super::has_no_entries(response) {
        return Err(Error::Protocol("contradictory HISPA empty result"));
    }
    rows.into_iter()
        .map(|row| {
            if row.iban.is_some() != row.kontoverwendung_sepa
                || row.bic.is_some() != row.kontoverwendung_sepa
            {
                return Err(Error::Protocol("HISPA eligibility disagrees with IBAN/BIC"));
            }
            Ok(row)
        })
        .collect()
}

/// Reads the bank identifier from the standardized account extension (Formals E.3.1).
pub(super) fn extension_bic(extension: Option<&str>) -> Result<Option<crate::field::Bic>, Error> {
    #[derive(serde::Deserialize)]
    struct Extension {
        #[serde(rename = "Ver")]
        version: Option<String>,
        #[serde(rename = "BIC")]
        bic: Option<String>,
    }
    let Some(text) = extension.filter(|s| s.trim_start().starts_with('{')) else {
        return Ok(None);
    };
    let Ok(ext) = serde_json::from_str::<Extension>(text) else {
        // Formals KF3: a syntax error invalidates the extension, not the UPD.
        return Ok(None);
    };
    if ext.version.as_deref() != Some("01.00") {
        return Ok(None);
    }
    ext.bic
        .map(|bic| bic.parse().map_err(|_| Error::Protocol("invalid UPD BIC")))
        .transpose()
}

/// Matches domestic identifiers, including any subaccount qualifier.
fn matches(row: &KontoverbindungZvInternationalV1, account: &NationalAccount) -> bool {
    row.konto_depotnummer == account.number
        && row.unterkontomerkmal == account.subaccount
        && row.kreditinstitutskennung == account.bank
}

/// Populates the B.3.2 group from complete sets of identifiers.
fn kti(
    international: Option<(Iban, Bic)>,
    national: Option<NationalAccount>,
) -> Result<KontoverbindungInternationalV1, Error> {
    if international.is_none() && national.is_none() {
        return Err(Error::Unsupported("no permitted account identifiers"));
    }
    let (iban, bic) = international.unzip();
    let mut account = KontoverbindungInternationalV1 {
        iban,
        bic,
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    };
    if let Some(n) = national {
        n.bank
            .validate_german_blz()
            .map_err(|_| Error::Protocol("invalid bank code in national account"))?;
        account.konto_depotnummer = Some(n.number);
        account.unterkontomerkmal = n.subaccount;
        account.kreditinstitutskennung = Some(n.bank);
    }
    Ok(account)
}

/// Compares every shared identifier; never accepts a report with no comparable key.
fn is_selected(row: &Account, national: Option<&NationalAccount>, iban: Option<&Iban>) -> bool {
    let (a, b) = match row {
        Account::National(n) => (Some(n), None),
        Account::International(i) => (None, Some(&i.iban)),
        Account::Both {
            national,
            international,
        } => (Some(national), Some(&international.iban)),
    };
    let domestic = a.zip(national).map(|(a, b)| a == b);
    let international = b.zip(iban).map(|(a, b)| a == b);
    (domestic == Some(true) || international == Some(true))
        && domestic != Some(false)
        && international != Some(false)
}

impl<T: Transport> Client<T> {
    /// Retrieves contract records for one account or all permitted accounts.
    /// The bank requires a valid account even when requesting all records.
    pub fn account_info(
        &mut self,
        id: &AccountId,
        all_accounts: bool,
    ) -> Operation<impl Future<Output = Result<Vec<AccountInformation>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let version = caps.negotiate(id, "HKKIF", "HIKIFS", &[2, 3, 4, 5, 6, 7])?;
            let bpd = caps
                .parameter("HIKIFS", version)
                .ok_or(Error::Unsupported("HIKIFS"))?;
            if all_accounts && !allows_all(bpd)? {
                return Err(Error::Unsupported("HKKIF all accounts"));
            }
            let account = if version == 2 {
                crate::field::business::sal::Account::National(national(caps.account(id)?)?)
            } else {
                inquiry_account(&self.account_identifiers(id).await?)?
            };
            let upd = self.capabilities().account(id)?;
            let domestic = upd.account.clone();
            let iban = match &account {
                Account::International(i)
                | Account::Both {
                    international: i, ..
                } => Some(i.iban.clone()),
                Account::National(_) => upd.iban.clone(),
            };
            let mut pages = Pages::default();
            let mut continuation = None;
            let mut output = Vec::new();
            loop {
                macro_rules! page {
                    ($req:path, $variant:path) => {{
                        let response = self
                            .exchange($req(Inquiry {
                                account: account.clone(),
                                all_accounts,
                                max_entries: None,
                                continuation,
                            }))
                            .await?;
                        output.extend(records(&response)?.into_iter().map($variant));
                        response
                    }};
                }
                let response = match version {
                    2 => {
                        let crate::field::business::sal::Account::National(account) = &account
                        else {
                            return Err(Error::Protocol("missing domestic account"));
                        };
                        let response = self
                            .exchange(hk::Hkkif2 {
                                kontoverbindung_auftraggeber: account.clone(),
                                alle_konten: all_accounts,
                                maximale_anzahl_eintraege: None,
                                aufsetzpunkt: continuation,
                            })
                            .await?;
                        output.extend(records(&response)?.into_iter().map(AccountInformation::V2));
                        response
                    }
                    3 => page!(hk::Hkkif3, AccountInformation::V3),
                    4 => page!(hk::Hkkif4, AccountInformation::V4),
                    5 => page!(hk::Hkkif5, AccountInformation::V5),
                    6 => page!(hk::Hkkif6, AccountInformation::V6),
                    7 => page!(hk::Hkkif7, AccountInformation::V7),
                    _ => return Err(Error::Unsupported("HKKIF version")),
                };
                if !all_accounts
                    && let Some(row) = output.last()
                    && (output.len() != 1
                        || !is_selected(&row.account()?, domestic.as_ref(), iban.as_ref()))
                {
                    return Err(Error::Protocol(
                        "HIKIF returned unrequested account information",
                    ));
                }
                continuation = pages.next(&response)?;
                if continuation.is_none() {
                    return Ok(output);
                }
            }
        })
    }

    /// Retrieves SEPA eligibility and identifiers. An empty selection asks for all accounts.
    pub fn sepa_account_details(
        &mut self,
        accounts: &[AccountId],
    ) -> Operation<impl Future<Output = Result<Vec<KontoverbindungZvInternationalV1>, Error>>> {
        self.steps.clone().run(async move {
            if accounts.len() > 999 {
                return Err(Error::Unsupported("HKSPA account count"));
            }
            let version = self.version("HKSPA", &[1, 2, 3])?;
            let caps = self.capabilities();
            let bpd = caps
                .parameter("HISPAS", version)
                .ok_or(Error::Unsupported("HISPAS"))?;
            let policy = sepa_policy(bpd)?;
            if !accounts.is_empty() && !policy.individual {
                return Err(Error::Unsupported("HKSPA individual accounts"));
            }
            let general = caps.general_listed("HKSPA");
            if general {
                caps.check_general("HKSPA")?;
            }
            let lists_job =
                |row: &hi::Hiupd6| row.permissions.iter().any(|p| p.transaction == "HKSPA");
            if accounts.is_empty()
                && !general
                && !caps
                    .accounts()
                    .any(|(id, row)| lists_job(row) && caps.check_account(id, "HKSPA").is_ok())
            {
                return Err(Error::Unsupported("HKSPA not authorized in UPD"));
            }
            let mut selected = Vec::with_capacity(accounts.len());
            for id in accounts {
                let row = caps.account(id)?;
                if lists_job(row) {
                    caps.check_account(id, "HKSPA")?;
                } else if !general {
                    return Err(Error::Unsupported("HKSPA not listed for account"));
                }
                selected.push(national(row)?);
            }
            let mut pages = Pages::default();
            let mut continuation = None;
            let mut output = Vec::new();
            loop {
                let response = match version {
                    1 => {
                        self.exchange(hk::Hkspa1 {
                            kontoverbindung: selected.clone(),
                        })
                        .await?
                    }
                    2 => {
                        self.exchange(hk::Hkspa2 {
                            kontoverbindung: selected.clone(),
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: continuation,
                        })
                        .await?
                    }
                    3 => {
                        self.exchange(hk::Hkspa3 {
                            kontoverbindung: selected.clone(),
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: continuation,
                        })
                        .await?
                    }
                    _ => return Err(Error::Unsupported("HKSPA version")),
                };
                let rows = sepa_page(&response, version)?;
                if !selected.is_empty()
                    && rows.iter().any(|r| !selected.iter().any(|a| matches(r, a)))
                {
                    return Err(Error::Protocol("HISPA returned an unrequested account"));
                }
                output.extend(rows);
                continuation = pages.next(&response)?;
                if continuation.is_none() {
                    return Ok(output);
                }
                if version == 1 {
                    return Err(Error::Protocol("HKSPA:1 cannot continue"));
                }
            }
        })
    }

    /// Obtains the unique HISPA row matching every known account key. Returns
    /// `None` only when HKSPA is unlisted, never after attempting discovery.
    pub(in crate::client) async fn discover_account_identifiers(
        &mut self,
        id: &AccountId,
    ) -> Result<Option<KontoverbindungZvInternationalV1>, Error> {
        let caps = self.capabilities();
        let upd = caps.account(id)?;
        if upd.permissions.iter().any(|p| p.transaction == "HKSPA") {
            caps.check_account(id, "HKSPA")?;
        } else if !caps.general_listed("HKSPA") {
            return Ok(None);
        }
        let national = upd.account.clone();
        let iban = upd.iban.clone();
        if national.is_none() && iban.is_none() {
            return Err(Error::Protocol("no account key for HKSPA"));
        }
        let individual = self
            .identifier_policy()?
            .is_some_and(|policy| policy.individual);
        let selected = if individual && national.is_some() {
            std::slice::from_ref(id)
        } else {
            &[]
        };
        let mut entries = self
            .sepa_account_details(selected)
            .await?
            .into_iter()
            .filter(|row| {
                iban.as_ref().is_none_or(|i| row.iban.as_ref() == Some(i))
                    && national.as_ref().is_none_or(|n| matches(row, n))
            });
        let entry = entries
            .next()
            .ok_or(Error::Unsupported("no matching SEPA account"))?;
        if entries.next().is_some() {
            return Err(Error::Protocol("ambiguous SEPA account"));
        }
        Ok(Some(entry))
    }

    /// Reads the highest understood HISPAS policy without treating an unknown layout as absent.
    fn identifier_policy(&self) -> Result<Option<SepaPolicy>, Error> {
        let caps = self.capabilities();
        let policy = [3, 2, 1]
            .into_iter()
            .find_map(|v| caps.parameter("HISPAS", v))
            .map(sepa_policy)
            .transpose()?;
        if policy.is_none() && caps.parameters("HISPAS").next().is_some() {
            return Err(Error::Unsupported("unknown HISPAS layout"));
        }
        Ok(policy)
    }

    /// Builds a KTI, resolving international identifiers when domestic ones may not be sent.
    pub(in crate::client) async fn account_identifiers(
        &mut self,
        id: &AccountId,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        let upd = self.capabilities().account(id)?;
        if self
            .identifier_policy()?
            .is_none_or(|policy| policy.national)
            && upd.account.is_some()
        {
            return kti(None, upd.account.clone());
        }
        self.resolve_identifiers(id, false).await
    }

    /// Resolves a period inquiry selector, including national fields on explicit permission.
    pub(super) async fn period_account_identifiers(
        &mut self,
        id: &AccountId,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        let include_national = self
            .identifier_policy()?
            .is_some_and(|policy| policy.national);
        self.resolve_identifiers(id, include_national).await
    }

    /// Uses the UPD pair (Formals E.3.1), otherwise consults authorized HKSPA.
    pub(in crate::client) async fn resolve_identifiers(
        &mut self,
        id: &AccountId,
        include_national: bool,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        let upd = self.capabilities().account(id)?;
        let pair = upd
            .iban
            .clone()
            .zip(extension_bic(upd.extension.as_deref())?);
        let national = upd.account.as_ref().filter(|_| include_national).cloned();
        if pair.is_some() {
            return kti(pair, national);
        }
        let Some(row) = self.discover_account_identifiers(id).await? else {
            return kti(None, national);
        };
        kti(
            row.iban.zip(row.bic),
            include_national.then_some(NationalAccount {
                number: row.konto_depotnummer,
                subaccount: row.unterkontomerkmal,
                bank: row.kreditinstitutskennung,
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{AccountInformation, extension_bic, is_selected, sepa_page};
    use crate::{
        client::Client,
        dialog::{DialogConfig, request::ResponseSegments},
        parse_message,
        transport::Transport,
    };

    /// Checks outgoing selectors and supplies deterministic, correlated bank replies.
    #[derive(Default)]
    struct Bank(AtomicUsize);

    impl Transport for Bank {
        type Error = Infallible;
        async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let number = self.0.fetch_add(1, Ordering::Relaxed) + 1;
            let outer = parse_message(wire).expect("wire envelope");
            let inner =
                parse_message(outer[2].de(0, 0).expect("container")).expect("inner message");
            let order = &inner[1];
            let data = match number {
                1 => concat!(
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIKIFS:4:2:4+1+1+1'HISPAS:5:3:4+1+1+1+J:J:N:N:0'",
                    "HIPINS:6:1:4+1+1+0+:::::HKKIF:N:HKSPA:N'HIUPA:7:4:4+12345+4+0'",
                    "HIUPD:8:6:4+123::280:10020030++12345+1+EUR+Holder++Giro++HKKIF:1+HKSPA:1'"
                ),
                2 | 3 => {
                    assert_eq!((order.seg_type(), order.version()), ("HKKIF", 2));
                    assert_eq!(order.de(0, 0), Some(&b"123"[..]));
                    assert_eq!(order.de(1, 0), Some(&b"J"[..]));
                    if number == 2 {
                        assert_eq!(order.de(3, 0), None);
                        "HIRMS:3:2:3+3040::More:cursor'HIKIF:4:2:3+123::280:10020030+1+First'"
                    } else {
                        assert_eq!(order.de(3, 0), Some(&b"cursor"[..]));
                        "HIRMS:3:2:3+0020::OK'HIKIF:4:2:3+456::280:10020030+2+Second'"
                    }
                }
                4 => {
                    assert_eq!((order.seg_type(), order.version()), ("HKSPA", 3));
                    assert_eq!(order.de(0, 0), Some(&b"123"[..]));
                    "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE00123:ABCDEF12:123::280:10020030'"
                }
                _ => panic!("unexpected exchange"),
            };
            let body = format!("HIRMG:2:2+0010::OK'{data}");
            let trailer = body.matches('\'').count() + 2;
            let tail = format!(
                "+300+4711+{number}+4711:{number}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{number}'",
                body.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Exercises negotiated layouts, referenced records and the next signed page.
    #[tokio::test]
    async fn collects_account_contracts_and_sepa_identifiers() {
        let mut client = Client::new(
            Bank::default(),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("synthetic login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client
            .capabilities()
            .accounts()
            .next()
            .expect("directory account")
            .0;
        let result = client
            .account_info(&id, true)
            .await
            .expect("paged contracts");
        assert_eq!(result[0].summary().holder, "First");
        let requested = client.capabilities().account(&id).expect("account");
        assert!(is_selected(
            &result[0].account().expect("first account"),
            requested.account.as_ref(),
            requested.iban.as_ref()
        ));
        assert!(!is_selected(
            &result[1].account().expect("other account"),
            requested.account.as_ref(),
            requested.iban.as_ref()
        ));
        assert!(
            matches!(result.as_slice(), [AccountInformation::V2(a),AccountInformation::V2(b)] if a.name_kontoinhaber_1 == "First" && b.name_kontoinhaber_1 == "Second")
        );
        let rows = client
            .sepa_account_details(&[id])
            .await
            .expect("SEPA directory");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].bic.as_ref().map(|bic| bic.as_str()),
            Some("ABCDEF12")
        );
    }

    /// Only uses the documented JSON layout, not similarly named bilateral keys.
    #[test]
    fn uses_versioned_upd_bic() {
        let bic = extension_bic(Some(r#"{"Ver":"01.00","BIC":"SSKMDEMM"}"#))
            .expect("extension")
            .expect("BIC");
        assert_eq!(bic.as_str(), "SSKMDEMM");
        assert!(
            extension_bic(Some(r#"{"BIC":"other"}"#))
                .expect("legacy extension")
                .is_none()
        );
    }

    /// Rejects unlisted versions and inconsistent SEPA eligibility.
    #[test]
    fn rejects_wrong_report_version_and_incomplete_identifiers() {
        for wire in [
            &b"HISPA:4:4:3+N:::123::280:10020030'"[..],
            b"HISPA:4:3:3+J:::123::280:10020030'",
            b"HISPA:4:1:3+J:::123::280:10020030'",
        ] {
            let response = ResponseSegments {
                data: parse_message(wire).expect("fixture"),
                codes: Vec::new(),
            };
            assert!(sepa_page(&response, 3).is_err());
        }
    }
}
