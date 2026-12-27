//! Account turnover (HBCI 2.2 VII.2.1.1 and FinTS Messages C.2.1.1, C.2.3.1.1).

use jiff::civil::Date;

use super::{Pages, copy_kti, inquiry_account, national, records};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::{
        Bic, Iban, NationalAccount,
        business::transactions::{Inquiry, PeriodInquiry},
        catalog::turnover::{CamtReport, ReportAccount},
        schema::layouts::{KontoverbindungInternationalV1, UnterstuetzteCamtmessagesV1},
    },
    segments::{
        SegmentPayload,
        hi::{
            Hican1, Hicans7, Hicaz1, Hicazs1, Hikan6, Hikan7, Hikans6, Hikans7, Hikaz5, Hikaz6,
            Hikaz7, Hikazs6, Hikazs7, Hiupd6, Hivmk1, Hivmks1,
        },
        hk::{Hkcan1, Hkcaz1, Hkkan6, Hkkan7, Hkkaz5, Hkkaz6, Hkkaz7, Hkvmk1},
    },
    transport::Transport,
};

/// Chooses a document family before sending a request. No fallback is attempted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TurnoverFormat<'a> {
    /// Booked MT940 and optional pending MT942.
    Swift,
    /// Booked and optional pending camt.052 in the requested schema URN.
    Camt052(&'a str),
}

/// Data from one response segment. A transparent field can span pages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TurnoverReport {
    /// Binary SWIFT fields in their original encoding.
    Swift {
        /// Booked MT940 data, possibly spanning several booking days.
        booked: Vec<u8>,
        /// Pending MT942 data when reported.
        pending: Option<Vec<u8>>,
    },
    /// Bank-supplied account, descriptor and ordered camt.052 fields.
    Camt052(CamtReport),
}

/// One response page, preserving field and record boundaries for reassembly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TurnoverPage<R> {
    /// All data segments on this page, including MT940 and `camt.052`
    /// period statements returned with no-entries feedback.
    pub records: Vec<R>,
    /// Whether the bank has more data for this order.
    pub more: bool,
}

/// Distinguishes a period request from the bank's stateful new-entry selector.
#[derive(Clone, Copy)]
enum Selection {
    /// Inclusive optional dates.
    Period(Option<Date>, Option<Date>),
    /// Entries since the previous new-entry retrieval.
    New,
}

/// Validates the complete BPD declaration selected for a request.
fn parameters<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported(P::TYPE))?
        .decode_as()
        .map_err(Error::Decode)
}

/// Validates the requested schema rather than advertising an unsupported family.
fn camt_format(descriptor: &str, offered: &[String]) -> Result<(), Error> {
    if !matches!(
        descriptor.parse(),
        Ok(buchfink::camt::raw::Namespace::Report(_))
    ) || !offered.iter().any(|d| d == descriptor)
    {
        return Err(Error::Unsupported(
            "requested camt.052 descriptor not available",
        ));
    }
    Ok(())
}

/// Identifiers known for the requested account from the UPD and resolved KTI.
struct RequestedAccount {
    /// Bank-validated international account number if known.
    iban: Option<Iban>,
    /// Bank identifier accompanying the international account number.
    bic: Option<Bic>,
    /// National account identifiers if known.
    national: Option<NationalAccount>,
}

impl RequestedAccount {
    /// Includes alternate identifiers for replies using a different KTI spelling.
    fn new(sent: &KontoverbindungInternationalV1, upd: &Hiupd6) -> Result<Self, Error> {
        let resolved = inquiry_account(sent)?;
        Ok(Self {
            iban: sent.iban.clone().or_else(|| upd.iban.clone()),
            bic: sent
                .bic
                .clone()
                .or(super::information::extension_bic(upd.extension.as_deref())?),
            national: resolved.national().cloned().or_else(|| upd.account.clone()),
        })
    }

    /// Requires a matching account identifier and rejects contradictory common fields.
    fn accepts(&self, reported: &ReportAccount) -> bool {
        let (international, national) = match reported {
            ReportAccount::Standard(value) => (value.international(), value.national()),
            ReportAccount::InternationalWithGermanCountry(intl) => (Some(intl), None),
        };
        let iban = self
            .iban
            .as_ref()
            .zip(international)
            .map(|(i, a)| i == &a.iban);
        let national = self
            .national
            .as_ref()
            .zip(national)
            .map(|(expected, actual)| expected == actual);
        (iban == Some(true) || national == Some(true))
            && iban != Some(false)
            && national != Some(false)
            && self
                .bic
                .as_ref()
                .zip(international)
                .is_none_or(|(b, a)| b == &a.bic)
    }
}

