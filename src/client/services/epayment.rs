//! Manages ePayment contracts using the provider's advertised contract state.

use base64::{Engine, engine::general_purpose::STANDARD};
use sec::Secret;

use super::{check_accepted, check_unpaged, single_record, status_only};
use crate::{
    client::{Client, Error, confirmation::Declaration, operation::Operation},
    field::{
        BankId, Decimal,
        schema::{
            codes::CustomerDecision,
            layouts::{
                EmailV1, EpaymentanbietermerkmaleV1, KontoverbindungInternationalV1,
                LieferadresseV1, ParameterEpaymentvertragRegistrierungV1, TelefonnummerV1,
            },
        },
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// Bank-reported contract state for one provider. Refresh after another exchange.
pub struct EpaymentStatus {
    /// Dialog snapshot and message counter immediately after the inquiry.
    binding: (u128, u32),
    /// Provider selected by the original inquiry.
    provider: u64,
    /// Includes potentially sensitive registration defaults and credentials.
    data: hi::Hibvs1,
}

impl EpaymentStatus {
    /// Returns the bank's contract permissions, reference accounts and defaults.
    pub fn details(&self) -> &hi::Hibvs1 {
        &self.data
    }

    /// Selects one of the accounts returned by the bank, without substituting identifiers.
    fn account(&self, index: usize) -> Option<KontoverbindungInternationalV1> {
        let a = self
            .data
            .auswahlliste_moeglicher_epaymentreferenzkonten
            .as_ref()?
            .moegliches_epaymentreferenzkonto
            .get(index)?;
        if a.iban.is_none()
            && (a.konto_depotnummer.is_none()
                || a.laenderkennzeichen.is_none()
                || a.kreditinstitutscode.is_none())
        {
            return None;
        }
        Some(KontoverbindungInternationalV1 {
            iban: a.iban.clone(),
            bic: a.bic.clone(),
            konto_depotnummer: a.konto_depotnummer.clone(),
            unterkontomerkmal: a.unterkontomerkmal.clone(),
            kreditinstitutskennung: a.laenderkennzeichen.map(|country| BankId {
                country,
                code: a.kreditinstitutscode.clone(),
            }),
        })
    }
}

/// User-selected registration details. Credentials are supplied before base64 encoding.
pub struct EpaymentRegistration {
    /// Index in the status reply's list of eligible reference accounts.
    pub account_index: usize,
    /// Username to register.
    pub username: Secret<String>,
    /// Password chosen by the user.
    pub password: Secret<String>,
    /// Delivery address supplied with informed user consent.
    pub address: LieferadresseV1,
    /// Optional telephone contact.
    pub phone: Option<TelefonnummerV1>,
    /// Email contact for this contract.
    pub email: EmailV1,
    /// Optional date of birth.
    pub birth_date: Option<jiff::civil::Date>,
    /// Opaque provider token, if issued.
    pub token: Option<Secret<String>>,
    /// Whether to require two factors on every payment.
    pub always_two_factor: Option<bool>,
    /// Selected TAN medium, if applicable.
    pub tan_medium: Option<String>,
    /// Offline authorization limit, required by some institutions.
    pub offline_limit: Option<Decimal>,
}

/// Bank-provided disclosures to review before making a declaration.
/// Treat both text and links as untrusted; the structured format is not HTML.
pub struct EpaymentConsent<'a> {
    /// Bank's unmodified confirmation text.
    pub text: &'a str,
    /// Whether the limited FinTS formatting vocabulary is permitted.
    pub structured: bool,
    /// Provider's terms link, when advertised.
    pub terms_url: Option<&'a str>,
    /// Bank-suggested label for the terms link.
    pub terms_link_label: Option<&'a str>,
}

/// Registration response, not an assertion that the contract is active.
pub struct EpaymentRegistrationReply {
    /// Untrusted redirect for the user interface; never fetched automatically.
    pub redirect_url: Option<String>,
    /// User decision sent by declaration if the bank required one.
    pub declaration: Option<CustomerDecision>,
    /// Informational confirmation text, if the bank did not require a declaration.
    pub notice: Option<String>,
}

/// Result of submitting an ePayment registration.
#[must_use = "dropping a review disables the client without notifying the bank"]
pub enum Outcome<'a, T: Transport> {
    /// The bank did not require a declaration.
    Complete(EpaymentRegistrationReply),
    /// Present the bank's disclosures before requesting a customer decision.
    Review(Pending<'a, T>),
}

/// Single-use declaration for the registration just submitted in this dialog.
///
/// Dropping this review or the unpolled [`Operation`] returned by
/// [`Self::decide`] or [`Self::cancel`] sends nothing to the bank.
/// Further requests fail with [`Error::Poisoned`].
#[must_use = "await `decide` or `cancel`; dropping a pending review poisons the client"]
pub struct Pending<'a, T: Transport> {
    /// Declaration bound to this registration.
    declaration: Declaration<'a, T>,
    /// Formatting rules and terms link advertised for this registration.
    params: ParameterEpaymentvertragRegistrierungV1,
    /// Original confirmation text.
    text: String,
    /// Redirect to return with the completed declaration.
    redirect_url: Option<String>,
}

