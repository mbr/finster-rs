//! Builds revocations from a listed provider, preserving its identifiers.

use crate::{
    client::Error,
    field::schema::{
        codes::ThirdPartyRole,
        layouts::{InformationAispV1, InformationPiispV1, KontoverbindungInternationalV1},
    },
    segments::{hi, hk},
};

/// The scope of a revocation. A subscription-only request is never widened.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum RevocationScope {
    /// Revoke the provider registration.
    Registration,
    /// Revoke only the listed active AISP subscription (version one).
    Subscription,
}

/// Copies the bank identifiers and encodes the BPD-controlled scope flag.
pub(super) fn legacy_revocation(
    entry: &hi::Hipvb1,
    account: KontoverbindungInternationalV1,
    scope: RevocationScope,
    subscription_allowed: bool,
) -> Result<hk::Hkpvl1, Error> {
    let subscription = scope == RevocationScope::Subscription;
    if subscription
        && !(subscription_allowed
            && entry.tpprolle == ThirdPartyRole::AccountInformation
            && entry.aispabonnement_vorhanden == Some(true))
    {
        return Err(Error::Unsupported(
            "subscription-only revocation not available",
        ));
    }
    Ok(hk::Hkpvl1 {
        kontoverbindung_international: Some(account),
        tpp_name: entry.tpp_name.clone(),
        eidasregistrierung: entry.eidasregistrierung.clone(),
        tpprolle: entry.tpprolle,
        technische_kennung: entry.technische_kennung.clone(),
        nur_abonnement_widerrufen: subscription_allowed.then_some(subscription),
    })
}

/// Selects only mandatory echo fields, rejecting ambiguous target details.
pub(super) fn revocation(
    entry: &hi::Hipvb2,
    account: KontoverbindungInternationalV1,
    scope: RevocationScope,
    details_required: bool,
) -> Result<hk::Hkpvl2, Error> {
    if scope == RevocationScope::Subscription {
        return Err(Error::Unsupported(
            "HKPVL version two has no subscription-only switch",
        ));
    }
    let mut information_aisp = None;
    let mut information_piisp = None;
    if details_required {
        match entry.tpprolle {
            ThirdPartyRole::AccountInformation => {
                let [info] = entry.information_aisp.as_slice() else {
                    return Err(Error::Unsupported(
                        "a single AISP detail is required for revocation",
                    ));
                };
                information_aisp = Some(InformationAispV1 {
                    aktives_aispabonnement: info.aktives_aispabonnement,
                    aispabonnementkennung: info.aispabonnementkennung.clone(),
                    aispabrufe_taeglich: None,
                    aispabodauer: None,
                    aisphistorie: None,
                    anzahl_transaktionen_gesamt: None,
                    datum_letzte_transaktion: None,
                    uhrzeit_letzte_transaktion: None,
                    alle_konten: None,
                    kontoverbindung_international: Vec::new(),
                });
            }
            ThirdPartyRole::CardIssuing => {
                let Some([info]) = entry
                    .informationen_piisp
                    .as_ref()
                    .map(|details| details.information_piisp.as_slice())
                else {
                    return Err(Error::Unsupported(
                        "a single PIISP detail is required for revocation",
                    ));
                };
                if info.kontoverbindung_international.iban != account.iban {
                    return Err(Error::Protocol(
                        "listed PIISP account differs from revocation account",
                    ));
                }
                information_piisp = Some(InformationPiispV1 {
                    kontoverbindung_international: super::copy_account(
                        &info.kontoverbindung_international,
                    ),
                    piispkartennummer: None,
                    piispkartenproduktbezeichnung: None,
                    anzahl_transaktionen_gesamt: None,
                    datum_letzte_transaktion: None,
                    uhrzeit_letzte_transaktion: None,
                });
            }
            _ => {}
        }
    }
    Ok(hk::Hkpvl2 {
        kontoverbindung_international: Some(account),
        tpp_name: entry.tpp_name.clone(),
        eidasregistrierung: entry.eidasregistrierung.clone(),
        tpprolle: entry.tpprolle,
        technische_kennung: entry.technische_kennung.clone(),
        information_aisp,
        information_piisp,
    })
}
