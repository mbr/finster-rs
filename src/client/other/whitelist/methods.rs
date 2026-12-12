//! Executes negotiated, single-instruction allowlist operations.

use std::collections::HashSet;

use super::{
    AllowlistAccount, AllowlistBeneficiary, AllowlistChanges, AllowlistStatus, ListedBeneficiary,
    acknowledge, deletion, entries, next_page, records, status,
};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
    },
    field::schema::layouts::KontoverbindungInternationalV1,
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// Decodes the selected parameter layout without accepting a nearby version.
fn bpd<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported("missing allowlist parameters"))?
        .decode_as()
        .map_err(Error::Decode)
}

/// Resolves permission and identifies the account only in the permitted scope.
fn owner(
    caps: &Capabilities,
    job: &str,
    id: Option<&AccountId>,
    required: bool,
    forbidden: bool,
) -> Result<Option<KontoverbindungInternationalV1>, Error> {
    caps.check_general(job)?;
    if let Some(id) = id {
        if forbidden {
            return Err(Error::Protocol(
                "own account forbidden for user-scoped allowlist instruction",
            ));
        }
        caps.check_account(id, job)?;
        let account = caps.account(id)?;
        Ok(Some(KontoverbindungInternationalV1 {
            iban: account.iban.clone(),
            bic: None,
            konto_depotnummer: account.account.as_ref().map(|n| n.number.clone()),
            unterkontomerkmal: account.account.as_ref().and_then(|n| n.subaccount.clone()),
            kreditinstitutskennung: account.account.as_ref().map(|n| n.bank.clone()),
        }))
    } else {
        if required {
            return Err(Error::Protocol(
                "allowlist operation requires an own account",
            ));
        }
        Ok(None)
    }
}