impl<T: Transport> Pending<'_, T> {
    /// Borrows the original disclosures for presentation to the customer.
    pub fn terms(&self) -> EpaymentConsent<'_> {
        EpaymentConsent {
            text: &self.text,
            structured: self.params.bestaetigungstext_strukturiert,
            terms_url: self.params.urlteilnahmebedingungen.as_deref(),
            terms_link_label: self.params.linktext_zu_urlteilnahmebedingungen.as_deref(),
        }
    }

    /// Sends the customer's decision once, without resubmitting the registration.
    pub fn decide(
        self,
        decision: CustomerDecision,
    ) -> Operation<impl Future<Output = Result<EpaymentRegistrationReply, Error>>> {
        self.declaration.submit(
            self.text,
            decision,
            EpaymentRegistrationReply {
                redirect_url: self.redirect_url,
                declaration: Some(decision),
                notice: None,
            },
        )
    }

    /// Reports [`CustomerDecision::Cancelled`] via `HKWEK` (code `3`).
    ///
    /// Like [`Self::decide`], this returns the registration reply only after
    /// the bank confirms the declaration. An error disables the client; do not
    /// resubmit the registration.
    pub fn cancel(
        self,
    ) -> Operation<impl Future<Output = Result<EpaymentRegistrationReply, Error>>> {
        self.decide(CustomerDecision::Cancelled)
    }
}

/// Explicit contract mutation; deregistration is permanent.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum EpaymentAction {
    /// Block the contract without terminating it.
    Block,
    /// Restore a blocked contract.
    Unblock,
    /// Terminate the contract.
    Deregister,
}

impl EpaymentAction {
    /// Checks the permission flag and returns the status-change job's wire code.
    fn authorized_code(self, status: &EpaymentStatus) -> Option<&'static str> {
        let (flag, code) = match self {
            Self::Block => (status.data.epaymentvertrag_sperren, "S"),
            Self::Unblock => (status.data.epaymentvertrag_entsperren, "E"),
            Self::Deregister => (status.data.epaymentvertrag_deregistrieren, "D"),
        };
        (flag == Some(true)).then_some(code)
    }
}

/// Tests the default provider character class and the four required categories.
fn standard_credentials(value: &str) -> bool {
    let specials = b"@#$%&-._!?";
    value
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || specials.contains(&c))
        && value.bytes().any(|c| c.is_ascii_uppercase())
        && value.bytes().any(|c| c.is_ascii_lowercase())
        && value.bytes().any(|c| c.is_ascii_digit())
        && value.bytes().any(|c| specials.contains(&c))
}

/// Refuses unfamiliar validation expressions rather than evaluating bank-supplied code.
fn permitted(value: &str, expression: Option<&str>) -> bool {
    match expression {
        None
        | Some("[A-Za-z0-9@#$%&-._!?]*(?=.*[A-Z])(?=.*[a-z].*)(?=.*[0-9].*)(?=.*[@#$%&-._!?].*)") => {
            standard_credentials(value)
        }
        _ => false,
    }
}

/// Checks the provider's password bounds before base64 expansion.
fn valid_password(value: &str, provider: &EpaymentanbietermerkmaleV1) -> bool {
    let len = value.len() as u64;
    provider.passwortregeln_vorhanden != Some(true)
        && (1..=35).contains(&len)
        && (provider.minimale_laenge_passwort..=provider.maximale_laenge_passwort).contains(&len)
        && permitted(value, provider.erlaubte_zeichen_passwort.as_deref())
}

