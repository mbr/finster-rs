//! Manages SCA settings, third-party access and FinTS product registrations.

use std::collections::HashSet;

use provider::{RevocationScope, legacy_revocation, revocation};
use settings::Psd2SettingsChange;

use super::{feedback_only, next_page, records};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::{
        Bic,
        schema::{codes::ThirdPartyRole, layouts::KontoverbindungInternationalV1},
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

pub mod provider;
pub mod settings;

/// Positive job-level acknowledgement, distinct from message receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Psd2OrderStatus {
    /// Bank accepted the order without confirming execution.
    Accepted,
    /// Bank confirmed execution of the order.
    Executed,
}

/// Rejects uncertain outcomes instead of interpreting them as a retry signal.
fn status(response: &ResponseSegments) -> Result<Psd2OrderStatus, Error> {
    feedback_only(response)?;
    Ok(
        if response.codes.iter().any(|c| c.message.code() == "0020") {
            Psd2OrderStatus::Executed
        } else {
            Psd2OrderStatus::Accepted
        },
    )
}

/// The account used to authorize the job. The IBAN comes from this dialog's UPD.
#[derive(Clone)]
pub struct Psd2Account {
    /// A handle from this client's account directory.
    id: AccountId,
    /// Bank identifier; omission is allowed only for a consumer account.
    bic: Option<Bic>,
}

impl Psd2Account {
    /// Identifies a consumer account by IBAN alone.
    pub fn consumer(id: AccountId) -> Self {
        Self { id, bic: None }
    }

    /// Adds the BIC, mandatory for a non-consumer account.
    pub fn with_bic(id: AccountId, bic: Bic) -> Self {
        Self { id, bic: Some(bic) }
    }
}

/// Scope of a registration query.
#[derive(Clone)]
pub enum RegistrationScope {
    /// Return details for one account.
    Account(Psd2Account),
    /// Return all account details, using the given account for authorization.
    All(Psd2Account),
    /// Return all account details without supplying an authorization account.
    UserWide,
}

/// SCA settings reported by the bank, preserving the version's semantics.
pub enum Psd2Settings {
    /// Original TPP settings.
    V1(hi::Hipkb1),
    /// Revised SCA exemption settings.
    V2(hi::Hipkb2),
}

/// A product registration, including the version-specific transaction details.
pub enum RegisteredProduct {
    /// Product registration in the original layout.
    V1 {
        /// Registered product name.
        product: String,
        /// Manufacturer's display name.
        manufacturer: String,
        /// FinTS registration number.
        registration: String,
        /// Transaction summary, if supplied.
        transactions: Option<crate::field::schema::layouts::TransaktionsinformationenV1>,
    },
    /// Product version and registration status.
    V2(hi::Hifpb2),
}

/// A bank-reported provider identity and its role-specific details.
pub enum ProviderDetails {
    /// Original provider and subscription information.
    V1(hi::Hipvb1),
    /// Revised role-dependent details.
    V2(hi::Hipvb2),
}

/// A provider returned by a listing, bound to its original account scope.
pub struct RegisteredProvider {
    /// Scope in which the bank returned the listing.
    scope: RegistrationScope,
    /// Original registration used to address any later revocation.
    details: ProviderDetails,
}

impl RegisteredProvider {
    /// Returns the bank-reported details without permitting retargeting.
    pub fn details(&self) -> &ProviderDetails {
        &self.details
    }
}

/// Identifies a new PIISP registration.
pub struct PaymentInstrument {
    /// Third-party service provider name.
    pub provider_name: String,
    /// Provider's eIDAS registration identifier.
    pub registration: String,
    /// Instrument identifier; optional only with version two.
    pub card_number: Option<String>,
    /// Optional card product description.
    pub product_name: Option<String>,
}

/// Resolves an account exclusively against the current UPD.
fn account(
    caps: &Capabilities,
    who: &Psd2Account,
) -> Result<KontoverbindungInternationalV1, Error> {
    let iban = caps
        .account(&who.id)?
        .iban
        .clone()
        .ok_or(Error::Unsupported("PSD2 requires the account IBAN"))?;
    Ok(KontoverbindungInternationalV1 {
        iban: Some(iban),
        bic: who.bic.clone(),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    })
}

/// Copies an account group into a separately owned request body.
fn copy_account(a: &KontoverbindungInternationalV1) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: a.iban.clone(),
        bic: a.bic.clone(),
        konto_depotnummer: a.konto_depotnummer.clone(),
        unterkontomerkmal: a.unterkontomerkmal.clone(),
        kreditinstitutskennung: a.kreditinstitutskennung.clone(),
    }
}

