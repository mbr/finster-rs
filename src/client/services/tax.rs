//! Tax exemption inquiries and orders (Messages C.9.1).

use std::collections::HashSet;

use jiff::civil::Date;

use super::{check_accepted, check_unpaged, next_page, single_record, status_only};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::{ResponseCode, ResponseSegments},
    field::{Amount, BankId},
    segments::{hi, hk},
    transport::Transport,
};

/// Selects exemption records. Empty years request every available year.
#[derive(Clone, Debug, Default)]
pub struct TaxExemptionQuery {
    /// Bank whose contracts are requested.
    pub bank: Option<BankId>,
    /// Bank-advertised institution selector.
    pub institution: Option<u8>,
    /// Include every institution, if the bank permits it.
    pub all_institutions: bool,
    /// Account or custody account from the active UPD snapshot.
    pub account: Option<AccountId>,
    /// Maximum records per page, if supported.
    pub page_size: Option<u16>,
    /// Up to nine four-digit years.
    pub years: Vec<u16>,
}

/// A bank's exemption record. Account lists have version-dependent meanings.
pub enum TaxExemptionRecord {
    /// The listed accounts are covered by the order.
    IncludedAccounts(hi::Hifrd2),
    /// The listed accounts are excluded from the order.
    ExcludedAccounts(hi::Hifrd3),
    /// Exemption order or non-assessment certificate, with excluded accounts.
    ExemptionOrCertificate(hi::Hifrd4),
}

/// Customer declaration for an exemption order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaxAssessment {
    /// Not married.
    Single,
    /// Jointly assessed. Select only on explicit affirmation of partner consent.
    JointWithPartnerConsent,
    /// Married, but assessed separately.
    MarriedSeparate,
    /// Divorced.
    Divorced,
    /// Permanently separated.
    Separated,
    /// Widowed.
    Widowed,
}

impl TaxAssessment {
    /// Supplies a consent field only for a joint assessment.
    fn fields(self) -> (String, Option<bool>) {
        let code = match self {
            Self::Single => "1",
            Self::JointWithPartnerConsent => "2",
            Self::MarriedSeparate => "3",
            Self::Divorced => "4",
            Self::Separated => "5",
            Self::Widowed => "6",
        };
        (
            code.into(),
            (self == Self::JointWithPartnerConsent).then_some(true),
        )
    }
}

/// Terms of a new tax exemption.
#[derive(Clone, Debug)]
pub struct NewTaxExemption {
    /// Optional institution selected by the customer.
    pub bank: Option<BankId>,
    /// Beginning of the validity period.
    pub from: Date,
    /// End of a fixed term; absent for validity until revocation.
    pub until: Option<Date>,
    /// Requested allowance.
    pub allowance: Amount,
    /// Customer's assessment and consent declaration.
    pub assessment: TaxAssessment,
}

impl NewTaxExemption {
    /// Validates validity dates and supplies the consent field when applicable.
    fn into_request(self) -> Result<hk::Hkfra1, Error> {
        dates(Some(self.from), self.until)?;
        let (status, consent) = self.assessment.fields();
        Ok(hk::Hkfra1 {
            kreditinstitutskennung: self.bank,
            gueltig_ab: self.from,
            gueltig_bis: self.until,
            freistellungsbetrag: self.allowance,
            familienstand_freistellungsauftrag: status,
            einverstaendnis_des_partners: consent,
        })
    }
}

/// Identifies an existing exemption and supplies bank plausibility checks.
#[derive(Clone, Debug)]
pub struct ExistingTaxExemption {
    /// Identifier previously returned by the bank.
    pub order_id: String,
    /// Institution holding the order.
    pub bank: BankId,
    /// Submission date, if known.
    pub submitted: Option<Date>,
    /// Customer's assessment and consent declaration.
    pub assessment: TaxAssessment,
}

/// Effective dates and allowance of an amended order.
#[derive(Clone, Debug)]
pub struct TaxExemptionAmendment {
    /// Beginning of validity, required unless an end date is given.
    pub from: Option<Date>,
    /// End of validity.
    pub until: Option<Date>,
    /// Replacement allowance, if supplied.
    pub allowance: Option<Amount>,
}