/// Encodes a username only after checking the decoded repertoire and length.
fn username(value: &Secret<String>, rules: &EpaymentanbietermerkmaleV1) -> Result<String, Error> {
    let value = value.reveal();
    if !(1..=50).contains(&value.len())
        || !permitted(value, rules.erlaubte_zeichen_benutzername.as_deref())
    {
        return Err(Error::Unsupported(
            "unsupported username or provider validation expression",
        ));
    }
    Ok(STANDARD.encode(value))
}

/// Enforces an affirmative flag in the contract's current state.
fn allowed(flag: Option<bool>) -> Result<(), Error> {
    if flag == Some(true) {
        Ok(())
    } else {
        Err(Error::Unsupported("action not offered for this contract"))
    }
}

impl<T: Transport> Client<T> {
    /// Checks general UPD rights for a contract order and negotiates its BPD.
    fn epayment_job(&self, job: &'static str) -> Result<(), Error> {
        self.capabilities().check_general(job)?;
        self.version(job, &[1])?;
        Ok(())
    }

    /// Rejects permissions or account choices from an older inquiry or another dialog.
    fn epayment_fresh(&self, status: &EpaymentStatus) -> Result<(), Error> {
        if status.binding
            != (
                self.capabilities().snapshot_id(),
                self.dialog.message_number(),
            )
        {
            return Err(Error::Protocol(
                "refresh ePayment status before changing the contract",
            ));
        }
        Ok(())
    }

    /// Checks both the status snapshot and the general contract permission.
    fn epayment_change(&self, job: &'static str, status: &EpaymentStatus) -> Result<(), Error> {
        self.epayment_fresh(status)?;
        self.epayment_job(job)
    }

    /// Resolves an offered reference account against the UPD and the bank's KTI policy.
    async fn epayment_reference(
        &mut self,
        job: &'static str,
        status: &EpaymentStatus,
        index: usize,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        let offered = status
            .account(index)
            .ok_or(Error::Unsupported("reference account not offered"))?;
        let id = {
            let mut rows = self.accounts().filter(|(_, row)| {
                offered
                    .iban
                    .as_ref()
                    .is_none_or(|iban| row.iban.as_ref() == Some(iban))
                    && offered.konto_depotnummer.as_ref().is_none_or(|number| {
                        row.account.as_ref().is_some_and(|n| {
                            &n.number == number
                                && n.subaccount == offered.unterkontomerkmal
                                && offered.kreditinstitutskennung.as_ref() == Some(&n.bank)
                        })
                    })
            });
            let (id, _) = rows
                .next()
                .ok_or(Error::Unsupported("reference account missing from UPD"))?;
            if rows.next().is_some() {
                return Err(Error::Protocol("ambiguous ePayment reference account"));
            }
            *id
        };
        self.capabilities().check_account(&id, job)?;
        self.account_identifiers(&id).await
    }

