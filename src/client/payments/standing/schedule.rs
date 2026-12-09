//! Calendar-date standing order creation schedules.

use jiff::civil::Date;

use crate::{
    client::Error,
    field::schema::{
        VirtualDate,
        codes::ScheduleUnit,
        layouts::{DauerauftragdetailsV3, ParameterSepadauerauftragEinrichtenV1},
    },
};

/// Describes a recurring payment beginning on a real calendar date.
pub struct Schedule {
    /// First execution, also determining the weekday or day of month.
    pub first: Date,
    /// Last execution, if the order has a fixed term.
    pub last: Option<Date>,
    /// Unit of the repeat interval.
    pub unit: ScheduleUnit,
    /// Number of weeks or months between executions.
    pub interval: u8,
}

/// Encodes an actual calendar date in the wider FinTS virtual-date field.
pub(super) fn virtual_date(date: Date) -> Result<VirtualDate, Error> {
    Ok(VirtualDate {
        year: date
            .year()
            .try_into()
            .map_err(|_| Error::Protocol("negative standing order year"))?,
        month: date.month() as u8,
        day: date.day() as u8,
    })
}

/// Tests a fixed-width digit-list parameter without matching across entries.
fn permits(list: Option<&str>, width: usize, value: u8) -> bool {
    list.is_some_and(|s| {
        !s.is_empty()
            && s.len().is_multiple_of(width)
            && s.bytes().all(|b| b.is_ascii_digit())
            && (s == "0".repeat(width)
                || s.as_bytes()
                    .chunks_exact(width)
                    .any(|x| x == format!("{value:0width$}").as_bytes()))
    })
}

impl Schedule {
    /// Validates execution dates, lead time and the institution's interval lists.
    pub(super) fn checked(
        &self,
        p: &ParameterSepadauerauftragEinrichtenV1,
        today: Date,
    ) -> Result<DauerauftragdetailsV3, Error> {
        let days = today
            .until(self.first)
            .map_err(|_| Error::Protocol("invalid standing order start"))?
            .get_days();
        let lead = u64::try_from(days).ok();
        if !lead.is_some_and(|n| (p.minimale_vorlaufzeit..=p.maximale_vorlaufzeit).contains(&n))
            || self.last.is_some_and(|last| last < self.first)
        {
            return Err(Error::Protocol(
                "standing order dates outside supported window",
            ));
        }
        let (day, ok) = match self.unit {
            ScheduleUnit::Month => {
                let day = self.first.day() as u8;
                let last_ok = self.last.is_none_or(|d| {
                    d.day() == self.first.day()
                        && ((i32::from(d.year()) - i32::from(self.first.year())) * 12
                            + i32::from(d.month())
                            - i32::from(self.first.month()))
                            % i32::from(self.interval.max(1))
                            == 0
                });
                (
                    day,
                    last_ok
                        && (1..=28).contains(&day)
                        && (1..=12).contains(&self.interval)
                        && permits(Some(&p.turnus_in_monaten), 2, self.interval)
                        && permits(Some(&p.ausfuehrungstage_pro_monat), 2, day),
                )
            }
            ScheduleUnit::Week => {
                let day = self.first.weekday().to_monday_one_offset() as u8;
                let last_ok = self.last.is_none_or(|d| {
                    self.first
                        .until(d)
                        .is_ok_and(|s| s.get_days() % (7 * i32::from(self.interval.max(1))) == 0)
                });
                (
                    day,
                    last_ok
                        && (1..=52).contains(&self.interval)
                        && permits(p.turnus_in_wochen.as_deref(), 2, self.interval)
                        && permits(p.ausfuehrungstage_pro_woche.as_deref(), 1, day),
                )
            }
        };
        if !ok {
            return Err(Error::Unsupported("standing order recurrence"));
        }
        Ok(DauerauftragdetailsV3 {
            erstmals_ausfuehren_am: virtual_date(self.first)?,
            letztmals_ausfuehren_am: self.last.map(virtual_date).transpose()?,
            zeiteinheit: self.unit,
            turnus: self.interval.into(),
            ausfuehrungstag: day.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::{Schedule, ScheduleUnit, permits};
    use crate::{segments::hi::Hicdes1, wire::parse_message};

    #[test]
    fn creation_window_and_cadence_come_from_bpd() {
        let segs = parse_message(b"HICDES:6:1:4+1+1+1+4:2:30:0103:0115'")
            .expect("bank schedule parameters");
        let params = segs[0]
            .decode_as::<Hicdes1>()
            .expect("HICDES")
            .parameter_sepadauerauftrag_einrichten;
        let today = date(2030, 1, 1);
        let mut schedule = Schedule {
            first: date(2030, 1, 15),
            last: Some(date(2030, 7, 15)),
            unit: ScheduleUnit::Month,
            interval: 3,
        };
        assert_eq!(
            schedule.checked(&params, today).expect("quarterly").turnus,
            3
        );
        schedule.last = Some(date(2030, 6, 15));
        assert!(schedule.checked(&params, today).is_err());
        schedule.last = None;
        assert!(schedule.checked(&params, date(2030, 1, 14)).is_err());
    }

    #[test]
    fn intervals_do_not_match_across_field_boundaries() {
        assert!(!permits(Some("010203"), 2, 10));
        assert!(permits(Some("010203"), 2, 2));
        assert!(permits(Some("00"), 2, 12));
        assert!(!permits(None, 2, 1));
    }
}