impl TaxExemptionQuery {
    /// Whether this selection needs the extended inquiry layout.
    fn needs_v4(&self) -> bool {
        self.institution.is_some() || self.all_institutions || self.page_size.is_some()
    }

    /// Checks the selection against the negotiated parameter group.
    fn permitted_v4(&self, params: &hi::Hifrds4) -> bool {
        let params = &params.parameter_freistellungsdaten;
        (self.account.is_none() || params.konto_depotnummer_erlaubt)
            && (!self.all_institutions || params.alle_institute_erlaubt)
            && (self.page_size.is_none() || params.eingabe_anzahl_eintraege_erlaubt)
            && self.institution.is_none_or(|id| {
                params
                    .institutsmerkmale
                    .iter()
                    .any(|entry| entry.institutskennzeichen == u64::from(id))
            })
    }

    /// Places a bank-issued cursor after the nine positional year slots.
    fn page(&self, account: Option<String>, continuation: Option<String>) -> hk::Hkfrd4 {
        let mut years = [None; 9];
        for (slot, year) in years.iter_mut().zip(&self.years) {
            *slot = Some(*year);
        }
        hk::Hkfrd4 {
            bank: self.bank.clone(),
            institution: self.institution,
            all_institutions: self.all_institutions.then_some(true),
            account,
            max_entries: self.page_size,
            years,
            continuation,
        }
    }
}

/// Current order terms for the bank to cross-check on deletion.
#[derive(Clone, Debug)]
pub struct TaxExemptionDeletion {
    /// Current beginning of validity.
    pub from: Date,
    /// Current end of validity, if fixed.
    pub until: Option<Date>,
    /// Current allowance, if known.
    pub allowance: Option<Amount>,
}

/// Validates the effective interval before dispatch.
fn dates(from: Option<Date>, until: Option<Date>) -> Result<(), Error> {
    if from.is_none() && until.is_none() || from.zip(until).is_some_and(|(a, b)| a > b) {
        return Err(Error::Protocol("invalid exemption validity interval"));
    }
    Ok(())
}

/// Extracts records for one page and rejects malformed certificate amounts.
fn records(response: &ResponseSegments, version: u16) -> Result<Vec<TaxExemptionRecord>, Error> {
    let mut records = Vec::new();
    for seg in response.data.iter().filter(|s| s.seg_type() == "HIFRD") {
        if version != seg.version() {
            return Err(Error::Protocol("unexpected exemption record version"));
        }
        records.push(match version {
            2 => TaxExemptionRecord::IncludedAccounts(seg.decode_as().map_err(Error::Decode)?),
            3 => TaxExemptionRecord::ExcludedAccounts(seg.decode_as().map_err(Error::Decode)?),
            4 => {
                let record: hi::Hifrd4 = seg.decode_as().map_err(Error::Decode)?;
                if (record.kennzeichen_fsa_nv == "F") != record.freistellungsbetrag.is_some() {
                    return Err(Error::Protocol(
                        "invalid allowance for exemption record kind",
                    ));
                }
                TaxExemptionRecord::ExemptionOrCertificate(record)
            }
            _ => return Err(Error::Unsupported("HKFRD")),
        });
    }
    let empty = response.codes.iter().any(|c| c.message.code() == "3010");
    if records.is_empty() != empty
        || empty && response.codes.iter().any(|c| c.message.code() == "3040")
    {
        return Err(Error::Protocol(
            "missing or contradictory exemption records",
        ));
    }
    Ok(records)
}