/// Validates the bank's schema and reporting account before delivering data.
fn camt_report(
    report: CamtReport,
    descriptor: &str,
    account: &RequestedAccount,
) -> Result<TurnoverReport, Error> {
    if !account.accepts(&report.account) {
        return Err(Error::Protocol(
            "bank reported turnover for an unrequested account",
        ));
    }
    if report.descriptor != descriptor {
        return Err(Error::Protocol(
            "bank returned a different camt.052 descriptor",
        ));
    }
    Ok(TurnoverReport::Camt052(report))
}

/// Separates booked from pending fields without parsing their contents.
fn swift(booked: Vec<u8>, pending: Option<Vec<u8>>) -> TurnoverReport {
    TurnoverReport::Swift { booked, pending }
}

/// Validates and converts every record before delivering a page to the consumer.
fn read_page<R: SegmentPayload, O>(
    response: &ResponseSegments,
    more: bool,
    report: impl Fn(R) -> Result<O, Error>,
) -> Result<TurnoverPage<O>, Error> {
    Ok(TurnoverPage {
        records: records::<R>(response)?
            .into_iter()
            .map(report)
            .collect::<Result<_, _>>()?,
        more,
    })
}

impl<T: Transport> Client<T> {
    /// Retrieves booked and optional pending data for an inclusive date range.
    ///
    /// For camt, uses the bank-supplied IBAN/BIC and includes known national
    /// identifiers when HISPAS explicitly allows them. An incomplete UPD pair
    /// can require HKSPA discovery. A failed lookup or rejected inquiry is not
    /// retried with a different selector.
    pub fn transactions(
        &mut self,
        account: &AccountId,
        start: Option<Date>,
        end: Option<Date>,
        format: TurnoverFormat<'_>,
    ) -> Operation<impl Future<Output = Result<Vec<TurnoverPage<TurnoverReport>>, Error>>> {
        self.steps.clone().run(async move {
            if matches!((start,end),(Some(start),Some(end)) if start > end) {
                return Err(Error::Protocol("turnover range ends before it starts"));
            }
            let mut pages = Vec::new();
            self.turnover(account, Selection::Period(start, end), format, |page| {
                pages.push(page);
                Ok(())
            })
            .await?;
            Ok(pages)
        })
    }