    /// Decodes a required operation-specific declaration from the current BPD.
    fn epayment_parameters<P: SegmentPayload>(&self) -> Result<P, Error> {
        self.capabilities()
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported(P::TYPE))?
            .decode_as()
            .map_err(Error::Decode)
    }

    /// Looks up a unique provider and its credential policy.
    fn epayment_provider(&self, id: u64) -> Result<EpaymentanbietermerkmaleV1, Error> {
        let p = self.epayment_parameters::<hi::Hibvss1>()?;
        let mut providers = p
            .parameter_abfrage_epaymentstatus
            .epayment_anbietermerkmale
            .into_iter()
            .filter(|p| p.epaymentanbieter == id);
        let provider = providers
            .next()
            .ok_or(Error::Unsupported("unknown ePayment provider"))?;
        if providers.next().is_some() {
            return Err(Error::Protocol("duplicate ePayment provider"));
        }
        Ok(provider)
    }

    /// Queries current permissions and eligible accounts, without reserving a username.
    pub fn epayment_status(
        &mut self,
        provider: u64,
    ) -> Operation<impl Future<Output = Result<EpaymentStatus, Error>>> {
        self.steps.clone().run(async move {
            self.epayment_provider(provider)?;
            self.epayment_status_order(provider, None).await
        })
    }

    /// Checks availability and reserves a proposed username for registration.
    pub fn reserve_epayment_username(
        &mut self,
        status: &EpaymentStatus,
        name: &Secret<String>,
    ) -> Operation<impl Future<Output = Result<EpaymentStatus, Error>>> {
        self.steps.clone().run(async move {
            allowed(status.data.epaymentvertrag_registrieren)?;
            self.epayment_fresh(status)?;
            let name = username(name, &self.epayment_provider(status.provider)?)?;
            self.epayment_status_order(status.provider, Some(name))
                .await
        })
    }

    /// Requires a unique, complete status response to either form of inquiry.
    async fn epayment_status_order(
        &mut self,
        provider: u64,
        name: Option<String>,
    ) -> Result<EpaymentStatus, Error> {
        self.epayment_job("HKBVS")?;
        let reply = self
            .exchange(hk::Hkbvs1 {
                epaymentanbieter: provider,
                epaymentbenutzername: name.clone(),
            })
            .await?;
        check_unpaged(&reply)?;
        let data: hi::Hibvs1 = single_record(&reply)?;
        if let Some(requested) = name {
            check_accepted(&reply)?;
            if data.epaymentbenutzername.as_ref() != Some(&requested) {
                return Err(Error::Protocol(
                    "bank did not confirm the requested username",
                ));
            }
        }
        Ok(EpaymentStatus {
            binding: (
                self.capabilities().snapshot_id(),
                self.dialog.message_number(),
            ),
            provider,
            data,
        })
    }

    /// Registers once and pauses for review if the bank requires a declaration.
    ///
    /// Redirects are not followed. Query status to check activation.
    pub fn register_epayment(
        &mut self,
        status: &EpaymentStatus,
        form: EpaymentRegistration,
    ) -> Operation<impl Future<Output = Result<Outcome<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            self.epayment_fresh(status)?;
            self.version("HKBVR", &[1])?;
            allowed(status.data.epaymentvertrag_registrieren)?;
            let p = self
                .epayment_parameters::<hi::Hibvrs1>()?
                .parameter_epaymentvertrag_registrierung;
            if p.willenserklaerung_erforderlich {
                self.epayment_job("HKWEK")?;
                self.preflight_authorization("HKWEK")?;
            }
            if p.offline_autorisierungslimit_erforderlich && form.offline_limit.is_none() {
                return Err(Error::Unsupported("offline authorization limit required"));
            }
            let rules = self.epayment_provider(status.provider)?;
            if !valid_password(form.password.reveal(), &rules) {
                return Err(Error::Unsupported(
                    "unsupported password or provider validation expression",
                ));
            }
            if form.tan_medium.as_ref().is_some_and(|medium| {
                !status
                    .data
                    .tanmediumliste
                    .iter()
                    .any(|entry| entry.bezeichnung_des_tanmediums.as_ref() == Some(medium))
            }) {
                return Err(Error::Unsupported(
                    "TAN medium not offered for registration",
                ));
            }
            let order = hk::Hkbvr1 {
                epaymentanbieter: status.provider,
                epaymentreferenzkonto: self
                    .epayment_reference("HKBVR", status, form.account_index)
                    .await?,
                epaymentbenutzername: username(&form.username, &rules)?,
                epaymentpasswort: STANDARD.encode(form.password.reveal()),
                epaymenttoken: form.token.map(Secret::reveal_into),
                lieferadresse: form.address,
                telefonnummer: form.phone,
                email: form.email,
                geburtsdatum: form.birth_date,
                epayment_zwei_faktor_authentifizierung_immer_nutzen: form.always_two_factor,
                bezeichnung_des_tanmediums: form.tan_medium,
                offline_autorisierungslimit: form.offline_limit,
            };
            let reply = self.exchange(order).await?;
            check_accepted(&reply)?;
            let result: hi::Hibvr1 = single_record(&reply)?;
            if !p.willenserklaerung_erforderlich {
                if result.bestaetigungscode.is_some() || result.auftragsreferenz.is_some() {
                    return Err(Error::Protocol(
                        "unexpected registration declaration; check contract status",
                    ));
                }
                return Ok(Outcome::Complete(EpaymentRegistrationReply {
                    redirect_url: result.redirect_url,
                    declaration: None,
                    notice: result.bestaetigungstext,
                }));
            }
            let text = result.bestaetigungstext.ok_or(Error::Protocol(
                "missing declaration text after registration; check contract status",
            ))?;
            self.mailbox_version("HKWEK", &[1])?;
            Ok(Outcome::Review(Pending {
                declaration: self.declaration(result.bestaetigungscode, result.auftragsreferenz),
                params: p,
                text,
                redirect_url: result.redirect_url,
            }))
        })
    }

    /// Sets the reference account to one of the eligible accounts in a status reply.
    pub fn change_epayment_reference_account(
        &mut self,
        status: &EpaymentStatus,
        account_index: usize,
        offline_limit: Option<Decimal>,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            self.epayment_fresh(status)?;
            self.version("HKBVA", &[1])?;
            allowed(status.data.epaymentvertrag_aendern)?;
            self.epayment_provider(status.provider)?;
            if self
                .epayment_parameters::<hi::Hibvas1>()?
                .offline_autorisierungslimit_erforderlich
                && offline_limit.is_none()
            {
                return Err(Error::Unsupported("offline authorization limit required"));
            }
            let account = self
                .epayment_reference("HKBVA", status, account_index)
                .await?;
            status_only(
                &self
                    .exchange(hk::Hkbva1 {
                        epaymentanbieter: status.provider,
                        epaymentreferenzkonto: account,
                        offline_autorisierungslimit: offline_limit,
                    })
                    .await?,
            )
        })
    }

    /// Changes a username and returns any redirect URL without visiting it.
    pub fn change_epayment_username(
        &mut self,
        status: &EpaymentStatus,
        name: &Secret<String>,
        token: Option<&Secret<String>>,
    ) -> Operation<impl Future<Output = Result<Option<String>, Error>>> {
        self.steps.clone().run(async move {
            self.epayment_change("HKBVB", status)?;
            allowed(status.data.epaymentvertrag_aendern)?;
            let rules = self.epayment_provider(status.provider)?;
            let reply = self
                .exchange(hk::Hkbvb1 {
                    epaymentanbieter: status.provider,
                    epaymentbenutzername: username(name, &rules)?,
                    epaymenttoken: token.map(|t| t.reveal().clone()),
                })
                .await?;
            check_accepted(&reply)?;
            Ok(single_record::<hi::Hibvb1>(&reply)?.redirect_url)
        })
    }

    /// Changes a password subject to both provider and job limits; returns any redirect.
    pub fn change_epayment_password(
        &mut self,
        status: &EpaymentStatus,
        password: &Secret<String>,
        token: Option<&Secret<String>>,
    ) -> Operation<impl Future<Output = Result<Option<String>, Error>>> {
        self.steps.clone().run(async move {
            self.epayment_change("HKBVP", status)?;
            allowed(status.data.epaymentvertrag_aendern)?;
            let rules = self.epayment_provider(status.provider)?;
            let p = self
                .epayment_parameters::<hi::Hibvps1>()?
                .parameter_epaymentvertrag_aenderung_passwort;
            let value = password.reveal();
            if !valid_password(value, &rules)
                || !(p.minimale_laenge_passwort..=p.maximale_laenge_passwort)
                    .contains(&(value.len() as u64))
                || p.erlaubte_zeichen
                    .as_ref()
                    .is_some_and(|e| !permitted(value, Some(e)))
            {
                return Err(Error::Unsupported(
                    "unsupported password or provider validation expression",
                ));
            }
            let reply = self
                .exchange(hk::Hkbvp1 {
                    epaymentanbieter: status.provider,
                    epaymentpasswort: STANDARD.encode(value),
                    epaymenttoken: token.map(|t| t.reveal().clone()),
                })
                .await?;
            check_accepted(&reply)?;
            Ok(single_record::<hi::Hibvp1>(&reply)?.redirect_url)
        })
    }

    /// Blocks a contract or deregisters it, sending exactly the selected action.
    pub fn disable_epayment(
        &mut self,
        status: &EpaymentStatus,
        action: EpaymentAction,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            self.epayment_change("HKBVD", status)?;
            self.epayment_provider(status.provider)?;
            action
                .authorized_code(status)
                .ok_or(Error::Unsupported("action not offered for this contract"))?;
            if action == EpaymentAction::Unblock {
                return Err(Error::Unsupported("unblock requires status-change order"));
            }
            status_only(
                &self
                    .exchange(hk::Hkbvd1 {
                        epaymentanbieter: status.provider,
                        epaymentvertrag_deregistrieren: (action == EpaymentAction::Deregister)
                            .then_some(true),
                        epaymentvertrag_sperren: (action == EpaymentAction::Block).then_some(true),
                    })
                    .await?,
            )
        })
    }

    /// Applies a bank-advertised status transition, with no fallback or replay.
    pub fn change_epayment_status(
        &mut self,
        status: &EpaymentStatus,
        action: EpaymentAction,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            self.epayment_change("HKBVE", status)?;
            self.epayment_provider(status.provider)?;
            let code = action
                .authorized_code(status)
                .ok_or(Error::Unsupported("action not offered for this contract"))?;
            let p = self
                .epayment_parameters::<hi::Hibves1>()?
                .parameter_epaymentvertrag_entsperren_status_aendern;
            if !p
                .erlaubte_codierung_entsperren_status_aendern
                .iter()
                .any(|c| c == code)
            {
                return Err(Error::Unsupported("transition not supported by bank"));
            }
            status_only(
                &self
                    .exchange(hk::Hkbve1 {
                        epaymentanbieter: status.provider,
                        entsperren_status_aendern: code.to_owned(),
                    })
                    .await?,
            )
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

    use super::{EpaymentAction, EpaymentRegistration, Outcome, Pending, valid_password};
    use crate::{
        client::{Client, Error, services::flow_tests::reply},
        dialog::DialogConfig,
        field::schema::{
            codes::CustomerDecision,
            layouts::{EmailV1, LieferadresseV1},
        },
        parse_message,
        segments::hi,
        transport::Transport,
    };

    /// Advertises a synthetic contract and loses the response to its blocking order.
    struct ContractBank {
        /// Exchanges including login.
        count: AtomicUsize,
        /// Whether the bank requires a declaration after registration.
        required: bool,
        /// Confirmation text and optional declaration evidence.
        confirmation: &'static str,
        /// Exact declaration expected after registration.
        declaration: &'static str,
        /// Feedback on the declaration, empty for a lost reply.
        feedback: &'static str,
    }

    impl Transport for ContractBank {
        type Error = io::Error;

        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.count.fetch_add(1, Ordering::Relaxed) + 1;
            let (order, response): (&str, &str) = match n {
                1 => (
                    "HKVVB:",
                    &format!(
                        concat!(
                            "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                            "HIBVSS:4:1:4+1+1+1+7:Provider:4:12:::'HIBVBS:5:1:4+1+1+1'HIBVDS:6:1:4+1+1+1'",
                            "HIPINS:7:1:4+1+1+0+:::::HKBVS:N:HKBVB:N:HKBVD:N:HKBVR:N:HKWEK:N:HKBVA:N:HKBVE:N:HKBVP:N'HIUPA:8:4:4+12345+4+0'",
                            "HIUPD:9:6:4+++12345+++Holder++++HKBVS:1+HKBVB:1+HKBVD:1+HKWEK:1+HKBVE:1+HKBVP:1'",
                            "HIBVRS:10:1:4+1+1+1+J:{}:N:https?://provider.invalid/terms:Read'HIWEKS:11:1:4+1+1+1+N'",
                            "HIUPD:12:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKBVR:1+HKBVA:1'",
                            "HIBVAS:13:1:4+1+1+1+J'HIBVPS:14:1:4+1+1+1+6:10'HIBVES:15:1:4+1+1+1+E'"
                        ),
                        if self.required { "J" } else { "N" }
                    ),
                ),
                2 => (
                    "HKBVS:3:1+7'",
                    "HIRMG:2:2+0010::OK'HIBVS:3:1:3++::1234567::280:10020030::::++++++++++J'",
                ),
                3 => (
                    "HKBVS:3:1+7+QWI5IQ=='",
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Reserved'HIBVS:4:1:3++::1234567::280:10020030::::+QWI5IQ==+++++++++J'",
                ),
                4 => (
                    "HKBVR:3:1+::1234567::280:10020030+7+QWI5IQ==",
                    &format!(
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Received'HIBVR:4:1:3+https?://provider.invalid/start+{}'",
                        self.confirmation
                    ),
                ),
                5 => (self.declaration, self.feedback),
                6 | 8 | 10 | 14 => (
                    "HKBVS:3:1+7'",
                    "HIRMG:2:2+0010::OK'HIBVS:3:1:3++::1234567::280:10020030::::++++++++++N+J+J'",
                ),
                7 => (
                    "HKBVB:3:1+7+QWI5IQ=='",
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::changed'HIBVB:4:1:3+https?://provider.invalid/'",
                ),
                9 => (
                    "HKBVA:3:1+7+::1234567::280:10020030+5,'",
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::changed'",
                ),
                11 => (
                    "HKBVP:3:1+7+UGFzczkh'",
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::changed'HIBVP:4:1:3'",
                ),
                12 => (
                    "HKBVS:3:1+7'",
                    "HIRMG:2:2+0010::OK'HIBVS:3:1:3++++++++++++N+N+N+J'",
                ),
                13 => (
                    "HKBVE:3:1+7+E'",
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::unblocked'",
                ),
                15 => ("HKBVD:3:1+7++J'", ""),
                _ => panic!("unexpected order or replay"),
            };
            let outer = parse_message(bytes).expect("test envelope");
            let inner = outer
                .iter()
                .find(|s| s.seg_type() == "HNVSD")
                .expect("container")
                .de(0, 0)
                .expect("signed payload");
            assert!(
                inner.windows(order.len()).any(|w| w == order.as_bytes()),
                "unexpected request at {n}"
            );
            if n == 5 {
                assert_eq!(parse_message(inner).expect("signed declaration").len(), 3);
            }
            if response.is_empty() {
                return Err(io::Error::other("reply lost"));
            }
            Ok(reply(n, response))
        }
    }

    /// Configures the registration parameters and the bank's actual reply.
    fn client(required: bool, confirmation: &'static str) -> Client<ContractBank> {
        Client::new(
            ContractBank {
                count: AtomicUsize::new(0),
                required,
                confirmation,
                declaration: "HKWEK:3:1+3++@2@id+ref'",
                feedback: "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Recorded'",
            },
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        )
    }

    /// Reserves a username and submits one registration.
    async fn register(
        client: &mut Client<ContractBank>,
    ) -> Result<Outcome<'_, ContractBank>, Error> {
        assert!(matches!(
            client.login().await.expect("test login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        assert!(client.epayment_status(99).await.is_err());
        let before = client
            .epayment_status(7)
            .await
            .expect("registration status");
        let before = client
            .reserve_epayment_username(&before, &Secret::new("Ab9!".into()))
            .await
            .expect("reserve username");
        let form = EpaymentRegistration {
            account_index: 0,
            username: Secret::new("Ab9!".into()),
            password: Secret::new("Pass9!".into()),
            address: LieferadresseV1 {
                adresstyp: None,
                vorname_fuer_lieferadresse: None,
                nachname_fuer_lieferadresse: None,
                adresszusatz: None,
                strasse: None,
                hausnummer: None,
                postfach: None,
                plz: "12345".into(),
                ort: "Ort".into(),
                auslaendischer_postcode: None,
                laenderkennzeichen: None,
            },
            phone: None,
            email: EmailV1 {
                art_der_erreichbarkeit: None,
                emailadresse: "test@example.invalid".into(),
            },
            birth_date: None,
            token: None,
            always_two_factor: None,
            tan_medium: None,
            offline_limit: None,
        };
        client.register_epayment(&before, form).await
    }

    /// Preserves the notice and redirect without sending a declaration.
    #[tokio::test]
    async fn registration_without_review() {
        let mut client = client(false, "Notice");
        let Outcome::Complete(reply) = register(&mut client).await.expect("registration") else {
            panic!("unexpected declaration")
        };
        assert_eq!(reply.notice.as_deref(), Some("Notice"));
        assert_eq!(
            reply.redirect_url.as_deref(),
            Some("https://provider.invalid/start")
        );
        assert_eq!(reply.declaration, None);
        assert_eq!(client.transport.count.load(Ordering::Relaxed), 4);
        client.ensure_active().expect("dialog remains usable");
    }

    /// Rejects inconsistent evidence before exposing a decision or a receipt.
    #[tokio::test]
    async fn registration_requires_consistent_disclosures() {
        for (required, confirmation) in [(true, "+@2@id+ref"), (false, "Terms+@2@id+ref")] {
            let mut client = client(required, confirmation);
            assert!(matches!(
                register(&mut client).await,
                Err(Error::Protocol(_))
            ));
            assert_eq!(client.transport.count.load(Ordering::Relaxed), 4);
        }
    }

    /// Stops after registration, before sending the required declaration.
    async fn review(client: &mut Client<ContractBank>) -> Pending<'_, ContractBank> {
        let Outcome::Review(pending) = register(client).await.expect("registration") else {
            panic!("missing review")
        };
        pending
    }

    /// Sends the cancellation with the original code and retains the redirect.
    #[tokio::test]
    async fn cancel_registration() {
        let mut client = client(true, "Terms+@2@id+ref");
        let pending = review(&mut client).await;
        let reply = pending.cancel().await.expect("declaration");
        assert_eq!(reply.declaration, Some(CustomerDecision::Cancelled));
        assert_eq!(
            reply.redirect_url.as_deref(),
            Some("https://provider.invalid/start")
        );
        assert_eq!(reply.notice, None);
        client
            .epayment_status(7)
            .await
            .expect("status after cancellation");
        assert_eq!(client.transport.count.load(Ordering::Relaxed), 6);
    }

    /// Losing the cancellation reply must not replay either order.
    #[tokio::test]
    async fn lost_registration_cancellation() {
        let mut client = client(true, "Terms+@2@id+ref");
        client.transport.feedback = "";
        let result = review(&mut client).await.cancel().await;
        assert!(matches!(result, Err(Error::Transport(_))));
        assert!(matches!(
            client.epayment_status(7).await,
            Err(Error::Poisoned)
        ));
        assert_eq!(client.transport.count.load(Ordering::Relaxed), 5);
    }

    /// Dropping either the review or its unpolled cancellation is local only.
    #[tokio::test]
    async fn abandon_registration_review() {
        for cancel in [false, true] {
            let mut client = client(true, "Terms+@2@id+ref");
            let pending = review(&mut client).await;
            if cancel {
                drop(pending.cancel());
            } else {
                drop(pending);
            }
            assert!(matches!(
                client.epayment_status(7).await,
                Err(Error::Poisoned)
            ));
            assert_eq!(client.transport.count.load(Ordering::Relaxed), 4);
        }
    }

    /// Verifies the reviewed declaration and subsequent contract changes.
    #[tokio::test]
    async fn contract_workflow() {
        let mut client = client(true, "Terms+@2@id+ref");
        client.transport.declaration = "HKWEK:3:1+1++@2@id+ref'";
        let pending = review(&mut client).await;
        let consent = pending.terms();
        assert_eq!(consent.text, "Terms");
        assert!(consent.structured);
        assert_eq!(consent.terms_url, Some("https://provider.invalid/terms"));
        assert_eq!(consent.terms_link_label, Some("Read"));
        let signup = pending
            .decide(CustomerDecision::Accepted)
            .await
            .expect("declaration");
        assert_eq!(signup.declaration, Some(CustomerDecision::Accepted));
        assert_eq!(
            signup.redirect_url.as_deref(),
            Some("https://provider.invalid/start")
        );
        assert_eq!(signup.notice, None);
        let s = client.epayment_status(7).await.expect("contract");
        assert!(
            client
                .disable_epayment(&s, EpaymentAction::Deregister)
                .await
                .is_err()
        );
        let redirect = client
            .change_epayment_username(&s, &Secret::new("Ab9!".into()), None)
            .await
            .expect("change username");
        assert_eq!(redirect.as_deref(), Some("https://provider.invalid/"));
        assert!(
            client
                .disable_epayment(&s, EpaymentAction::Block)
                .await
                .is_err()
        );
        let accounts = client.epayment_status(7).await.expect("account choices");
        assert!(
            client
                .change_epayment_reference_account(&accounts, 0, None)
                .await
                .is_err()
        );
        client
            .change_epayment_reference_account(&accounts, 0, Some("5,".parse().expect("limit")))
            .await
            .expect("change reference account");
        let credentials = client
            .epayment_status(7)
            .await
            .expect("credential permission");
        assert!(
            client
                .change_epayment_password(&credentials, &Secret::new("Ab9!".into()), None)
                .await
                .is_err()
        );
        assert!(
            client
                .change_epayment_password(&credentials, &Secret::new("Pass9!".into()), None)
                .await
                .expect("password change")
                .is_none()
        );
        let blocked = client.epayment_status(7).await.expect("blocked contract");
        client
            .change_epayment_status(&blocked, EpaymentAction::Unblock)
            .await
            .expect("unblock");
        let fresh = client.epayment_status(7).await.expect("fresh permissions");
        assert!(matches!(
            client.disable_epayment(&fresh, EpaymentAction::Block).await,
            Err(Error::Transport(_))
        ));
    }

    /// Enforces advertised bounds on the cleartext rather than its base64 size.
    #[test]
    fn credential_bounds() {
        let segments = parse_message(b"HIBVSS:4:1:4+1+1+1+7:Provider:5:8:::'").expect("fixture");
        let bpd = segments[0].decode_as::<hi::Hibvss1>().expect("parameters");
        let rules = &bpd
            .parameter_abfrage_epaymentstatus
            .epayment_anbietermerkmale[0];
        assert!(valid_password("Abcd1!", rules));
        assert!(!valid_password("Ab1!", rules));
        assert!(!valid_password("Abcdefgh1!", rules));
        assert!(!valid_password("Abcde1", rules));
    }
}