impl<T: Transport> Client<T> {
    /// Retrieves all matching exemption records, following referenced cursors.
    pub fn tax_exemption_details(
        &mut self,
        mut query: TaxExemptionQuery,
    ) -> Operation<impl Future<Output = Result<Vec<TaxExemptionRecord>, Error>>> {
        self.steps.clone().run(async move {
            if query.years.len() > 9 || query.years.iter().any(|year| !(1000..=9999).contains(year))
            {
                return Err(Error::Protocol(
                    "expected at most nine four-digit exemption years",
                ));
            }
            let supported: &[u16] = if query.needs_v4() { &[4] } else { &[2, 3, 4] };
            let caps = self.capabilities();
            let (version, account) = if let Some(id) = query.account {
                let version = caps.negotiate(&id, "HKFRD", "HIFRDS", supported)?;
                let acct = caps
                    .account(&id)?
                    .account
                    .as_ref()
                    .ok_or(Error::Unsupported("missing national tax account number"))?;
                if query.bank.as_ref().is_some_and(|bank| bank != &acct.bank) {
                    return Err(Error::Protocol("exemption account is at a different bank"));
                }
                query.bank = Some(acct.bank.clone());
                (version, Some(acct.number.clone()))
            } else {
                caps.check_general("HKFRD")?;
                (self.version("HKFRD", supported)?, None)
            };
            let params = caps
                .parameter("HIFRDS", version)
                .ok_or(Error::Unsupported("HKFRD"))?;
            let years = query.years.iter().copied().map(u64::from).collect();
            let reply = match version {
                2 => {
                    self.exchange(hk::Hkfrd2 {
                        kreditinstitutskennung: query.bank,
                        konto_depotnummer: account,
                        jahr_der_gueltigkeit: years,
                    })
                    .await?
                }
                3 => {
                    let params: hi::Hifrds3 = params.decode_as().map_err(Error::Decode)?;
                    if account.is_some()
                        && !params
                            .parameter_freistellungsdaten
                            .konto_depotnummer_erlaubt
                    {
                        return Err(Error::Unsupported("account-specific exemption inquiry"));
                    }
                    self.exchange(hk::Hkfrd3 {
                        kreditinstitutskennung: query.bank,
                        konto_depotnummer: account,
                        jahr_der_gueltigkeit: years,
                    })
                    .await?
                }
                4 => {
                    if !query.permitted_v4(&params.decode_as().map_err(Error::Decode)?) {
                        return Err(Error::Unsupported("exemption inquiry selection"));
                    }
                    let mut all = Vec::new();
                    let mut cursor = None;
                    let mut seen = HashSet::new();
                    loop {
                        let reply = self.exchange(query.page(account.clone(), cursor)).await?;
                        all.extend(records(&reply, version)?);
                        cursor = next_page(&reply, &mut seen)?;
                        if cursor.is_none() {
                            return Ok(all);
                        }
                    }
                }
                _ => return Err(Error::Unsupported("HKFRD")),
            };
            check_unpaged(&reply)?;
            records(&reply, version)
        })
    }

    /// Submits a new exemption once and retains the bank's assigned identifier.
    ///
    /// If confirmation is lost or invalid, query the current orders before
    /// considering another submission.
    pub fn create_tax_exemption(
        &mut self,
        order: NewTaxExemption,
    ) -> Operation<impl Future<Output = Result<hi::Hifra1, Error>>> {
        self.steps.clone().run(async move {
            self.capabilities().check_general("HKFRA")?;
            self.version("HKFRA", &[1])?;
            let reply = self.exchange(order.into_request()?).await?;
            if !reply.codes.is_empty() {
                check_accepted(&reply)?;
            }
            single_record(&reply)
        })
    }