    /// Retrieves pages since the previous new-entry retrieval at the bank.
    ///
    /// The consumer can persist each page before the next request or stop with an
    /// error. A failed exchange can still advance bank state. Do not retry blindly;
    /// a period query can recover lost bookings without advancing that state.
    pub fn new_transactions(
        &mut self,
        account: &AccountId,
        format: TurnoverFormat<'_>,
        receive: impl FnMut(TurnoverPage<TurnoverReport>) -> Result<(), Error>,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            self.turnover(account, Selection::New, format, receive)
                .await
        })
    }

    /// Retrieves the day's complete pending set as ordered MT942 data fields.
    ///
    /// Reconcile the snapshot rather than appending it to an earlier retrieval.
    pub fn pending_transactions(
        &mut self,
        account: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<TurnoverPage<Vec<u8>>>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(account, "HKVMK", "HIVMKS", &[1])?;
            parameters::<Hivmks1>(caps)?;
            let national = national(caps.account(account)?)?;
            let mut pages = Vec::new();
            self.turnover_pages(
                |page| {
                    pages.push(page);
                    Ok(())
                },
                |cursor| Hkvmk1 {
                    kontoverbindung_auftraggeber: national.clone(),
                    alle_konten: false,
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: cursor,
                },
                |r: Hivmk1| Ok(r.pending),
            )
            .await?;
            Ok(pages)
        })
    }

    /// Selects one permitted order and keeps its layout and selector on all pages.
    async fn turnover(
        &mut self,
        account: &AccountId,
        selection: Selection,
        format: TurnoverFormat<'_>,
        receive: impl FnMut(TurnoverPage<TurnoverReport>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let caps = self.capabilities();
        match format {
            TurnoverFormat::Camt052(descriptor) => {
                let format = || UnterstuetzteCamtmessagesV1 {
                    camtdescriptor: vec![descriptor.to_owned()],
                };
                match selection {
                    Selection::Period(start, end) => {
                        caps.negotiate(account, "HKCAZ", "HICAZS", &[1])?;
                        let params = parameters::<Hicazs1>(caps)?;
                        camt_format(descriptor, &params.0.formats)?;
                        let kti = self.period_account_identifiers(account).await?;
                        let expected =
                            RequestedAccount::new(&kti, self.capabilities().account(account)?)?;
                        self.turnover_pages(
                            receive,
                            |cursor| Hkcaz1 {
                                kontoverbindung_international: copy_kti(&kti),
                                unterstuetzte_camtmessages: format(),
                                alle_konten: false,
                                von_datum: start,
                                bis_datum: end,
                                maximale_anzahl_eintraege: None,
                                aufsetzpunkt: cursor,
                            },
                            |r: Hicaz1| camt_report(r.0, descriptor, &expected),
                        )
                        .await
                    }
                    Selection::New => {
                        // C.2.3.1.1.2 specifies HICANS:7 for the HKCAN:1 order.
                        caps.negotiate(account, "HKCAN", "HICANS", &[7])?;
                        let params = parameters::<Hicans7>(caps)?;
                        camt_format(
                            descriptor,
                            &params
                                .parameter_kontoumsaetze_neu_camt
                                .unterstuetzte_camtdatenformate,
                        )?;
                        let kti = self.account_identifiers(account).await?;
                        let expected =
                            RequestedAccount::new(&kti, self.capabilities().account(account)?)?;
                        self.turnover_pages(
                            receive,
                            |cursor| Hkcan1 {
                                kontoverbindung_international: copy_kti(&kti),
                                unterstuetzte_camtmessages: format(),
                                alle_konten: false,
                                maximale_anzahl_eintraege: None,
                                aufsetzpunkt: cursor,
                            },
                            |r: Hican1| camt_report(r.0, descriptor, &expected),
                        )
                        .await
                    }
                }
            }
            TurnoverFormat::Swift => {
                let version = match selection {
                    Selection::Period(..) => {
                        caps.negotiate(account, "HKKAZ", "HIKAZS", &[5, 6, 7])?
                    }
                    Selection::New => caps.negotiate(account, "HKKAN", "HIKANS", &[6, 7])?,
                };
                match (selection, version) {
                    (Selection::Period(start, end), 5 | 6) => {
                        // Negotiation already decoded the entire HIKAZS:5 layout.
                        if version == 6 {
                            parameters::<Hikazs6>(caps)?;
                        }
                        let national = national(caps.account(account)?)?;
                        let request = |cursor| Hkkaz6 {
                            kontoverbindung_auftraggeber: national.clone(),
                            alle_konten: false,
                            von_datum: start,
                            bis_datum: end,
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: cursor,
                        };
                        if version == 5 {
                            self.turnover_pages(
                                receive,
                                |cursor| Hkkaz5(request(cursor)),
                                |r: Hikaz5| Ok(swift(r.booked, r.pending)),
                            )
                            .await
                        } else {
                            self.turnover_pages(receive, request, |r: Hikaz6| {
                                Ok(swift(r.booked, r.pending))
                            })
                            .await
                        }
                    }
                    (Selection::New, 6) => {
                        parameters::<Hikans6>(caps)?;
                        let national = national(caps.account(account)?)?;
                        self.turnover_pages(
                            receive,
                            |cursor| Hkkan6 {
                                kontoverbindung_auftraggeber: national.clone(),
                                alle_konten: false,
                                maximale_anzahl_eintraege: None,
                                aufsetzpunkt: cursor,
                            },
                            |r: Hikan6| Ok(swift(r.booked, r.pending)),
                        )
                        .await
                    }
                    (_, 7) => {
                        match selection {
                            Selection::Period(..) => parameters::<Hikazs7>(caps)?.0,
                            Selection::New => parameters::<Hikans7>(caps)?.0,
                        };
                        let selected = inquiry_account(&self.account_identifiers(account).await?)?;
                        let inquiry = |continuation| Inquiry {
                            account: selected.clone(),
                            all_accounts: false,
                            max_entries: None,
                            continuation,
                        };
                        match selection {
                            Selection::Period(start, end) => {
                                self.turnover_pages(
                                    receive,
                                    |cursor| {
                                        Hkkaz7(PeriodInquiry {
                                            inquiry: inquiry(cursor),
                                            start,
                                            end,
                                        })
                                    },
                                    |r: Hikaz7| Ok(swift(r.booked, r.pending)),
                                )
                                .await
                            }
                            Selection::New => {
                                self.turnover_pages(
                                    receive,
                                    |cursor| Hkkan7(inquiry(cursor)),
                                    |r: Hikan7| Ok(swift(r.booked, r.pending)),
                                )
                                .await
                            }
                        }
                    }
                    _ => Err(Error::Unsupported("unsupported SWIFT turnover version")),
                }
            }
        }
    }

    /// Exchanges each page once and follows only order-correlated continuation feedback.
    async fn turnover_pages<P: SegmentPayload, R: SegmentPayload, O>(
        &mut self,
        mut receive: impl FnMut(TurnoverPage<O>) -> Result<(), Error>,
        request: impl Fn(Option<String>) -> P,
        report: impl Fn(R) -> Result<O, Error>,
    ) -> Result<(), Error> {
        let mut pages = Pages::default();
        let mut cursor = None;
        loop {
            let response = self.exchange(request(cursor)).await?;
            cursor = pages.next(&response)?;
            receive(read_page(&response, cursor.is_some(), &report)?)?;
            if cursor.is_none() {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    use sec::Secret;

    use super::{
        RequestedAccount, TurnoverFormat, TurnoverReport, camt_format, camt_report, read_page,
        swift,
    };
    use crate::{
        client::Client,
        dialog::{
            DialogConfig,
            request::{ResponseCode, ResponseSegments},
        },
        parse_message,
        segments::hi::{Hican1, Hikaz5, Hikaz6, Hikaz7, Hivmk1},
        transport::Transport,
    };

    mod hkcaz;
    mod hkkaz;

    /// Wraps fixture segments in a correlated dialog response.
    fn envelope(n: usize, reply: &str) -> Vec<u8> {
        let trailer = reply.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{reply}'HNHBS:{trailer}:1+{n}'",
            reply.len()
        );
        format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
    }

    /// Scripted peer for a bank-state-advancing camt retrieval with a continuation.
    struct NewEntriesBank(Arc<AtomicUsize>);

    impl Transport for NewEntriesBank {
        type Error = Infallible;

        async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Infallible> {
            let envelope = parse_message(request).expect("signed request");
            let number = envelope[0].de(3, 0).expect("message number");
            let (n, reply) = match number {
                b"1" => (
                    1,
                    concat!(
                        "HIRMG:2:2+0010::OK'",
                        "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                        "HICANS:4:7:4+1+1+1+90:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08'",
                        "HIPINS:5:1:4+1+1+0+:::::HKCAN:N'HIUPA:6:4:4+12345+4+0'",
                        "HIUPD:7:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKCAN:1'"
                    ),
                ),
                b"2" | b"3" => {
                    let continued = number == b"3";
                    assert_eq!(self.0.load(Ordering::SeqCst), usize::from(continued));
                    let inner = parse_message(envelope[2].de(0, 0).expect("signed body"))
                        .expect("inner order");
                    let [_, order, _] = inner.as_slice() else {
                        panic!("expected one business order")
                    };
                    assert_eq!((order.seg_type(), order.version()), ("HKCAN", 1));
                    let order = order
                        .decode_as::<crate::segments::hk::Hkcan1>()
                        .expect("camt new order");
                    assert!(!order.alle_konten);
                    assert_eq!(
                        order
                            .kontoverbindung_international
                            .konto_depotnummer
                            .as_deref(),
                        Some("1234567")
                    );
                    assert_eq!(order.aufsetzpunkt.as_deref(), continued.then_some("next:+"));
                    assert_eq!(
                        order.unterstuetzte_camtmessages.camtdescriptor,
                        ["urn:iso:std:iso:20022:tech:xsd:camt.052.001.08"]
                    );
                    if continued {
                        (
                            3,
                            concat!(
                                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'",
                                "HICAN:4:1:3+::1234567::280:10020030+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@1@b'"
                            ),
                        )
                    } else {
                        (
                            2,
                            concat!(
                                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:next?:?+'",
                                "HICAN:4:1:3+::1234567::280:10020030+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@1@a'"
                            ),
                        )
                    }
                }
                _ => panic!("unexpected exchange"),
            };
            Ok(self::envelope(n, reply))
        }
    }

    #[tokio::test]
    async fn uses_new_order_layout_and_delivers_each_page_before_advancing() {
        let count = Arc::new(AtomicUsize::new(0));
        let mut client = Client::new(
            NewEntriesBank(count.clone()),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("fixture initialization"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client.accounts().next().expect("fixture account").0;
        client
            .new_transactions(
                &id,
                TurnoverFormat::Camt052("urn:iso:std:iso:20022:tech:xsd:camt.052.001.08"),
                |page| {
                    let index = count.fetch_add(1, Ordering::SeqCst);
                    let [TurnoverReport::Camt052(r)] = page.records.as_slice() else {
                        panic!("expected one camt field")
                    };
                    assert_eq!(page.more, index == 0);
                    assert_eq!(r.booked, [if index == 0 { b"a" } else { b"b" }]);
                    Ok(())
                },
            )
            .await
            .expect("both pages delivered");
        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    /// Constructs the data already correlated to one order by the engine.
    fn response(wire: &[u8]) -> ResponseSegments {
        ResponseSegments {
            codes: Vec::new(),
            data: parse_message(wire).expect("data segments"),
        }
    }

    #[test]
    fn camt_descriptor_is_negotiated_and_checked_before_delivery() {
        let schema = "urn:iso:std:iso:20022:tech:xsd:camt.052.001.08";
        let incompatible = "urn:iso:std:iso:20022:tech:xsd:camt.053.001.08";
        let offered = [schema.into(), incompatible.into()];
        camt_format(schema, &offered).expect("supported schema");
        assert!(camt_format(incompatible, &offered).is_err());
        assert!(camt_format(schema, &[]).is_err());
        let reply=response(b"HICAN:5:1:3+IBAN:BIC+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@2@ab:@1@c+@1@d'");
        let mut expected = RequestedAccount {
            iban: Some("IBAN".parse().expect("fixture IBAN")),
            bic: None,
            national: None,
        };
        let page = read_page(&reply, false, |r: Hican1| {
            camt_report(r.0, schema, &expected)
        })
        .expect("camt report");
        let [TurnoverReport::Camt052(report)] = page.records.as_slice() else {
            panic!("expected one camt report")
        };
        assert_eq!(report.booked, [b"ab".as_slice(), b"c"]);
        assert_eq!(report.pending.as_deref(), Some(b"d".as_slice()));
        assert!(
            read_page(&reply, false, |r: Hican1| camt_report(
                r.0,
                incompatible,
                &expected
            ))
            .is_err()
        );
        expected.iban = Some("OTHER".parse().expect("unrequested IBAN"));
        assert!(
            read_page(&reply, false, |r: Hican1| camt_report(
                r.0, schema, &expected
            ))
            .is_err()
        );
    }

    /// ING returns MT940 balances without bookings alongside `3010`.
    #[test]
    fn preserves_hikaz_with_no_entries() {
        let statement = concat!(
            "\r\n:20:1\r\n:25:10020030/123\r\n:28C:1\r\n",
            ":60F:C240101EUR1,00\r\n:62F:C240101EUR1,00\r\n-",
        );
        for version in [5, 6, 7] {
            let wire = format!("HIKAZ:4:{version}:3+@{}@{statement}'", statement.len());
            let mut reply = response(wire.as_bytes());
            reply
                .codes
                .push(ResponseCode::new("3010".into(), "Empty".into()));
            let page = match version {
                5 => read_page(&reply, false, |r: Hikaz5| Ok(swift(r.booked, r.pending))),
                6 => read_page(&reply, false, |r: Hikaz6| Ok(swift(r.booked, r.pending))),
                _ => read_page(&reply, false, |r: Hikaz7| Ok(swift(r.booked, r.pending))),
            }
            .expect("balance-only statement");
            assert_eq!(page.records, [swift(statement.as_bytes().to_vec(), None)]);
        }
    }

    /// A pending-only inquiry cannot supply data alongside `3010`.
    #[test]
    fn preserves_swift_field_boundaries_and_accepts_explicitly_empty_pending_set() {
        let reply = response(b"HIKAZ:5:7:3+@2@AB+@1@P'HIKAZ:6:7:3+@1@C'");
        let page = read_page(&reply, true, |r: Hikaz7| Ok(swift(r.booked, r.pending)))
            .expect("ordered page");
        assert_eq!(
            page.records,
            [
                swift(b"AB".to_vec(), Some(b"P".to_vec())),
                swift(b"C".to_vec(), None)
            ]
        );
        let mut empty = ResponseSegments {
            data: Vec::new(),
            codes: Vec::new(),
        };
        assert!(read_page(&empty, false, |r: Hivmk1| Ok(r.pending)).is_err());
        empty
            .codes
            .push(ResponseCode::new("3010".into(), "empty".into()));
        assert!(
            read_page(&empty, false, |r: Hivmk1| Ok(r.pending))
                .expect("explicitly empty")
                .records
                .is_empty()
        );
        empty.data = response(b"HIVMK:4:1:3+@1@P'").data;
        assert!(read_page(&empty, false, |r: Hivmk1| Ok(r.pending)).is_err());
    }
}
