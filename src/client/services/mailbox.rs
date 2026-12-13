//! Manages mailbox deliveries, documents and customer declarations.

use std::collections::HashSet;

use super::{check_unpaged, next_page, records, single_record, status_only};
use crate::{
    client::{
        Client, Error, capabilities::AccountId, confirmation::Declaration, operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::schema::{
        codes::CustomerDecision,
        layouts::{KontoverbindungInternationalV1, KonversationV1, NachrichtentypinformationV1},
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// A downloaded mailbox message, including any conversation and attachment.
pub enum MailboxContents {
    /// Original document layout.
    Document(hi::Hikaa1),
    /// Document layout with optional conversation details.
    WithConversation(hi::Hikaa2),
}

/// A delivered document bound to the dialog which retrieved it.
pub struct MailboxDocument {
    /// Bank-supplied bytes and metadata.
    contents: MailboxContents,
    /// Scope of this document ID.
    snapshot: u128,
}

impl MailboxDocument {
    /// Borrows the contents for archival, display or conversation review.
    pub fn contents(&self) -> &MailboxContents {
        &self.contents
    }
}

/// A mailbox listing bound to the dialog which enumerated it.
pub struct MailboxEntry {
    /// Bank-supplied metadata.
    entry: hi::Hipof1,
    /// Scope of this document ID.
    snapshot: u128,
}

impl MailboxEntry {
    /// Borrows the bank's listing, including status and available formats.
    pub fn details(&self) -> &hi::Hipof1 {
        &self.entry
    }
}

/// Bank-issued identifier for a generated statement in this dialog.
pub struct MailboxId {
    /// Opaque document ID.
    id: String,
    /// Scope of this document ID.
    snapshot: u128,
}

impl MailboxId {
    /// Returns the bank's document ID.
    pub fn as_str(&self) -> &str {
        &self.id
    }
}

/// Selects a listed message or a bank-supported bulk download.
pub enum MailboxSelection<'a> {
    /// One listed message, optionally in a listed format.
    Message(&'a MailboxEntry, Option<&'a str>),
    /// A bank-issued document ID, for example from statement generation.
    ById(&'a MailboxId),
    /// Every available document.
    All,
    /// Current documents only.
    Current,
}

/// Requires a result or the bank's explicit no-data feedback.
fn mailbox_records<R: SegmentPayload>(page: &ResponseSegments) -> Result<Vec<R>, Error> {
    let rows = records(page)?;
    let empty = page.codes.iter().any(|c| c.message.code() == "3010");
    if rows.is_empty() != empty || (empty && page.codes.iter().any(|c| c.message.code() == "3040"))
    {
        return Err(Error::Protocol("missing mailbox data"));
    }
    Ok(rows)
}

/// Terms to present before soliciting a decision. Treat bank text as untrusted.
pub struct MailboxTerms {
    /// Exact bank text; do not normalize it before confirming.
    pub text: String,
    /// Whether FinTS text-formatting instructions are meaningful.
    pub structured: bool,
}

/// Validates the complete page before delivering it or releasing a receipt code.
fn deliver_mailbox_page(
    docs: Vec<MailboxContents>,
    id: Option<&str>,
    format: Option<&str>,
    receipt: bool,
    more: bool,
    store: &mut impl FnMut(MailboxContents) -> Result<(), Error>,
) -> Result<Option<Vec<u8>>, Error> {
    if id.is_some() && (more || docs.len() > 1) {
        return Err(Error::Protocol("ambiguous individual mailbox document"));
    }
    let mut receipt_code = None;
    for doc in &docs {
        let (docid, typ, code) = match doc {
            MailboxContents::Document(d) => (&d.dokumentid, &d.formattyp, &d.quittungscode),
            MailboxContents::WithConversation(d) => {
                if d.formattyp == "8"
                    && (d.konversationsmodus.is_none() || d.konversation.is_none())
                {
                    return Err(Error::Protocol("missing mailbox conversation details"));
                }
                (&d.dokumentid, &d.formattyp, &d.quittungscode)
            }
        };
        if id.is_some_and(|i| i != docid) || format.is_some_and(|f| f != typ) {
            return Err(Error::Protocol(
                "bank returned a different mailbox document",
            ));
        }
        if let Some(code) = code
            && (!receipt || receipt_code.replace(code.clone()).is_some())
        {
            return Err(Error::Protocol("unexpected or ambiguous mailbox receipt"));
        }
    }
    for doc in docs {
        store(doc)?;
    }
    Ok(receipt_code)
}

/// Outcome of a subscription change, retaining the bank's terms.
pub struct MailboxConfirmation {
    /// Terms presented by the bank.
    pub terms: MailboxTerms,
    /// Customer decision submitted when the bank requires a declaration.
    pub decision: Option<CustomerDecision>,
}

/// Result of selecting mailbox message types.
#[must_use = "dropping a review disables the client without notifying the bank"]
pub enum Outcome<'a, T: Transport> {
    /// The bank did not require a declaration.
    Complete(MailboxConfirmation),
    /// Present the exact terms before requesting a customer decision.
    Review(Pending<'a, T>),
}

/// Single-use declaration for the selection just submitted in this dialog.
///
/// Dropping this review or the unpolled [`Operation`] returned by
/// [`Self::decide`] or [`Self::cancel`] sends nothing to the bank.
/// Further requests fail with [`Error::Poisoned`].
#[must_use = "await `decide` or `cancel`; dropping a pending review poisons the client"]
pub struct Pending<'a, T: Transport> {
    /// Declaration bound to this selection.
    declaration: Declaration<'a, T>,
    /// Original confirmation text and formatting rules.
    terms: MailboxTerms,
}

impl<T: Transport> Pending<'_, T> {
    /// Borrows the bank's terms without allowing changes to the declaration.
    pub fn terms(&self) -> &MailboxTerms {
        &self.terms
    }

    /// Sends the customer's decision once, without resubmitting the selection.
    pub fn decide(
        self,
        decision: CustomerDecision,
    ) -> Operation<impl Future<Output = Result<MailboxConfirmation, Error>>> {
        self.declaration.submit(
            self.terms.text.clone(),
            decision,
            MailboxConfirmation {
                terms: self.terms,
                decision: Some(decision),
            },
        )
    }

    /// Reports [`CustomerDecision::Cancelled`] via `HKWEK` (code `3`).
    ///
    /// Like [`Self::decide`], this returns the original terms only after the
    /// bank confirms the declaration. An error disables the client; do not
    /// resubmit the selection.
    pub fn cancel(self) -> Operation<impl Future<Output = Result<MailboxConfirmation, Error>>> {
        self.decide(CustomerDecision::Cancelled)
    }
}

impl<T: Transport> Client<T> {
    /// Checks non-account permissions before selecting an advertised layout.
    pub(super) fn mailbox_version(
        &self,
        job: &'static str,
        versions: &[u16],
    ) -> Result<u16, Error> {
        self.capabilities().check_general(job)?;
        let version = self.version(job, versions)?;
        self.preflight_authorization(job)?;
        Ok(version)
    }

    /// Reads a job-specific parameter body without assuming bank defaults.
    fn mailbox_parameter<P: SegmentPayload>(&self) -> Result<P, Error> {
        self.capabilities()
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported(P::TYPE))?
            .decode_as()
            .map_err(Error::Decode)
    }

    /// Selects an account in this dialog and checks its job permissions.
    async fn mailbox_account(
        &mut self,
        id: &AccountId,
        job: &'static str,
        parameter: &'static str,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        self.capabilities().negotiate(id, job, parameter, &[1])?;
        self.preflight_authorization(job)?;
        self.account_identifiers(id).await
    }

    /// Replaces all selected message types after checking current availability.
    pub fn select_mailbox_message_types(
        &mut self,
        types: &[String],
    ) -> Operation<impl Future<Output = Result<Outcome<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            self.mailbox_version("HKAPN", &[1])?;
            let params = self.mailbox_parameter::<hi::Hiapns1>()?;
            let required = params.willenserklaerung_erforderlich;
            if required {
                self.mailbox_version("HKWEK", &[1])?;
            }
            let offered = self.mailbox_message_types().await?;
            let mut seen = HashSet::new();
            if types.is_empty()
                || types
                    .iter()
                    .any(|t| !seen.insert(t) || !offered.iter().any(|o| o.nachrichtentyp == *t))
            {
                return Err(Error::Unsupported("invalid mailbox type selection"));
            }
            let reply = self
                .exchange(hk::Hkapn1 {
                    nachrichtentyp: types.to_vec(),
                })
                .await?;
            check_unpaged(&reply)?;
            let result: hi::Hiapn1 = single_record(&reply)?;
            let terms = MailboxTerms {
                text: result.bestaetigungstext,
                structured: params.bestaetigungstext_strukturiert,
            };
            if !required {
                return Ok(Outcome::Complete(MailboxConfirmation {
                    terms,
                    decision: None,
                }));
            }
            self.mailbox_version("HKWEK", &[1])?;
            Ok(Outcome::Review(Pending {
                declaration: self.declaration(result.bestaetigungscode, result.auftragsreferenz),
                terms,
            }))
        })
    }

    /// Generates a statement in the mailbox and returns its ID if assigned.
    pub fn generate_mailbox_statement(
        &mut self,
        id: &AccountId,
        number: u64,
        year: Option<u64>,
    ) -> Operation<impl Future<Output = Result<Option<MailboxId>, Error>>> {
        self.steps.clone().run(async move {
            let account = self.mailbox_account(id, "HKAPE", "HIAPES").await?;
            let reply = self
                .exchange(hk::Hkape1 {
                    kontoverbindung_international: account,
                    kontoauszugsnummer: number,
                    kontoauszugsjahr: year,
                })
                .await?;
            check_unpaged(&reply)?;
            Ok(single_record::<hi::Hiape1>(&reply)?
                .dokumentid
                .map(|id| MailboxId {
                    id,
                    snapshot: self.capabilities().snapshot_id(),
                }))
        })
    }

    /// Deletes listed documents only if their read status permits it.
    pub fn delete_mailbox_messages(
        &mut self,
        messages: &[&MailboxEntry],
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            self.mailbox_version("HKPNL", &[1])?;
            let unread = self
                .mailbox_parameter::<hi::Hipnls1>()?
                .loeschung_ungelesener_nachrichten_erlaubt;
            let mut seen = HashSet::new();
            if messages.is_empty()
                || messages.iter().any(|m| {
                    m.snapshot != self.capabilities().snapshot_id()
                        || !seen.insert(&m.entry.dokumentid)
                })
            {
                return Err(Error::Unsupported("invalid mailbox deletion"));
            }
            if !unread {
                let current = self.list_mailbox_messages(None).await?;
                if !messages.iter().all(|m| {
                    current.iter().any(|c| {
                        c.entry.dokumentid == m.entry.dokumentid && c.entry.nachricht_abgerufen
                    })
                }) {
                    return Err(Error::Unsupported("unread or unavailable mailbox message"));
                }
            }
            let reply = self
                .exchange(hk::Hkpnl1 {
                    dokumentid: messages
                        .iter()
                        .map(|m| m.entry.dokumentid.clone())
                        .collect(),
                })
                .await?;
            status_only(&reply)
        })
    }

    /// Reads all correlated pages, without retrying a failed exchange.
    async fn mailbox_pages<Q: SegmentPayload, R: SegmentPayload>(
        &mut self,
        make: impl Fn(Option<String>) -> Q,
    ) -> Result<Vec<R>, Error> {
        let mut result = Vec::new();
        let mut seen = HashSet::new();
        let mut cursor = None;
        loop {
            let page = self.exchange(make(cursor)).await?;
            result.extend(mailbox_records::<R>(&page)?);
            cursor = next_page(&page, &mut seen)?;
            if cursor.is_none() {
                return Ok(result);
            }
        }
    }

    /// Lists the message types the customer can subscribe to.
    pub fn mailbox_message_types(
        &mut self,
    ) -> Operation<impl Future<Output = Result<Vec<NachrichtentypinformationV1>, Error>>> {
        self.steps.clone().run(async move {
            self.mailbox_version("HKPNA", &[1])?;
            let pages: Vec<hi::Hipna1> = self
                .mailbox_pages(|aufsetzpunkt| hk::Hkpna1 {
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt,
                })
                .await?;
            Ok(pages
                .into_iter()
                .flat_map(|p| p.nachrichtentypinformation)
                .collect())
        })
    }

    /// Lists mailboxes the customer may access and the associated permissions.
    pub fn mailbox_permissions(
        &mut self,
    ) -> Operation<impl Future<Output = Result<Vec<hi::Hipba1>, Error>>> {
        self.steps.clone().run(async move {
            self.mailbox_version("HKPBA", &[1])?;
            self.mailbox_pages(|aufsetzpunkt| hk::Hkpba1 {
                maximale_anzahl_eintraege: None,
                aufsetzpunkt,
            })
            .await
        })
    }

    /// Lists mailbox messages with their read and receipt status.
    pub fn list_mailbox_messages(
        &mut self,
        message_type: Option<&str>,
    ) -> Operation<impl Future<Output = Result<Vec<MailboxEntry>, Error>>> {
        self.steps.clone().run(async move {
            self.mailbox_version("HKPOF", &[1])?;
            let p = self
                .mailbox_parameter::<hi::Hipofs1>()?
                .parameter_postfach_nachrichtenliste_anfordern;
            if message_type.is_some_and(|t| {
                !p.nachrichtentyp_erlaubt
                    || !p
                        .nachrichtentyp_codiert
                        .iter()
                        .any(|entry| entry.split(';').next() == Some(t))
            }) {
                return Err(Error::Unsupported("mailbox type filter unavailable"));
            }
            let rows = self
                .mailbox_pages(|aufsetzpunkt| hk::Hkpof1 {
                    nachrichtentyp: message_type.map(str::to_owned),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt,
                })
                .await?;
            let snapshot = self.capabilities().snapshot_id();
            Ok(rows
                .into_iter()
                .map(|entry| MailboxEntry { entry, snapshot })
                .collect())
        })
    }

    /// Delivers each document to `store` before acknowledging its receipt.
    ///
    /// Return success from `store` only after retaining the document. An error
    /// stops the download without sending a receipt for that page. Previously
    /// delivered documents remain with the caller even on transport failure.
    pub fn read_mailbox_messages(
        &mut self,
        selection: MailboxSelection<'_>,
        mut store: impl FnMut(MailboxDocument) -> Result<(), Error>,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            let v = self.mailbox_version("HKKAA", &[1, 2])?;
            let (bulk, formats, receipt, offered) = if v == 1 {
                let p = self
                    .mailbox_parameter::<hi::Hikaas1>()?
                    .parameter_postfachnachricht_abrufen;
                (
                    p.alle_dokumente_erlaubt,
                    p.formattyp_erlaubt,
                    p.quittierung_fallweise_benoetigt,
                    p.formatinformation_codiert,
                )
            } else {
                let p = self
                    .mailbox_parameter::<hi::Hikaas2>()?
                    .parameter_postfachnachricht_abrufen;
                (
                    p.alle_dokumente_erlaubt,
                    p.formattyp_erlaubt,
                    p.quittierung_fallweise_benoetigt,
                    p.formatinformation_codiert,
                )
            };
            let snapshot = self.capabilities().snapshot_id();
            let (id, format, all) = match selection {
                MailboxSelection::Message(entry, f) => {
                    if entry.snapshot != snapshot {
                        return Err(Error::Unsupported(
                            "mailbox entry belongs to another dialog",
                        ));
                    }
                    let m = &entry.entry;
                    if f.is_some_and(|t| {
                        !formats
                            || !offered
                                .iter()
                                .any(|entry| entry.split(';').next() == Some(t))
                            || !m.formatinformation.iter().any(|a| a.formattyp == t)
                    }) {
                        return Err(Error::Unsupported("mailbox format unavailable"));
                    }
                    (Some(m.dokumentid.clone()), f.map(str::to_owned), None)
                }
                MailboxSelection::ById(id) => {
                    if id.snapshot != snapshot {
                        return Err(Error::Unsupported("mailbox ID belongs to another dialog"));
                    }
                    (Some(id.id.clone()), None, None)
                }
                MailboxSelection::All | MailboxSelection::Current if bulk && !receipt => (
                    None,
                    None,
                    Some(
                        if matches!(selection, MailboxSelection::All) {
                            "1"
                        } else {
                            "2"
                        }
                        .to_owned(),
                    ),
                ),
                _ => {
                    return Err(Error::Unsupported(
                        "bulk mailbox retrieval unavailable or may need individual receipts",
                    ));
                }
            };
            if receipt {
                self.mailbox_version("HKQTG", &[1])?;
            }
            let mut seen = HashSet::new();
            let mut cursor = None;
            loop {
                let (page, docs) = if v == 1 {
                    let page = self
                        .exchange(hk::Hkkaa1 {
                            dokumentid: id.clone(),
                            formattyp: format.clone(),
                            alle_dokumente: all.clone(),
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: cursor,
                        })
                        .await?;
                    let docs: Vec<_> = mailbox_records::<hi::Hikaa1>(&page)?
                        .into_iter()
                        .map(MailboxContents::Document)
                        .collect();
                    (page, docs)
                } else {
                    let page = self
                        .exchange(hk::Hkkaa2 {
                            dokumentid: id.clone(),
                            formattyp: format.clone(),
                            alle_dokumente: all.clone(),
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: cursor,
                        })
                        .await?;
                    let docs = mailbox_records::<hi::Hikaa2>(&page)?
                        .into_iter()
                        .map(MailboxContents::WithConversation)
                        .collect();
                    (page, docs)
                };
                cursor = next_page(&page, &mut seen)?;
                if let Some(code) = deliver_mailbox_page(
                    docs,
                    id.as_deref(),
                    format.as_deref(),
                    receipt,
                    cursor.is_some(),
                    &mut |contents| store(MailboxDocument { contents, snapshot }),
                )? {
                    self.mailbox_receipt(Some(code)).await?;
                }
                if cursor.is_none() {
                    return Ok(());
                }
            }
        })
    }

    /// Starts a conversation or replies to an open, downloaded conversation.
    pub fn send_mailbox_conversation(
        &mut self,
        subject: String,
        text: String,
        previous: Option<&MailboxDocument>,
        contact_indices: &[u8],
        subject_index: Option<u8>,
    ) -> Operation<impl Future<Output = Result<hi::Hipks1, Error>>> {
        self.steps.clone().run(async move {
            self.mailbox_version("HKPKS", &[1])?;
            let p = self.mailbox_parameter::<hi::Hipkss1>()?;
            if subject_index.is_some_and(|i| {
                previous.is_some()
                    || !p.permits_subject_area
                    || !p.subject_areas.iter().any(|a| a.index == i)
            }) || contact_indices.iter().any(|i| {
                !p.permits_contact_method || !p.contact_methods.iter().any(|a| a.index == *i)
            }) {
                return Err(Error::Unsupported("mailbox routing not offered"));
            }
            let previous = match previous {
                Some(MailboxDocument {
                    snapshot,
                    contents: MailboxContents::WithConversation(prev),
                }) if *snapshot == self.capabilities().snapshot_id() => Some(prev),
                Some(_) => return Err(Error::Unsupported("not a conversation in this dialog")),
                None => None,
            };
            let history = if let Some(prev) = previous {
                if prev.formattyp != "8" || prev.konversationsmodus != Some(true) {
                    return Err(Error::Unsupported(
                        "mailbox conversation is not open for reply",
                    ));
                }
                let prev = prev
                    .konversation
                    .as_ref()
                    .ok_or(Error::Protocol("missing mailbox conversation"))?;
                let history = [
                    prev.kundenberater.as_deref(),
                    prev.telefon.as_deref(),
                    prev.telefaxnummer.as_deref(),
                    prev.emailadresse.as_deref(),
                    prev.konversationsantwort.as_deref(),
                    prev.konversationstext.as_deref(),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
                (!history.is_empty()).then_some(history)
            } else {
                None
            };
            let reply = self
                .exchange(hk::Hkpks1 {
                    sachgebietsindex: subject_index.map(u64::from),
                    dokumentid: previous.map(|p| p.dokumentid.clone()),
                    betrefftext: subject,
                    konversation: KonversationV1 {
                        kundenberater: None,
                        telefon: None,
                        telefaxnummer: None,
                        emailadresse: None,
                        konversationsantwort: history,
                        konversationstext: Some(text),
                        dateiname: None,
                    },
                    kontaktartindex: contact_indices.iter().copied().map(u64::from).collect(),
                    dateiname: None,
                })
                .await?;
            check_unpaged(&reply)?;
            single_record(&reply)
        })
    }

    /// Acknowledges the immediately preceding response in this dialog.
    pub(crate) async fn mailbox_receipt(&mut self, code: Option<Vec<u8>>) -> Result<(), Error> {
        self.mailbox_version("HKQTG", &[1])?;
        self.service_receipt(code).await
    }
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{Error, MailboxContents, Outcome, Pending, deliver_mailbox_page, mailbox_records};
    use crate::{
        client::{Client, login::LoginStep, services::flow_tests::reply},
        dialog::{
            DialogConfig,
            request::{ResponseCode, ResponseSegments},
        },
        field::schema::codes::CustomerDecision,
        parse_message,
        segments::hi::Hipna1,
        transport::Transport,
    };

    /// Offers one subscription and checks the exact declaration, if required.
    struct MailboxBank {
        /// Exchanges including login.
        count: AtomicUsize,
        /// Whether selection requires a customer decision.
        required: bool,
        /// Feedback for the declaration.
        feedback: &'static str,
    }

    impl Transport for MailboxBank {
        type Error = Infallible;

        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.count.fetch_add(1, Ordering::Relaxed) + 1;
            let (order, response): (&str, &str) = match n {
                1 => (
                    "HKVVB:",
                    &format!(
                        concat!(
                            "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                            "HIPNAS:4:1:4+1+1+1+N'HIAPNS:5:1:4+1+1+1+J:{}'HIWEKS:6:1:4+1+1+1+N'",
                            "HIPINS:7:1:4+1+1+0+:::::HKPNA:N:HKAPN:N:HKWEK:N'HIUPA:8:4:4+12345+4+0'",
                            "HIUPD:9:6:4+++12345+++Holder++++HKPNA:1+HKAPN:1+HKWEK:1'"
                        ),
                        if self.required { "J" } else { "N" }
                    ),
                ),
                2 | 5 => ("HKPNA:3:1'", "HIRMG:2:2+0010::OK'HIPNA:3:1:3+001:Letters'"),
                3 => (
                    "HKAPN:3:1+001'",
                    "HIRMG:2:2+0010::OK'HIAPN:3:1:3+Read?+this++ref'",
                ),
                4 if self.required => ("HKWEK:3:1+3+Read?+this++ref'", self.feedback),
                _ => panic!("unexpected order or replay"),
            };
            let outer = parse_message(bytes).expect("test envelope");
            let inner = outer[2].de(0, 0).expect("signed payload");
            if n == 4 {
                assert_eq!(parse_message(inner).expect("signed declaration").len(), 3);
            }
            assert!(
                inner.windows(order.len()).any(|w| w == order.as_bytes()),
                "unexpected request at {n}"
            );
            Ok(reply(n, response))
        }
    }

    /// Opens a synthetic dialog with the selected declaration policy.
    async fn mailbox_client(required: bool, feedback: &'static str) -> Client<MailboxBank> {
        let mut client = Client::new(
            MailboxBank {
                count: AtomicUsize::new(0),
                required,
                feedback,
            },
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("test login"),
            LoginStep::Ready(_)
        ));
        client
    }

    /// Submits the selection but stops before its declaration.
    async fn review(client: &mut Client<MailboxBank>) -> Pending<'_, MailboxBank> {
        let Outcome::Review(pending) = client
            .select_mailbox_message_types(&["001".into()])
            .await
            .expect("selection")
        else {
            panic!("missing review")
        };
        pending
    }

    /// Sends an explicit cancellation decision with the original text and reference.
    #[tokio::test]
    async fn cancel_mailbox_selection() {
        let mut client =
            mailbox_client(true, "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Recorded'").await;
        let pending = review(&mut client).await;
        assert_eq!(pending.terms().text, "Read+this");
        assert!(pending.terms().structured);
        let result = pending.cancel().await.expect("declaration");
        assert_eq!(result.terms.text, "Read+this");
        assert!(result.terms.structured);
        assert_eq!(result.decision, Some(CustomerDecision::Cancelled));
        client
            .mailbox_message_types()
            .await
            .expect("dialog resumed");
        assert_eq!(client.transport.count.load(Ordering::Relaxed), 5);
    }

    /// Returns informational terms without a follow-up when none is required.
    #[tokio::test]
    async fn mailbox_selection_without_review() {
        let mut client = mailbox_client(false, "").await;
        let Outcome::Complete(result) = client
            .select_mailbox_message_types(&["001".into()])
            .await
            .expect("selection")
        else {
            panic!("unexpected declaration")
        };
        assert_eq!(result.terms.text, "Read+this");
        assert!(result.terms.structured);
        assert_eq!(result.decision, None);
        client.ensure_active().expect("dialog remains usable");
    }

    /// Abandoning a review or an unpolled decision never contacts the bank.
    #[tokio::test]
    async fn abandon_mailbox_review_locally() {
        for decision in [
            None,
            Some(CustomerDecision::Accepted),
            Some(CustomerDecision::Cancelled),
        ] {
            let mut client = mailbox_client(true, "").await;
            let pending = review(&mut client).await;
            match decision {
                None => drop(pending),
                Some(CustomerDecision::Cancelled) => drop(pending.cancel()),
                Some(decision) => drop(pending.decide(decision)),
            }
            assert!(matches!(
                client.mailbox_message_types().await,
                Err(Error::Poisoned)
            ));
            assert_eq!(client.transport.count.load(Ordering::Relaxed), 3);
        }
    }

    /// A partial reply cannot confirm a declaration, even with a positive code.
    #[tokio::test]
    async fn unconfirmed_mailbox_cancellation_is_not_replayed() {
        let mut client = mailbox_client(
            true,
            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Recorded+3040::More:cursor'",
        )
        .await;
        let result = review(&mut client).await.cancel().await;
        assert!(matches!(result, Err(Error::Protocol(_))));
        assert!(matches!(
            client.mailbox_message_types().await,
            Err(Error::Poisoned)
        ));
        assert_eq!(client.transport.count.load(Ordering::Relaxed), 4);
    }

    /// Acknowledgement is available only after successful delivery to storage.
    #[test]
    fn receipt_waits_for_matching_stored_document() {
        let p = parse_message(b"HIKAA:4:1:3+doc+3+@2@?'++++@2@\x00+'").expect("bank document");
        let docs = || {
            vec![MailboxContents::Document(
                p[0].decode_as().expect("coded document"),
            )]
        };
        assert!(
            deliver_mailbox_page(docs(), Some("other"), None, true, false, &mut |_| panic!(
                "wrong document delivered"
            ))
            .is_err()
        );
        assert!(
            deliver_mailbox_page(docs(), Some("doc"), None, true, false, &mut |_| Err(
                Error::Protocol("storage failed")
            ))
            .is_err()
        );
        let receipt = deliver_mailbox_page(docs(), Some("doc"), None, true, false, &mut |doc| {
            let MailboxContents::Document(d) = doc else {
                panic!("wrong layout")
            };
            assert_eq!(d.dokument, b"?'");
            Ok(())
        })
        .expect("stored");
        assert_eq!(receipt.as_deref(), Some(&b"\x00+"[..]));
    }

    /// Missing records cannot silently look like an empty mailbox.
    #[test]
    fn message_types_require_data_or_explicit_no_data() {
        let mut response = ResponseSegments {
            data: parse_message(b"HIPNA:5:1:3+001:Letters+002:Archive'").expect("types reply"),
            codes: Vec::new(),
        };
        let pages = mailbox_records::<Hipna1>(&response).expect("typed reply");
        assert_eq!(pages[0].nachrichtentypinformation[1].nachrichtentyp, "002");
        response
            .codes
            .push(ResponseCode::new("3010".into(), "empty".into()));
        assert!(mailbox_records::<Hipna1>(&response).is_err());
        response.codes.clear();
        response.data.clear();
        assert!(mailbox_records::<Hipna1>(&response).is_err());
        response
            .codes
            .push(ResponseCode::new("3010".into(), "empty".into()));
        assert!(
            mailbox_records::<Hipna1>(&response)
                .expect("explicitly empty")
                .is_empty()
        );
    }
}
