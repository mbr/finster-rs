//! Amends an existing securities order using FinTS C.4.1.3.1.

use jiff::civil::Date;

use super::{Notice, NoticeVersion, OrderReference, check_revisions, order_context, params};
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        investments::{order_reads::OrderState, records},
        operation::Operation,
    },
    dialog::request::{ResponseCode, ResponseSegments},
    field::{Amount, Decimal, NationalAccount, schema::layouts as schema_layouts},
    segments::{hi, hk},
    transport::Transport,
};

/// Sets a price limit in exactly one denomination.
#[derive(Clone, Copy, Debug)]
pub enum LimitValue {
    /// A price in the quoted currency.
    Price(Amount),
    /// A percentage of face value.
    Percentage(Decimal),
}

/// Changes the limit type, its value, or both.
#[derive(Clone, Debug)]
pub struct LimitChange {
    /// Original limit type from the order, used to exclude stop-limit changes.
    pub original_kind: String,
    /// Replacement limit type advertised by the bank.
    pub kind: Option<String>,
    /// Replacement price or percentage limit.
    pub value: Option<LimitValue>,
}

/// Contains only the fields to change and the information accompanying them.
#[derive(Clone, Debug, Default)]
pub struct OrderAmendment {
    /// Replacement limit terms.
    pub limit: Option<LimitChange>,
    /// Replacement time-in-force code.
    pub validity_kind: Option<String>,
    /// Replacement expiry date.
    pub expiry: Option<Date>,
    /// Replacement securities settlement account.
    pub settlement_account: Option<NationalAccount>,
    /// Replacement nominal quantity.
    pub quantity: Option<Decimal>,
    /// Contact telephone number for the bank.
    pub phone: Option<String>,
    /// Latest locally held notice revisions, sent only if the bank requires them.
    pub notices: Vec<NoticeVersion>,
}

/// Tests membership of a semicolon-separated list of four-character codes.
fn advertised(code: &str, list: Option<&str>) -> bool {
    code.chars().count() == 4 && list.is_some_and(|codes| codes.split(';').any(|v| v == code))
}