impl<T: Transport> Client<T> {
    /// Retrieves all trusted beneficiaries in bank order, following continuations.
    pub fn allowlist(
        &mut self,
        account: Option<&AccountId>,
    ) -> Operation<impl Future<Output = Result<Vec<ListedBeneficiary>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let v = caps.negotiate_bank("HIPWBS", &[1, 2])?;
            let settings = if v == 1 {
                bpd::<hi::Hipwbs1>(caps)?.parameter_eintraege_einer_whitelist_abrufen
            } else {
                bpd::<hi::Hipwbs2>(caps)?.parameter_eintraege_einer_whitelist_abrufen
            };
            let own = owner(
                caps,
                "HKPWB",
                account,
                settings.eigene_kontoverbindung_erforderlich,
                false,
            )?
            .map(AllowlistAccount::from);
            let snapshot = caps.snapshot_id();
            let mut result = Vec::new();
            let mut point = None;
            let mut seen = HashSet::new();
            let mut ids = HashSet::new();
            loop {
                let page = exchange_versioned!(self, v, Hkpwb1, Hkpwb2, {
                    kontoverbindung_international_auftraggeber: own.clone().map(Into::into),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: point,
                })?;
                let rows = entries(&page, v)?;
                if rows.is_empty() && !result.is_empty() {
                    return Err(Error::Protocol("contradictory empty allowlist"));
                }
                for data in rows {
                    if !ids.insert(data.id.clone()) {
                        return Err(Error::Protocol("duplicate allowlist technical ID"));
                    }
                    result.push(ListedBeneficiary {
                        data,
                        snapshot,
                        scope: account.copied(),
                    });
                }
                point = next_page(&page, &mut seen)?;
                if point.is_none() {
                    return Ok(result);
                }
            }
        })
    }

    /// Adds one trusted beneficiary and returns the bank's optional technical ID.
    ///
    /// If no ID is reported, list entries to find it. Never replay the creation.
    pub fn add_allowlist_entry(
        &mut self,
        account: Option<&AccountId>,
        name: String,
        beneficiary_name: String,
        beneficiary: AllowlistBeneficiary,
    ) -> Operation<impl Future<Output = Result<Option<String>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let v = caps.negotiate_bank("HIPWES", &[1, 2])?;
            let required = if v == 1 {
                bpd::<hi::Hipwes1>(caps)?
                    .parameter_eintrag_in_einer_psd2_whitelist_anlegen
                    .is_some_and(|p| p.eigene_kontoverbindung_erforderlich)
            } else {
                bpd::<hi::Hipwes2>(caps)?.eigene_kontoverbindung_erforderlich
            };
            let own = owner(caps, "HKPWE", account, required, v == 2 && !required)?;
            let page = exchange_versioned!(self, v, Hkpwe1, Hkpwe2, {
                kontoverbindung_international_auftraggeber: own,
                name_whitelisteintrag: name,
                sepaname_beguenstigter: beneficiary_name,
                kontoverbindung_international_beguenstigter: beneficiary.account()?,
            })?;
            acknowledge(&page)?;
            let mut ids: Vec<_> = if v == 1 {
                records::<hi::Hipwe1>(&page)?
                    .into_iter()
                    .map(|row| row.technische_kennung)
                    .collect()
            } else {
                records::<hi::Hipwe2>(&page)?
                    .into_iter()
                    .map(|row| row.technische_kennung)
                    .collect()
            };
            if ids.len() != 1 {
                return Err(Error::Protocol(
                    "missing or duplicate allowlist creation response; do not resubmit",
                ));
            }
            Ok(ids.pop().flatten())
        })
    }

    /// Changes an entry identified by the bank's technical ID.
    ///
    /// Version two requires one replacement value for every changeable field.
    /// List current entries first to retain values that should not change.
    pub fn amend_allowlist_entry(
        &mut self,
        entry: &ListedBeneficiary,
        changes: AllowlistChanges,
    ) -> Operation<impl Future<Output = Result<AllowlistStatus, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            if caps.snapshot_id() != entry.snapshot {
                return Err(Error::Protocol("stale allowlist entry"));
            }
            let account = entry.scope.as_ref();
            let v = caps.negotiate_bank("HIPWAS", &[1, 2])?;
            let fields = (
                changes.name.is_some(),
                changes.beneficiary_name.is_some(),
                changes.beneficiary.is_some(),
            );
            if fields == (false, false, false) {
                return Err(Error::Protocol("no allowlist changes supplied"));
            }
            let required = if v == 1 {
                bpd::<hi::Hipwas1>(caps)?
                    .parameter_eintrag_in_einer_psd2_whitelist_aendern
                    .is_some_and(|p| p.eigene_kontoverbindung_erforderlich)
            } else {
                let p = bpd::<hi::Hipwas2>(caps)?;
                if fields
                    != (
                        p.aendern_name_whitelist_eintrag_erlaubt,
                        p.aendern_sepaname_beguenstigter_erlaubt,
                        p.aendern_kontoverbindung_international_beguenstigter_erlaubt,
                    )
                {
                    return Err(Error::Protocol(
                        "replacement fields do not match allowlist permissions",
                    ));
                }
                p.eigene_kontoverbindung_erforderlich
            };
            let own = owner(caps, "HKPWA", account, required, v == 2 && !required)?;
            let page = exchange_versioned!(self, v, Hkpwa1, Hkpwa2, {
                kontoverbindung_international_auftraggeber: own,
                technische_kennung: entry.data.id.clone(),
                name_whitelisteintrag: changes.name,
                sepaname_beguenstigter: changes.beneficiary_name,
                kontoverbindung_international_beguenstigter: changes.beneficiary.map(|b| b.account()).transpose()?,
            })?;
            status(&page)
        })
    }

    /// Deletes exactly one trusted beneficiary, echoing bank data when required.
    pub fn delete_allowlist_entry(
        &mut self,
        entry: &ListedBeneficiary,
    ) -> Operation<impl Future<Output = Result<AllowlistStatus, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            if caps.snapshot_id() != entry.snapshot {
                return Err(Error::Protocol("stale allowlist entry"));
            }
            let account = entry.scope.as_ref();
            caps.negotiate_bank("HIPWLS", &[1])?;
            let settings =
                bpd::<hi::Hipwls1>(caps)?.parameter_eintrag_aus_einer_psd2_whitelist_loeschen;
            let own = owner(
                caps,
                "HKPWL",
                account,
                settings.eigene_kontoverbindung_erforderlich,
                false,
            )?;
            let job = deletion(&settings, own, entry.entry()).ok_or(Error::Protocol(
                "missing allowlist data required for deletion",
            ))?;
            status(&self.exchange(job).await?)
        })
    }
}
