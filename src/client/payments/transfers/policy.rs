//! Converts version-specific transfer parameters into preflight constraints.

use super::document::Summary;
use crate::{client::Error, segments::hi, wire::ParsedSegment};

/// Transfer constraints from the selected version of one BPD declaration.
#[derive(Default)]
pub(super) struct Policy {
    /// Number of transfer instructions allowed, or zero for an unlimited batch.
    max: u64,
    /// Calendar-day notice window for a scheduled transfer.
    days: Option<(u64, u64)>,
    /// Whether a batch total must be transmitted.
    pub total: bool,
    /// Whether the conversion-consent field may be transmitted.
    pub conversion: bool,
    /// Job-specific formats that supersede the general list.
    pub formats: Vec<String>,
    /// ISO purpose codes permitted when present.
    purpose: Option<String>,
    /// Minimum intraday scheduling notice in minutes.
    minutes: u64,
}

impl Policy {
    /// Decodes the exact negotiated layout, including optional overrides.
    pub(super) fn decode(job: &str, v: u16, seg: &ParsedSegment) -> Result<Self, Error> {
        let mut p = Self {
            max: 1,
            ..Default::default()
        };
        macro_rules! read {
            ($ty:ident) => {
                seg.decode_as::<hi::$ty>().map_err(Error::Decode)?
            };
        }
        macro_rules! bulk {
            ($g:ident) => {{
                p.max = $g.maximale_anzahl_credittransfertransactioninformation;
                p.total = $g.summenfeld_benoetigt;
            }};
        }
        macro_rules! local {
            ($g:ident) => {{
                p.formats = $g.unterstuetzte_sepadatenformate;
                p.purpose = $g.zulaessige_purpose_codes;
            }};
        }
        macro_rules! scheduled {
            ($g:ident) => {
                p.days = Some(($g.minimale_vorlaufzeit, $g.maximale_vorlaufzeit))
            };
        }
        macro_rules! instant_schedule {
            ($g:ident) => {{
                bulk!($g);
                scheduled!($g);
                p.minutes = $g.minimale_vorlaufzeit_minuten.unwrap_or(0);
                local!($g);
            }};
        }
        match (job, v) {
            ("HKCCS", 1) => {
                read!(Hiccss1);
            }
            ("HKCVE", 1) => {
                read!(Hicves1);
            }
            ("HKCVA", 1) => {
                read!(Hicvas1);
            }
            ("HKCSA" | "HKCSE", 1) => {
                let g = if job == "HKCSA" {
                    read!(Hicsas1).0.group
                } else {
                    read!(Hicses1).0.group
                };
                p.days = Some((g.minimum_days.into(), g.maximum_days.into()));
            }
            ("HKCCM", 1) => {
                let g = read!(Hiccms1).parameter_sepasammelueberweisung;
                bulk!(g);
            }
            ("HKCME", 1) => {
                let g = read!(Hicmes1).parameter_terminierte_sepasammelueberweisung_einreichen;
                bulk!(g);
                scheduled!(g);
            }
            ("HKCUM", 1) => {
                let g = read!(Hicums1).parameter_sepaueberweisung_auf_ein_empfaengerkonto;
                p.formats = g.unterstuetzte_sepa_datenformate;
                p.purpose = Some(g.zulaessige_purpose_codes);
            }
            ("HKCSU", 1) => {
                let g = read!(Hicsus1).parameter_eilzahlung;
                local!(g);
            }
            ("HKCMU", 1) => {
                let g = read!(Hicmus1).parameter_sammeleilzahlung;
                bulk!(g);
                local!(g);
            }
            ("HKIPZ", 1) => {
                let g = read!(Hiipzs1).parameter_sepainstant_payment_zahlung;
                local!(g);
            }
            ("HKIPZ", 2) => {
                let g = read!(Hiipzs2).parameter_sepainstant_payment_zahlung;
                p.conversion = g.umwandlung_nach_sepaueberweisung_zulaessig_erlaubt;
                local!(g);
            }
            ("HKIPM", 1) => {
                let g = read!(Hiipms1).parameter_sepainstant_payment_sammelzahlung;
                bulk!(g);
                local!(g);
            }
            ("HKIPM", 2) => {
                let g = read!(Hiipms2).parameter_sepainstant_payment_sammelzahlung;
                p.conversion = g.umwandlung_nach_sepaueberweisung_zulaessig_erlaubt;
                bulk!(g);
                local!(g);
            }
            ("HKIPE", 1) => {
                let g = read!(Hiipes1).parameter_terminierte_sepainstant_payment_sammelzahlung;
                instant_schedule!(g);
            }
            ("HKIPE", 2) => {
                let g = read!(Hiipes2).parameter_terminierte_sepainstant_payment_sammelzahlung;
                p.conversion = g.umwandlung_nach_sepaueberweisung_zulaessig_erlaubt;
                instant_schedule!(g);
            }
            _ => return Err(Error::Unsupported("unsupported transfer parameters")),
        }
        Ok(p)
    }
    /// Rejects documents inconsistent with transfer purpose, size or timing.
    pub(super) fn check(&self, job: &str, s: &Summary) -> Result<(), Error> {
        if job == "HKCME" && !s.has_control_sum {
            return Err(Error::Protocol(
                "scheduled batch requires a group header control sum",
            ));
        }
        if s.separate_bookings && matches!(job, "HKCCM" | "HKCME" | "HKCMU" | "HKIPE" | "HKIPM") {
            return Err(Error::Unsupported(
                "individual booking request in batch document",
            ));
        }
        if self.max != 0 && s.count > self.max {
            return Err(Error::Unsupported("transfer count exceeds bank limit"));
        }
        if let Some(allowed) = &self.purpose
            && s.purposes
                .iter()
                .any(|code| !allowed.split(';').any(|a| a == code))
        {
            return Err(Error::Unsupported("purpose code not permitted"));
        }
        let profile = match job {
            "HKCSU" | "HKCMU" => s.service.as_deref() == Some("URGP") && s.instrument.is_none(),
            "HKIPM" | "HKIPE" | "HKIPZ" => {
                s.instrument.as_deref() == Some("INST") && s.service.as_deref() == Some("SEPA")
            }
            _ => s.instrument.is_none() && matches!(s.service.as_deref(), None | Some("SEPA")),
        };
        if !profile {
            return Err(Error::Protocol(
                "payment type conflicts with requested transfer",
            ));
        }
        if let Some((min, max)) = self.days {
            let now = crate::client::banking_now()?;
            let days = now.date().duration_until(s.date).as_secs() / 86400;
            let midnight = s
                .date
                .at(0, 0, 0, 0)
                .to_zoned(now.time_zone().clone())
                .map_err(|_| Error::Unsupported("execution date not representable"))?;
            if !(min as i64..=max as i64).contains(&days)
                || self.minutes > 0
                    && midnight.timestamp().as_second() - now.timestamp().as_second()
                        < (self.minutes * 60) as i64
            {
                return Err(Error::Unsupported("execution outside bank notice window"));
            }
        } else if !matches!(job, "HKCVA" | "HKCVE") && s.date != jiff::civil::date(1999, 1, 1) {
            return Err(Error::Protocol(
                "immediate transfer requires 1999-01-01 execution date",
            ));
        }
        Ok(())
    }
}