impl OrderAmendment {
    /// Applies amendment-specific restrictions before constructing a request.
    fn request(
        &self,
        depot: &NationalAccount,
        reference: &OrderReference,
        p: &schema_layouts::ParameterWertpapierorderaenderungV3,
    ) -> Result<hk::Hkwoa3, Error> {
        if self.limit.is_none()
            && self.validity_kind.is_none()
            && self.expiry.is_none()
            && self.settlement_account.is_none()
            && self.quantity.is_none()
        {
            return Err(Error::Protocol("amendment contains no changes"));
        }
        if p.maximal_zulaessiger_auftragswert
            .is_some_and(|cap| cap.value.coefficient() != 0)
        {
            return Err(Error::Unsupported(
                "cannot verify total order value from amendment fields",
            ));
        }
        if self.quantity.is_some_and(|q| q.coefficient() == 0) {
            return Err(Error::Protocol("order quantity must be positive"));
        }
        if let Some(limit) = &self.limit {
            if limit.kind.is_none() && limit.value.is_none() {
                return Err(Error::Protocol("limit amendment contains no changes"));
            }
            if limit.original_kind.chars().count() != 4
                || matches!(limit.original_kind.as_str(), "STOP" | "STLI")
                || matches!(limit.kind.as_deref(), Some("STOP" | "STLI"))
            {
                return Err(Error::Unsupported(
                    "v3 requires a non-stop limit for a limit amendment",
                ));
            }
            let effective_kind = limit.kind.as_deref().unwrap_or(&limit.original_kind);
            let magnitude = limit.value.map(|v| match v {
                LimitValue::Price(price) => price.value,
                LimitValue::Percentage(percent) => percent,
            });
            if magnitude.is_some_and(|v| v.coefficient() == 0)
                || (magnitude.is_some() && matches!(effective_kind, "MAKT" | "MTLO"))
                || (effective_kind == "LMTO"
                    && matches!(limit.original_kind.as_str(), "MAKT" | "MTLO")
                    && magnitude.is_none())
                || limit.kind.as_deref() == Some(limit.original_kind.as_str())
            {
                return Err(Error::Protocol("inconsistent limit amendment"));
            }
            if limit.kind.as_ref().is_some_and(|code| {
                !p.art_des_limits_aenderbar || !advertised(code, p.zulaessige_limitarten.as_deref())
            }) || (limit.value.is_some() && !p.preislimit_aenderbar)
            {
                return Err(Error::Unsupported("limit amendment not advertised by bank"));
            }
        }
        if matches!(self.expiry, Some(date) if date < crate::client::banking_now()?.date())
            || matches!(
                (self.validity_kind.as_deref(), self.expiry),
                (Some("GTHD"), None) | (Some("GDAY" | "GTMO" | "GTCA" | "OPEN" | "CLOS"), Some(_))
            )
        {
            return Err(Error::Protocol("inconsistent or expired order validity"));
        }
        if self.validity_kind.as_ref().is_some_and(|code| {
            !p.art_des_zeitlimits_aenderbar || !advertised(code, p.zulaessige_zeitlimits.as_deref())
        }) || (self.expiry.is_some() && !p.zeitlimit_aenderbar)
            || (self.quantity.is_some() && !p.nominale_aenderbar)
        {
            return Err(Error::Unsupported(
                "validity or quantity amendment not advertised by bank",
            ));
        }
        if let Some(account) = &self.settlement_account {
            match p.verrechnungskonto_aenderbar.as_str() {
                "2" => (),
                "1" if depot.bank.code.is_some() && account.bank == depot.bank => (),
                _ => {
                    return Err(Error::Unsupported(
                        "settlement account amendment not advertised by bank",
                    ));
                }
            }
        }
        if (p.telefonnummer_verpflichtend && self.phone.is_none())
            || self
                .phone
                .as_deref()
                .is_some_and(|phone| phone.trim().is_empty() || phone.chars().count() > 35)
        {
            return Err(Error::Protocol("missing or invalid contact phone number"));
        }
        let notices = if p.wichtige_informationen_verpflichtend {
            check_revisions(&self.notices)?;
            self.notices.iter().map(NoticeVersion::wire).collect()
        } else {
            Vec::new()
        };
        let (price, percent) = match self.limit.as_ref().and_then(|limit| limit.value) {
            Some(LimitValue::Price(v)) => (Some(v), None),
            Some(LimitValue::Percentage(v)) => (None, Some(v)),
            None => (None, None),
        };
        reference.validate()?;
        let (instruction, number) = reference.parts();
        Ok(hk::Hkwoa3 {
            depot: depot.clone(),
            auftragsidentifikation: instruction,
            ordernummer: number,
            art_des_limits: self.limit.as_ref().and_then(|limit| limit.kind.clone()),
            preislimit: price,
            prozentlimit: percent,
            art_des_zeitlimits: self.validity_kind.clone(),
            zeitlimit: self.expiry,
            verrechnungskonto: self.settlement_account.clone(),
            nominale: self.quantity,
            telefon: self.phone.clone(),
            referenz_auf_wichtige_informationen: notices,
        })
    }
}

/// Returns the bank's amendment confirmation and its associated feedback.
#[derive(Debug)]
pub struct AmendmentResult {
    /// Bank's resend flag, not authorization to repeat the amendment.
    /// Check the order status if execution or delivery is uncertain.
    pub bank_requests_resubmission: bool,
    /// Bank's current instruction identifier, if supplied.
    pub instruction_id: Option<String>,
    /// Superseded instruction identifier, if changed.
    pub previous_instruction_id: Option<String>,
    /// Bank's current order number, if supplied.
    pub order_number: Option<String>,
    /// Superseded order number, if changed.
    pub previous_order_number: Option<String>,
    /// Bank's securities order status.
    pub status: Option<OrderState>,
    /// Information specific to this amendment.
    pub information: Option<String>,
    /// Disclosures to display to the customer before any further action.
    pub notices: Vec<Notice>,
    /// Warnings and informational messages, including requests to check the order status.
    pub feedback: Vec<ResponseCode>,
}

