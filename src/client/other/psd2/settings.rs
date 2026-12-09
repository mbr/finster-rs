//! Version-specific SCA configuration changes.

use crate::{
    field::schema::layouts::KontoverbindungInternationalV1,
    segments::{hi, hk},
};

/// Requested replacement values for the bank's configurable settings.
///
/// Select the version explicitly: fields that look similar across versions
/// do not necessarily have the same meaning. The change applies to the user,
/// not only to the account supplied to authorize it.
pub enum Psd2SettingsChange {
    /// Original TPP interface and exemption configuration.
    V1(LegacySettingsChange),
    /// Account access and low-value payment exemption configuration.
    V2(ExemptionSettingsChange),
}

/// Configuration fields available in version one.
#[derive(Default)]
pub struct LegacySettingsChange {
    /// Permit third-party access.
    pub third_party_access: Option<bool>,
    /// Days between strong authentications.
    pub days_without_sca: Option<u64>,
    /// Maximum unattended queries per day.
    pub unattended_queries: Option<u64>,
    /// Use the trusted beneficiary list.
    pub use_whitelist: Option<bool>,
    /// Exempt transfers to self.
    pub payments_to_self: Option<bool>,
    /// Individual low-value payment limit.
    pub low_value_limit: Option<u64>,
    /// Consecutive low-value payment total.
    pub cumulative_limit: Option<u64>,
    /// Consecutive low-value payment count.
    pub count_limit: Option<u64>,
    /// Enable transaction risk analysis.
    pub risk_analysis: Option<bool>,
    /// Transaction risk analysis amount limit.
    pub risk_limit: Option<u64>,
    /// Use SCA exemptions.
    pub use_exemptions: Option<bool>,
}

/// Configuration fields available in version two.
#[derive(Default)]
pub struct ExemptionSettingsChange {
    /// Permit SCA exemptions for account access.
    pub account_access: Option<bool>,
    /// Days between strong authentications.
    pub days_without_sca: Option<u64>,
    /// Activate or deactivate the beneficiary list.
    pub whitelist_active: Option<bool>,
    /// Exempt transfers to self.
    pub payments_to_self: Option<bool>,
    /// Permit low-value payment exemptions.
    pub low_value_payments: Option<bool>,
    /// Individual low-value payment limit.
    pub low_value_limit: Option<u64>,
    /// Consecutive low-value payment total.
    pub cumulative_limit: Option<u64>,
    /// Consecutive low-value payment count.
    pub count_limit: Option<u64>,
}

impl LegacySettingsChange {
    /// Rejects missing advertised settings and unadvertised changes.
    pub(super) fn build(
        &self,
        b: hi::Hipkas1,
        account: Option<KontoverbindungInternationalV1>,
    ) -> Option<hk::Hkpka1> {
        let fields = [
            (
                self.third_party_access.is_some(),
                b.deaktivieren_tppschnittstelle_konfigurierbar,
            ),
            (
                self.days_without_sca.is_some(),
                b.anzahl_tage_ohne_sca_konfigurierbar,
            ),
            (
                self.unattended_queries.is_some(),
                b.anzahl_unbedienter_abrufe_pro_tag_konfigurierbar,
            ),
            (
                self.use_whitelist.is_some(),
                b.whitelist_verwenden_konfigurierbar,
            ),
            (
                self.payments_to_self.is_some(),
                b.zahlung_an_sich_selbst_konfigurierbar,
            ),
            (
                self.low_value_limit.is_some(),
                b.maximaler_kleinbetrag_konfigurierbar,
            ),
            (
                self.cumulative_limit.is_some(),
                b.summe_kleinbetragszahlungen_in_folge_konfigurierbar,
            ),
            (
                self.count_limit.is_some(),
                b.anzahl_kleinbetragszahlungen_in_folge_konfigurierbar,
            ),
            (self.risk_analysis.is_some(), b.tra_verwenden_konfigurierbar),
            (
                self.risk_limit.is_some(),
                b.maximaler_betrag_gemaess_tra_konfigurierbar,
            ),
        ];
        (fields.iter().all(|(present, allowed)| present == allowed)
            && (fields.iter().any(|(present, _)| *present) || self.use_exemptions.is_some()))
        .then_some(hk::Hkpka1 {
            kontoverbindung_international: account,
            zugang_ueber_drittdienstleister_moeglich: self.third_party_access,
            anzahl_tage_ohne_sca: self.days_without_sca,
            anzahl_unbedienter_abrufe_pro_tag: self.unattended_queries,
            whitelist_verwenden: self.use_whitelist,
            zahlung_an_sich_selbst: self.payments_to_self,
            maximaler_kleinbetrag: self.low_value_limit,
            summe_kleinbetragszahlungen_in_folge: self.cumulative_limit,
            anzahl_kleinbetragszahlungen_in_folge: self.count_limit,
            tra_verwenden: self.risk_analysis,
            maximaler_betrag_gemaess_tra: self.risk_limit,
            sca_ausnahmen_verwenden: self.use_exemptions,
        })
    }
}

impl ExemptionSettingsChange {
    /// Couples amount and day fields to the corresponding BPD exemptions.
    pub(super) fn build(
        &self,
        b: hi::Hipkas2,
        account: Option<KontoverbindungInternationalV1>,
    ) -> Option<hk::Hkpka2> {
        let low = b.scaausnahmen_verwenden_fuer_kleinbetragszahlungen_erlaubt;
        let access = b.scaausnahmen_verwenden_fuer_kontozugriff_erlaubt;
        let fields = [
            (self.account_access.is_some(), access),
            (
                self.days_without_sca.is_some(),
                access && b.anzahl_tage_ohne_sca_konfigurierbar,
            ),
            (
                self.whitelist_active.is_some(),
                b.status_whitelist_zahlungsempfaengerkonten_konfigurierbar,
            ),
            (
                self.payments_to_self.is_some(),
                b.zahlung_an_sich_selbst_konfigurierbar,
            ),
            (self.low_value_payments.is_some(), low),
            (
                self.low_value_limit.is_some(),
                low && b.maximaler_kleinbetrag_konfigurierbar,
            ),
            (
                self.cumulative_limit.is_some(),
                low && b.summe_kleinbetragszahlungen_in_folge_konfigurierbar,
            ),
            (
                self.count_limit.is_some(),
                low && b.anzahl_kleinbetragszahlungen_in_folge_konfigurierbar,
            ),
        ];
        (fields.iter().all(|(present, allowed)| present == allowed)
            && fields.iter().any(|(present, _)| *present))
        .then_some(hk::Hkpka2 {
            kontoverbindung_international: account,
            scaausnahmen_verwenden_fuer_kontozugriff: self.account_access,
            anzahl_tage_ohne_sca: self.days_without_sca,
            status_whitelist_zahlungsempfaengerkonten: self
                .whitelist_active
                .map(|active| if active { "A" } else { "I" }.to_owned()),
            zahlung_an_sich_selbst: self.payments_to_self,
            scaausnahmen_verwenden_fuer_kleinbetragszahlungen: self.low_value_payments,
            maximaler_kleinbetrag: self.low_value_limit,
            summe_kleinbetragszahlungen_in_folge: self.cumulative_limit,
            anzahl_kleinbetragszahlungen_in_folge: self.count_limit,
        })
    }
}