/// Reads the full negotiated parameter body, not just its advertised version.
fn bpd<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported("missing PSD2 parameters"))?
        .decode_as()
        .map_err(Error::Decode)
}

/// Negotiates an authorized account-scoped or user-wide request.
fn negotiate(
    caps: &Capabilities,
    who: Option<&Psd2Account>,
    job: &str,
    parameter: &str,
    versions: &[u16],
) -> Result<u16, Error> {
    Ok(if let Some(who) = who {
        caps.negotiate(&who.id, job, parameter, versions)?
    } else {
        caps.check_general(job)?;
        caps.negotiate_bank(parameter, versions)?
    })
}

impl RegistrationScope {
    /// Checks every visible account before authorizing an aggregate query.
    fn resolve(
        &self,
        caps: &Capabilities,
        job: &str,
        params: &str,
        versions: &[u16],
    ) -> Result<(u16, Option<KontoverbindungInternationalV1>), Error> {
        if !matches!(self, Self::Account(_)) {
            for (id, _) in caps.accounts() {
                caps.check_account(id, job)?;
            }
        }
        let who = match self {
            Self::Account(a) | Self::All(a) => Some(a),
            Self::UserWide => None,
        };
        Ok((
            negotiate(caps, who, job, params, versions)?,
            who.map(|w| account(caps, w)).transpose()?,
        ))
    }

    /// Sends the all-accounts flag only where BPD permits it.
    fn flag(&self, (allowed, account_required): (bool, bool)) -> Result<Option<bool>, Error> {
        if matches!(self, Self::UserWide) && account_required {
            return Err(Error::Unsupported(
                "listing requires an authorization account",
            ));
        }
        let all = !matches!(self, Self::Account(_));
        if all && !allowed {
            return Err(Error::Unsupported("all accounts not allowed"));
        }
        Ok(allowed.then_some(all))
    }
}

/// Rejects empty replies without explicit no-entries feedback.
fn cursor(page: &ResponseSegments, seen: &mut HashSet<String>) -> Result<Option<String>, Error> {
    let next = next_page(page, seen)?;
    if page.data.is_empty()
        && next.is_none()
        && !page.codes.iter().any(|c| c.message.code() == "3010")
    {
        return Err(Error::Protocol("missing PSD2 registration records"));
    }
    Ok(next)
}

/// Interprets 3010 for products: only transaction statistics are absent.
fn product_page(
    mut page: ResponseSegments,
    version: u16,
    seen: &mut HashSet<String>,
    products: &mut Vec<RegisteredProduct>,
) -> Result<Option<String>, Error> {
    page.codes.retain(|c| c.message.code() != "3010");
    let next = cursor(&page, seen)?;
    if version == 1 {
        for p in records::<hi::Hifpb1>(&page)? {
            if p.fintsproduktkategorie != "9" {
                return Err(Error::Protocol("invalid registered FinTS product category"));
            }
            products.push(RegisteredProduct::V1 {
                product: p.produktname_registriert,
                manufacturer: p.name_des_herstellers,
                registration: p.fintsproduktregistrierungsnummer,
                transactions: p.transaktionsinformationen,
            });
        }
    } else {
        products.extend(records(&page)?.into_iter().map(RegisteredProduct::V2));
    }
    Ok(next)
}

/// Requires a single complete configuration response.
fn settings_record<R: SegmentPayload>(page: &ResponseSegments) -> Result<R, Error> {
    if next_page(page, &mut HashSet::new())?.is_some() || page.data.len() != 1 {
        return Err(Error::Protocol("expected one PSD2 settings record"));
    }
    page.data[0].decode_as().map_err(Error::Decode)
}