impl<T: Transport> Client<T> {
    /// Submits one amendment. Acceptance is not evidence that the order was changed.
    ///
    /// Display returned notices and obtain explicit confirmation before resending.
    /// A finite bank or account limit cannot be verified from amendment fields alone.
    pub fn amend_order(
        &mut self,
        depot: &AccountId,
        reference: &OrderReference,
        changes: &OrderAmendment,
    ) -> Operation<impl Future<Output = Result<AmendmentResult, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = order_context(self, depot, "HKWOA", "HIWOAS", &[3])?;
            let caps = self.capabilities();
            let upd = caps.account(depot)?;
            if upd.limit.is_some()
                || upd
                    .permissions
                    .iter()
                    .any(|entry| entry.transaction == "HKWOA" && entry.limit.is_some())
            {
                return Err(Error::Unsupported(
                    "cannot verify account limit from amendment fields",
                ));
            }
            let p = params::<hi::Hiwoas3>(caps)?;
            if p.maximale_anzahl_auftraege == 0 {
                return Err(Error::Unsupported("no amendments permitted per message"));
            }
            let request =
                changes.request(&account, reference, &p.parameter_wertpapierorderaenderung)?;
            AmendmentResult::parse(self.exchange(request).await?)
        })
    }
}

impl AmendmentResult {
    /// Decodes the one confirmation without treating acceptance as execution.
    fn parse(result: ResponseSegments) -> Result<Self, Error> {
        if result.codes.iter().any(|c| c.message.code() == "3040") {
            return Err(Error::Protocol(
                "unexpected amendment continuation; check order status",
            ));
        }
        let [reply]: [hi::Hiwoa3; 1] = records(&result)?.try_into().map_err(|_| {
            Error::Protocol("missing or ambiguous HIWOA confirmation; check order status")
        })?;
        Ok(Self {
            bank_requests_resubmission: reply.erneutes_senden_erforderlich,
            instruction_id: reply.auftragsidentifikation,
            previous_instruction_id: reply.auftragsidentifikation_alt,
            order_number: reply.ordernummer,
            previous_order_number: reply.ordernummer_alt,
            status: reply
                .wertpapierorderstatus
                .as_deref()
                .map(OrderState::try_from)
                .transpose()?,
            information: reply.auftragsbezogene_informationen,
            notices: reply
                .wichtige_informationen
                .into_iter()
                .map(Notice::try_from)
                .collect::<Result<_, _>>()?,
            feedback: result.codes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AmendmentResult, LimitChange, LimitValue, NoticeVersion, OrderAmendment, OrderReference,
    };
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        field::{
            BankId, CountryCode, NationalAccount,
            schema::layouts::ParameterWertpapierorderaenderungV3,
        },
        parse_message,
        wire::writer::MessageWriter,
    };

    /// Constructs a depot or settlement account for the selected bank.
    fn account(bank: &str) -> NationalAccount {
        NationalAccount {
            number: "123".into(),
            subaccount: None,
            bank: BankId {
                country: CountryCode::GERMANY,
                code: Some(bank.into()),
            },
        }
    }

    /// Decodes bank restrictions rather than bypassing the parameter layout.
    fn parameters() -> ParameterWertpapierorderaenderungV3 {
        parse_message(b"HIWOAS:4:3:3+1+1+1+J:MAKT;LMTO:J:J:OPEN;CLOS:N:1:J:N:J'")
            .expect("parameters")[0]
            .decode_as::<crate::segments::hi::Hiwoas3>()
            .expect("v3 parameters")
            .parameter_wertpapierorderaenderung
    }

    /// Preserves positional gaps and sends only the indicated change and local revision.
    #[test]
    fn encodes_sparse_percentage_amendment() {
        let changes = OrderAmendment {
            limit: Some(LimitChange {
                original_kind: "LMTO".into(),
                kind: None,
                value: Some(LimitValue::Percentage("98,5".parse().expect("percentage"))),
            }),
            phone: Some("555".into()),
            notices: vec![NoticeVersion {
                date: "2025-01-02".parse().expect("date"),
                category: None,
                version: 3,
            }],
            ..Default::default()
        };
        let request = changes
            .request(
                &account("12345678"),
                &OrderReference::OrderNumber("nr".into()),
                &parameters(),
            )
            .expect("allowed");
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .write_payload(3, None, &request)
            .expect("encode");
        assert_eq!(
            bytes,
            b"HKWOA:3:3+123::280:12345678++nr+++98,5+++++555+1::20250102:3'"
        );
    }

    /// Rejects requests violating stop, list, account-scope or required-phone rules.
    #[test]
    fn checks_amendment_restrictions() {
        let p = parameters();
        let depot = account("12345678");
        let id = OrderReference::RequestId("id".into());
        let mut change = OrderAmendment {
            settlement_account: Some(depot.clone()),
            phone: Some("555".into()),
            ..Default::default()
        };
        assert!(change.request(&depot, &id, &p).is_ok());
        change.phone = None;
        assert!(change.request(&depot, &id, &p).is_err());
        change.phone = Some("555".into());
        change.settlement_account = Some(account("87654321"));
        assert!(change.request(&depot, &id, &p).is_err());
        change.settlement_account = None;
        assert!(change.request(&depot, &id, &p).is_err());
        for (original, new) in [("STOP", "LMTO"), ("LMTO", "STLI"), ("MAKT", "MTLO")] {
            change.limit = Some(LimitChange {
                original_kind: original.into(),
                kind: Some(new.into()),
                value: None,
            });
            assert!(change.request(&depot, &id, &p).is_err());
        }
        change.limit = None;
        change.validity_kind = Some("CLOS".into());
        assert!(change.request(&depot, &id, &p).is_ok());
        change.expiry = Some("2099-03-01".parse().expect("date"));
        assert!(change.request(&depot, &id, &p).is_err());
        change.expiry = None;
        let mut p = p;
        p.maximal_zulaessiger_auftragswert = Some(crate::field::Amount {
            value: "1,".parse().expect("cap"),
            currency: "EUR".parse().expect("currency"),
        });
        assert!(change.request(&depot, &id, &p).is_err());
        p.maximal_zulaessiger_auftragswert = None;
        p.nominale_aenderbar = true;
        change.quantity = Some("0,".parse().expect("zero"));
        assert!(change.request(&depot, &id, &p).is_err());
        change.quantity = None;
        change.limit = Some(LimitChange {
            original_kind: "LMTO".into(),
            kind: None,
            value: Some(LimitValue::Percentage("0,".parse().expect("zero"))),
        });
        assert!(change.request(&depot, &id, &p).is_err());
    }

    /// Preserves both identifiers and disclosures on an explicit resubmission challenge.
    #[test]
    fn decodes_amendment_confirmation_without_resending() {
        let response = ResponseSegments {
            data: parse_message(b"HIWOA:4:3:3+J+new+old+nr2+nr1+1+read+2:bonds:20250102:3:terms'")
                .expect("HIWOA"),
            codes: vec![ResponseCode::new("3060".into(), "Confirm".into())],
        };
        let result = AmendmentResult::parse(response).expect("confirmation");
        assert!(result.bank_requests_resubmission);
        assert_eq!(result.instruction_id.as_deref(), Some("new"));
        assert_eq!(result.previous_instruction_id.as_deref(), Some("old"));
        assert_eq!(result.order_number.as_deref(), Some("nr2"));
        assert_eq!(result.previous_order_number.as_deref(), Some("nr1"));
        assert_eq!(result.notices[0].text, "terms");
        assert_eq!(result.feedback[0].message.code(), "3060");
        assert!(AmendmentResult::parse(ResponseSegments::new()).is_err());
        let partial = ResponseSegments {
            data: parse_message(b"HIWOA:4:3:3+N'").expect("confirmation"),
            codes: vec![ResponseCode::new("3040".into(), "continue".into())],
        };
        assert!(AmendmentResult::parse(partial).is_err());
    }
}