    /// Amends the identified order once; obtain its current details first.
    pub fn amend_tax_exemption(
        &mut self,
        order: ExistingTaxExemption,
        terms: TaxExemptionAmendment,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.capabilities().check_general("HKFRN")?;
            self.version("HKFRN", &[1])?;
            dates(terms.from, terms.until)?;
            let (status, consent) = order.assessment.fields();
            let reply = self
                .exchange(hk::Hkfrn1 {
                    kreditinstitutskennung: order.bank,
                    auftragsidentifikation: order.order_id,
                    gueltig_ab: terms.from,
                    gueltig_bis: terms.until,
                    freistellungsbetrag: terms.allowance,
                    einreichungsdatum: order.submitted,
                    familienstand_freistellungsauftrag: status,
                    einverstaendnis_des_partners: consent,
                })
                .await?;
            status_only(&reply)?;
            Ok(reply.codes)
        })
    }

    /// Deletes the identified order once using its current terms.
    pub fn delete_tax_exemption(
        &mut self,
        order: ExistingTaxExemption,
        terms: TaxExemptionDeletion,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.capabilities().check_general("HKFRL")?;
            self.version("HKFRL", &[1])?;
            dates(Some(terms.from), terms.until)?;
            let (status, consent) = order.assessment.fields();
            let reply = self
                .exchange(hk::Hkfrl1 {
                    kreditinstitutskennung: order.bank,
                    auftragsidentifikation: order.order_id,
                    gueltig_ab: terms.from,
                    gueltig_bis: terms.until,
                    freistellungsbetrag: terms.allowance,
                    einreichungsdatum: order.submitted,
                    familienstand_freistellungsauftrag: status,
                    einverstaendnis_des_partners: consent,
                })
                .await?;
            status_only(&reply)?;
            Ok(reply.codes)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{NewTaxExemption, TaxAssessment, TaxExemptionQuery, TaxExemptionRecord, records};
    use crate::{
        dialog::request::ResponseSegments,
        field::{Amount, business::encode},
        parse_message,
    };

    /// Verifies capability restrictions and opaque numeric cursor positioning.
    #[test]
    fn inquiry_respects_institution_directory_and_cursor_slots() {
        let params = parse_message(b"HIFRDS:5:4:3+1+1+1+N:J:J:5:Bank'").expect("parameters")[0]
            .decode_as()
            .expect("parameter body");
        let mut query = TaxExemptionQuery {
            institution: Some(5),
            all_institutions: true,
            page_size: Some(10),
            years: vec![2024],
            ..Default::default()
        };
        assert!(query.permitted_v4(&params));
        let wire = encode(&query.page(None, Some("2025".into())), 3, None).expect("valid query");
        assert_eq!(wire, b"HKFRD:3:4++5+J++10+2024+++++++++2025'");
        query.institution = Some(6);
        assert!(!query.permitted_v4(&params));
    }

    /// Accepts certificates without amounts but not exemption orders without them.
    #[test]
    fn decodes_certificate_and_checks_conditional_amount() {
        let mut response = ResponseSegments::new();
        response.data = parse_message(b"HIFRD:4:4:3+++N+20250101'").expect("certificate");
        assert!(
            matches!(records(&response,4).expect("records").as_slice(), [TaxExemptionRecord::ExemptionOrCertificate(r)] if r.freistellungsbetrag.is_none())
        );
        response.data = parse_message(b"HIFRD:4:4:3+++F+20250101'").expect("order");
        assert!(records(&response, 4).is_err());
    }

    /// Preserves the opposite meanings of account lists in historical layouts.
    #[test]
    fn legacy_query_records_retain_account_list_semantics() {
        let mut reply = ResponseSegments::new();
        reply.data = parse_message(b"HIFRD:4:2:3++20240101+20241231+800,:EUR'").expect("v2");
        assert!(matches!(
            records(&reply, 2).expect("included accounts").as_slice(),
            [TaxExemptionRecord::IncludedAccounts(_)]
        ));
        assert!(records(&reply, 3).is_err());
        reply.data = parse_message(b"HIFRD:4:3:3++20240101++800,:EUR'").expect("v3");
        assert!(matches!(
            records(&reply, 3).expect("excluded accounts").as_slice(),
            [TaxExemptionRecord::ExcludedAccounts(_)]
        ));
    }

    /// Joint assessment requires an explicit declaration; single omits consent.
    #[test]
    fn creation_encodes_partner_declaration_only_for_joint_orders() {
        let order = NewTaxExemption {
            bank: None,
            from: "2025-01-01".parse().expect("date"),
            until: None,
            allowance: Amount {
                value: "1000,".parse().expect("amount"),
                currency: "EUR".parse().expect("currency"),
            },
            assessment: TaxAssessment::JointWithPartnerConsent,
        };
        let joint = order.clone().into_request().expect("joint order");
        assert_eq!(
            encode(&joint, 3, None).expect("valid order"),
            b"HKFRA:3:1++20250101++1000,:EUR+2+J'"
        );
        let single = NewTaxExemption {
            assessment: TaxAssessment::Single,
            ..order
        }
        .into_request()
        .expect("single order");
        assert_eq!(
            encode(&single, 3, None).expect("valid order"),
            b"HKFRA:3:1++20250101++1000,:EUR+1'"
        );
    }
}