impl<T: Transport> Client<T> {
    /// Reads the user's SCA configuration in its negotiated version.
    pub fn psd2_settings(
        &mut self,
        who: Option<&Psd2Account>,
    ) -> Operation<impl Future<Output = Result<Psd2Settings, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let version = negotiate(caps, who, "HKPKB", "HIPKBS", &[1, 2])?;
            let required = if version == 1 {
                bpd::<hi::Hipkbs1>(caps)?.eigene_kontoverbindung_erforderlich
            } else {
                bpd::<hi::Hipkbs2>(caps)?.eigene_kontoverbindung_erforderlich
            };
            let own = who.map(|w| account(caps, w)).transpose()?;
            if required && own.is_none() {
                return Err(Error::Unsupported("settings lookup requires an account"));
            }
            if version == 1 {
                settings_record(
                    &self
                        .exchange(hk::Hkpkb1 {
                            kontoverbindung_international: own,
                        })
                        .await?,
                )
                .map(Psd2Settings::V1)
            } else {
                settings_record(
                    &self
                        .exchange(hk::Hkpkb2 {
                            kontoverbindung_international: own,
                        })
                        .await?,
                )
                .map(Psd2Settings::V2)
            }
        })
    }

    /// Replaces the user's configurable settings. Acceptance is not execution.
    pub fn change_psd2_settings(
        &mut self,
        who: Option<&Psd2Account>,
        changes: &Psd2SettingsChange,
    ) -> Operation<impl Future<Output = Result<Psd2OrderStatus, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let v = match changes {
                Psd2SettingsChange::V1(_) => 1,
                Psd2SettingsChange::V2(_) => 2,
            };
            negotiate(caps, who, "HKPKA", "HIPKAS", &[v])?;
            let own = who.map(|w| account(caps, w)).transpose()?;
            let response = match changes {
                Psd2SettingsChange::V1(values) => {
                    let p = bpd::<hi::Hipkas1>(caps)?;
                    if own.is_none() && p.eigene_kontoverbindung_erforderlich {
                        return Err(Error::Unsupported("settings change requires an account"));
                    }
                    self.exchange(
                        values
                            .build(p, own)
                            .ok_or(Error::Unsupported("settings do not match HIPKAS"))?,
                    )
                    .await?
                }
                Psd2SettingsChange::V2(values) => {
                    let p = bpd::<hi::Hipkas2>(caps)?;
                    if own.is_none() && p.eigene_kontoverbindung_erforderlich {
                        return Err(Error::Unsupported("settings change requires an account"));
                    }
                    self.exchange(
                        values
                            .build(p, own)
                            .ok_or(Error::Unsupported("settings do not match HIPKAS"))?,
                    )
                    .await?
                }
            };
            status(&response)
        })
    }

    /// Lists registered FinTS products across all referenced pages.
    pub fn registered_products(
        &mut self,
        scope: &RegistrationScope,
    ) -> Operation<impl Future<Output = Result<Vec<RegisteredProduct>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let (version, own) = scope.resolve(caps, "HKFPB", "HIFPBS", &[1, 2])?;
            let all = scope.flag(if version == 1 {
                let p =
                    bpd::<hi::Hifpbs1>(caps)?.parameter_registrierte_fintskundenprodukte_anzeigen;
                (p.alle_konten_erlaubt, p.eigene_kontoverbindung_erforderlich)
            } else {
                let p = bpd::<hi::Hifpbs2>(caps)?;
                (p.alle_konten_erlaubt, p.eigene_kontoverbindung_erforderlich)
            })?;
            let mut token = None;
            let mut seen = HashSet::new();
            let mut products = Vec::new();
            loop {
                let page = if version == 1 {
                    self.exchange(hk::Hkfpb1 {
                        kontoverbindung_international: own.as_ref().map(copy_account),
                        alle_konten: all,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    })
                    .await?
                } else {
                    self.exchange(hk::Hkfpb2 {
                        kontoverbindung_international: own.as_ref().map(copy_account),
                        alle_konten: all,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    })
                    .await?
                };
                token = product_page(page, version, &mut seen, &mut products)?;
                if token.is_none() {
                    return Ok(products);
                }
            }
        })
    }

    /// Lists third-party registrations; a role filter is never silently dropped.
    pub fn registered_providers(
        &mut self,
        scope: &RegistrationScope,
        role: Option<ThirdPartyRole>,
    ) -> Operation<impl Future<Output = Result<Vec<RegisteredProvider>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let (version, own) = scope.resolve(
                caps,
                "HKPVB",
                "HIPVBS",
                if role.is_some() { &[2] } else { &[1, 2] },
            )?;
            let all = scope.flag(if version == 1 {
                let p =
                    bpd::<hi::Hipvbs1>(caps)?.parameter_registrierte_drittdienstleister_anzeigen;
                (p.alle_konten_erlaubt, p.eigene_kontoverbindung_erforderlich)
            } else {
                let p =
                    bpd::<hi::Hipvbs2>(caps)?.parameter_registrierte_drittdienstleister_anzeigen;
                if role.is_some() && !p.tpprolle_erlaubt {
                    return Err(Error::Unsupported("provider role filter not allowed"));
                }
                (p.alle_konten_erlaubt, p.eigene_kontoverbindung_erforderlich)
            })?;
            let mut token = None;
            let mut seen = HashSet::new();
            let mut providers = Vec::new();
            loop {
                let page = if version == 1 {
                    self.exchange(hk::Hkpvb1 {
                        kontoverbindung_international: own.as_ref().map(copy_account),
                        alle_konten: all,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    })
                    .await?
                } else {
                    self.exchange(hk::Hkpvb2 {
                        kontoverbindung_international: own.as_ref().map(copy_account),
                        alle_konten: all,
                        tpprolle: role,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: token,
                    })
                    .await?
                };
                token = cursor(&page, &mut seen)?;
                let mut retain = |details| {
                    providers.push(RegisteredProvider {
                        scope: scope.clone(),
                        details,
                    })
                };
                if version == 1 {
                    for r in records::<hi::Hipvb1>(&page)? {
                        if (r.tpprolle == ThirdPartyRole::AccountInformation
                            && r.aispabonnement_vorhanden == Some(true)
                            && r.aispabonnement.is_none())
                            || (r.tpprolle == ThirdPartyRole::CardIssuing
                                && r.piispkartennummer.is_none())
                        {
                            return Err(Error::Protocol("missing provider details"));
                        }
                        retain(ProviderDetails::V1(r));
                    }
                } else {
                    for r in records::<hi::Hipvb2>(&page)? {
                        if role.is_some_and(|expected| r.tpprolle != expected)
                            || (r.tpprolle == ThirdPartyRole::PaymentInitiation)
                                != r.informationen_pisp.is_some()
                            || (r.tpprolle == ThirdPartyRole::CardIssuing)
                                != r.informationen_piisp.is_some()
                            || (r.tpprolle == ThirdPartyRole::AccountInformation)
                                == r.information_aisp.is_empty()
                        {
                            return Err(Error::Protocol("inconsistent provider role or details"));
                        }
                        retain(ProviderDetails::V2(r));
                    }
                }
                if token.is_none() {
                    return Ok(providers);
                }
            }
        })
    }

    /// Revokes an account-scoped listing, without repeating the mutation.
    pub fn revoke_provider(
        &mut self,
        listing: &RegisteredProvider,
        scope: RevocationScope,
    ) -> Operation<impl Future<Output = Result<Psd2OrderStatus, Error>>> {
        self.steps.clone().run(async move {
            let RegistrationScope::Account(who) = &listing.scope else {
                return Err(Error::Unsupported(
                    "re-list the provider for a single account before revocation",
                ));
            };
            let caps = self.capabilities();
            let version = match &listing.details {
                ProviderDetails::V1(_) => 1,
                ProviderDetails::V2(_) => 2,
            };
            caps.negotiate(&who.id, "HKPVL", "HIPVLS", &[version])?;
            let own = account(caps, who)?;
            let response = match &listing.details {
                ProviderDetails::V1(entry) => {
                    let p = bpd::<hi::Hipvls1>(caps)?
                        .parameter_eintrag_eines_registrierten_dienstleisters_widerrufen;
                    self.exchange(legacy_revocation(
                        entry,
                        own,
                        scope,
                        p.nur_abonnement_widerrufen_erlaubt,
                    )?)
                    .await?
                }
                ProviderDetails::V2(entry) => {
                    let p = bpd::<hi::Hipvls2>(caps)?;
                    self.exchange(revocation(
                        entry,
                        own,
                        scope,
                        p.senden_der_tpp_informationen_erforderlich,
                    )?)
                    .await?
                }
            };
            status(&response)
        })
    }

    /// Registers a card issuer's payment instrument; does not check funds.
    pub fn register_payment_instrument(
        &mut self,
        who: &Psd2Account,
        instrument: PaymentInstrument,
    ) -> Operation<impl Future<Output = Result<Psd2OrderStatus, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let version = caps.negotiate(
                &who.id,
                "HKPCR",
                "HIPCRS",
                if instrument.card_number.is_some() {
                    &[1, 2]
                } else {
                    &[2]
                },
            )?;
            let own = account(caps, who)?;
            let response = if version == 1 {
                bpd::<hi::Hipcrs1>(caps)?;
                self.exchange(hk::Hkpcr1 {
                    kontoverbindung_international: own,
                    tpp_name: instrument.provider_name,
                    eidasregistrierung: instrument.registration,
                    piispkartennummer: instrument
                        .card_number
                        .ok_or(Error::Unsupported("version one requires the card number"))?,
                    piispkartenproduktbezeichnung: instrument.product_name,
                })
                .await?
            } else {
                bpd::<hi::Hipcrs2>(caps)?;
                self.exchange(hk::Hkpcr2 {
                    kontoverbindung_international: own,
                    tpp_name: instrument.provider_name,
                    eidasregistrierung: instrument.registration,
                    piispkartennummer: instrument.card_number,
                    piispkartenproduktbezeichnung: instrument.product_name,
                })
                .await?
            };
            status(&response)
        })
    }
}

#[cfg(test)]
mod flow;
#[cfg(test)]
mod tests;
