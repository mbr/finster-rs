//! Submits caller-prepared DTAZV files without converting their contents.
//!
//! The supported intersection of Finanzdatenformate B.2.1--3 is deliberately
//! narrow: one numeric-length Q/T+/Z file, euro payments without separate fee
//! accounts, instructions or reporting records, using beneficiary BIC/IBAN.
//! The caller remains responsible for beneficiary details and statutory reports.
//! In particular, bank feedback `3710` calls for review of Bundesbank reporting
//! obligations, not retransmission of the payment.

use super::feedback_only;
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
        payments::verification,
    },
    field::{
        Bic, CountryCode, Decimal, NationalAccount,
        business::eue::Handbook,
        schema::layouts::{KontoverbindungInternationalV1, ParameterAuslandsueberweisungV2},
    },
    segments::{hi, hk},
    transport::Transport,
};

/// Identifies the layout the caller used to produce the document.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edition {
    /// Effective July 1, 2003.
    July2003 = 2003,
    /// Effective May 1, 2004.
    May2004 = 2004,
    /// Effective October 31, 2009.
    October2009 = 2009,
}

/// Fails closed on documents outside the checked subset.
fn invalid() -> Error {
    Error::Unsupported("unsupported or inconsistent DTAZV file")
}

/// Reads a fixed-width, zero-padded numeric field.
fn number(s: &[u8]) -> Result<u64, Error> {
    s.iter()
        .try_fold(0u64, |n, &b| {
            if b.is_ascii_digit() {
                n.checked_mul(10)?.checked_add(u64::from(b - b'0'))
            } else {
                None
            }
        })
        .ok_or_else(invalid)
}

/// Checks ISO 13616 syntax and checksum without allocating a numeric string.
pub(super) fn iban(s: &[u8]) -> bool {
    if !(15..=34).contains(&s.len())
        || !s[..2].iter().all(u8::is_ascii_uppercase)
        || !s[2..4].iter().all(u8::is_ascii_digit)
        || matches!(&s[2..4], b"00" | b"01" | b"99")
    {
        return false;
    }
    let mut r = 0u32;
    for &b in s[4..].iter().chain(&s[..4]) {
        r = match b {
            b'0'..=b'9' => r * 10 + u32::from(b - b'0'),
            b'A'..=b'Z' => r * 100 + 10 + u32::from(b - b'A'),
            _ => return false,
        } % 97;
    }
    r == 1
}

/// Checks the bank, country, location and optional branch parts of a BIC.
pub(super) fn bic(s: &[u8]) -> bool {
    matches!(s.len(), 8 | 11)
        && s[..6].iter().all(u8::is_ascii_uppercase)
        && s[6..]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Compares an amount in thousandths with an exact FinTS EUR amount.
fn exceeds(milli: u64, limit: Decimal) -> bool {
    u128::from(milli) * 10u128.pow(u32::from(limit.scale()))
        > u128::from(limit.coefficient()) * 1000
}

/// Reads a calendar-valid six-digit date within this century.
fn date(s: &[u8]) -> Result<jiff::civil::Date, Error> {
    jiff::civil::Date::new(
        2000 + number(&s[..2])? as i16,
        number(&s[2..4])? as i8,
        number(&s[4..])? as i8,
    )
    .map_err(|_| invalid())
}

/// Checks common framing, every debtor, the supported payment profile and Z totals.
fn inspect(
    file: &[u8],
    account: &NationalAccount,
    max: u64,
    threshold: Decimal,
    eue: Option<&Handbook>,
) -> Result<(), Error> {
    if file.len() < 1280
        || !(file.len() - 512).is_multiple_of(768)
        || !file
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b" .,-/+".contains(b))
    {
        return Err(invalid());
    }
    let (q, rest) = file.split_at(256);
    let (ts, z) = rest.split_at(rest.len() - 256);
    let count = (ts.len() / 768) as u64;
    let blz = account.bank.code.as_deref().ok_or_else(invalid)?.as_bytes();
    if account.bank.country != CountryCode::GERMANY
        || account.bank.validate_german_blz().is_err()
        || account.subaccount.is_some()
        || !(1..=10).contains(&account.number.len())
        || number(account.number.as_bytes())? == 0
    {
        return Err(invalid());
    }
    let debtor = format!("{:0>10}", account.number);
    let created = date(&q[163..169])?;
    let execution = date(&q[171..177])?;
    if &q[..5] != b"0256Q"
        || &q[5..13] != blz
        || !q[13..23].iter().all(u8::is_ascii_digit)
        || q[23..58].trim_ascii_end().is_empty()
        || !q[169..171].iter().all(u8::is_ascii_digit)
        || execution < created
        || execution
            > created
                .checked_add(jiff::Span::new().days(15))
                .map_err(|_| invalid())?
        || q[177] != b'N'
        || number(&q[178..188])? != 0
        || !q[188..].trim_ascii_end().is_empty()
        || &z[..5] != b"0256Z"
        || number(&z[20..35])? != count
        || !z[35..].trim_ascii_end().is_empty()
        || (max != 0 && count > max)
    {
        return Err(invalid());
    }
    let mut sum = 0u64;
    for t in ts.chunks_exact(768) {
        let bank = t[53..64].trim_ascii_end();
        let recipient = t[421..455].trim_ascii_end();
        let country = &t[207..209];
        if &t[..5] != b"0768T"
            || &t[5..13] != blz
            || &t[13..16] != b"EUR"
            || &t[16..26] != debtor.as_bytes()
            || number(&t[26..40])? != 0
            || &t[40..43] != b"   "
            || number(&t[43..53])? != 0
            || !bic(bank)
            || !t[64..207].trim_ascii_end().is_empty()
            || t[209] != b' '
            || !country.iter().all(u8::is_ascii_uppercase)
            || t[210..245].trim_ascii_end().is_empty()
            || !t[350..420].trim_ascii_end().is_empty()
            || t[420] != b'/'
            || !iban(recipient)
            || &recipient[..2] != country
            || &bank[4..6] != country
            || &t[455..458] != b"EUR"
            || number(&t[615..623])? != 0
            || !t[623..648].trim_ascii_end().is_empty()
            || &t[648..650] != b"00"
            || &t[650..652] != if eue.is_some() { b"11" } else { b"00" }
            || t[714] != b'0'
            || !t[715..766].trim_ascii_end().is_empty()
            || &t[766..] != b"00"
        {
            return Err(invalid());
        }
        let whole = number(&t[458..472])?;
        let amount = whole * 1000 + number(&t[472..475])?;
        if amount == 0 || !amount.is_multiple_of(10) || exceeds(amount, threshold) {
            return Err(invalid());
        }
        if let Some(h) = eue {
            let dest = unique(
                h.destinations
                    .iter()
                    .flatten()
                    .filter(|d| d.country.as_bytes() == country),
            )?;
            if dest
                .limit
                .is_some_and(|l| l.currency.as_str() != "EUR" || exceeds(amount, l.value))
            {
                return Err(invalid());
            }
        }
        sum = sum.checked_add(whole).ok_or_else(invalid)?;
    }
    if number(&z[5..20])? != sum {
        return Err(invalid());
    }
    Ok(())
}

/// Requires an unambiguous advertised handbook or destination.
fn unique<T>(mut values: impl Iterator<Item = T>) -> Result<T, Error> {
    let first = values.next().ok_or_else(invalid)?;
    if values.next().is_some() {
        Err(invalid())
    } else {
        Ok(first)
    }
}

/// Resolves an unrestricted EUR debtor in the current snapshot.
fn debtor(c: &Capabilities, id: &AccountId, job: &str) -> Result<NationalAccount, Error> {
    let a = c.account(id)?;
    if a.currency.is_none_or(|v| v.as_str() != "EUR")
        || a.limit.is_some()
        || a.permissions
            .iter()
            .any(|p| p.transaction == job && p.limit.is_some())
    {
        return Err(Error::Unsupported("DTAZV account currency or UPD limit"));
    }
    a.account.clone().ok_or_else(invalid)
}

/// Checks version-specific handbook and payment type declarations.
fn aub_limits(
    p: &ParameterAuslandsueberweisungV2,
    edition: Edition,
) -> Result<Option<(u64, Decimal)>, Error> {
    let mut matching = p
        .parameter_dtazvversion_auslandueberweisung
        .iter()
        .filter(|h| h.dtazv_handbuch == edition as u64);
    let Some(h) = matching.next() else {
        return Ok(None);
    };
    if matching.next().is_some() {
        return Err(invalid());
    }
    if !h.erlaubte_zahlungsarten.as_deref().is_some_and(|s| {
        s.split(';')
            .all(|k| k.len() == 2 && k.bytes().all(|b| b.is_ascii_digit()))
            && s.split(';').any(|k| k == "00")
    }) {
        return Err(Error::Unsupported("DTAZV standard payment not advertised"));
    }
    Ok(Some((h.maximale_anzahl_tsaetze, h.meldepflichtgrenzbetrag)))
}

impl<T: Transport> Client<T> {
    /// Submits a standard EUR payment file once (C.5.1.1, type 00).
    ///
    /// Version 9 needs the servicing bank BIC and a matching German UPD IBAN.
    /// Success means acceptance, not settlement. Never retry an uncertain order.
    pub fn submit_dtazv_transfer(
        &mut self,
        id: &AccountId,
        edition: Edition,
        bank_bic: Option<&Bic>,
        file: Vec<u8>,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            verification::guard(self, "HKAUB")?;
            let c = self.capabilities();
            let versions: &[u16] = match edition {
                Edition::July2003 => &[6, 8, 9],
                Edition::May2004 => &[7, 8, 9],
                Edition::October2009 => &[8, 9],
            };
            let mut candidates = versions.iter().rev().copied();
            let domestic = debtor(c, id, "HKAUB")?;
            let legacy = Decimal::from_parts(12500, 0).map_err(|_| invalid())?;
            let (v, max, threshold) = loop {
                let v = candidates
                    .next()
                    .ok_or(Error::Unsupported("no matching DTAZV handbook advertised"))?;
                let Some(p) = c.parameter("HIAUBS", v) else {
                    continue;
                };
                c.negotiate(id, "HKAUB", "HIAUBS", &[v])?;
                let (jobs, limits) = match v {
                    6 => {
                        let b = p.decode_as::<hi::Hiaubs6>()?;
                        (
                            b.maximale_anzahl_auftraege,
                            Some((
                                b.parameter_auslandsueberweisung.maximale_anzahl_tsaetze,
                                legacy,
                            )),
                        )
                    }
                    7 => {
                        let b = p.decode_as::<hi::Hiaubs7>()?;
                        (
                            b.maximale_anzahl_auftraege,
                            Some((
                                b.parameter_auslandsueberweisung.maximale_anzahl_tsaetze,
                                legacy,
                            )),
                        )
                    }
                    8 => {
                        let b = p.decode_as::<hi::Hiaubs8>()?;
                        (
                            b.maximale_anzahl_auftraege,
                            aub_limits(&b.parameter_auslandsueberweisung, edition)?,
                        )
                    }
                    9 => {
                        let b = p.decode_as::<hi::Hiaubs9>()?;
                        (
                            b.maximale_anzahl_auftraege,
                            aub_limits(&b.parameter_auslandsueberweisung, edition)?,
                        )
                    }
                    _ => return Err(invalid()),
                };
                if let Some((max, threshold)) = limits {
                    if jobs == 0 {
                        return Err(invalid());
                    }
                    break (v, max, threshold);
                }
            };
            inspect(&file, &domestic, max, threshold, None)?;
            let year = edition as u64;
            let reply = match v {
                6 => {
                    self.exchange(hk::Hkaub6 {
                        kontoverbindung_auftraggeber: domestic,
                        dtazvdatensatz: file,
                    })
                    .await?
                }
                7 => {
                    self.exchange(hk::Hkaub7 {
                        kontoverbindung_auftraggeber: domestic,
                        dtazvdatensatz: file,
                    })
                    .await?
                }
                8 => {
                    self.exchange(hk::Hkaub8 {
                        kontoverbindung_auftraggeber: domestic,
                        dtazvhandbuch: year,
                        dtazvdatensatz: file,
                    })
                    .await?
                }
                9 => {
                    let i = c.account(id)?.iban.clone().ok_or_else(invalid)?;
                    let s = i.as_str().as_bytes();
                    let b = bank_bic.ok_or_else(invalid)?;
                    if s.len() != 22
                        || !s.starts_with(b"DE")
                        || !iban(s)
                        || s[4..12] != file[261..269]
                        || s[12..] != file[272..282]
                        || !bic(b.as_str().as_bytes())
                        || b.as_str().as_bytes().get(4..6) != Some(b"DE")
                    {
                        return Err(invalid());
                    }
                    self.exchange(hk::Hkaub9 {
                        kontoverbindung_international: KontoverbindungInternationalV1 {
                            iban: Some(i),
                            bic: Some(b.clone()),
                            konto_depotnummer: None,
                            unterkontomerkmal: None,
                            kreditinstitutskennung: None,
                        },
                        dtazvhandbuch: year,
                        dtazvdatensatz: file,
                    })
                    .await?
                }
                _ => return Err(invalid()),
            };
            feedback_only(&reply)
        })
    }

    /// Submits an express EUR payment file once (C.5.5, type 11).
    ///
    /// The bank must advertise the edition and every destination. No foreign
    /// currency ceilings are converted. Do not retry an uncertain order.
    pub fn submit_dtazv_express(
        &mut self,
        id: &AccountId,
        edition: Edition,
        file: Vec<u8>,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            verification::guard(self, "HKEUE")?;
            let c = self.capabilities();
            c.negotiate(id, "HKEUE", "HIEUES", &[2])?;
            let b = c
                .parameter("HIEUES", 2)
                .ok_or_else(invalid)?
                .decode_as::<hi::Hieues2>()?;
            let h = unique(b.handbooks.iter().filter(|h| h.year == edition as u16))?;
            let domestic = debtor(c, id, "HKEUE")?;
            if b.job.max_orders() == 0 {
                return Err(invalid());
            }
            inspect(
                &file,
                &domestic,
                u64::from(h.max_transfer_records),
                h.reporting_threshold,
                Some(h),
            )?;
            feedback_only(
                &self
                    .exchange(hk::Hkeue2 {
                        kontoverbindung_auftraggeber: domestic,
                        dtazvhandbuch: edition as u64,
                        dtazvdatensatz: file,
                    })
                    .await?,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Edition, aub_limits, inspect};
    use crate::{
        field::{
            Amount, BankId, CountryCode, Decimal, NationalAccount,
            business::eue::{Destination, Handbook},
        },
        parse_message,
        segments::hi,
    };

    /// Constructs two transfers whose fractional parts must not enter Z3.
    fn fixture(express: bool) -> Vec<u8> {
        let mut q = [b' '; 256];
        q[..23].copy_from_slice(b"0256Q123456780000004321");
        q[23..28].copy_from_slice(b"PAYER");
        q[163..188].copy_from_slice(b"26010101260101N0000000000");
        let mut t = [b' '; 768];
        t[..40].copy_from_slice(b"0768T12345678EUR000000012300000000000000");
        t[43..61].copy_from_slice(b"0000000000BKAUATWW");
        t[207..215].copy_from_slice(b"AT PAYEE");
        t[420..441].copy_from_slice(b"/AT611904300234573201");
        t[455..475].copy_from_slice(b"EUR00000000000001990");
        t[615..623].fill(b'0');
        t[648..652].copy_from_slice(if express { b"0011" } else { b"0000" });
        t[714] = b'0';
        t[766..].copy_from_slice(b"00");
        let mut z = [b' '; 256];
        z[..35].copy_from_slice(b"0256Z000000000000002000000000000002");
        [q.as_slice(), &t, &t, &z].concat()
    }
    #[test]
    fn checks_every_debtor_type_extension_and_trailer() {
        let a = NationalAccount {
            bank: BankId {
                country: CountryCode::GERMANY,
                code: Some("12345678".into()),
            },
            number: "123".into(),
            subaccount: None,
        };
        let limit = Decimal::from_parts(2, 0).expect("limit");
        let file = fixture(false);
        inspect(&file, &a, 2, limit, None).expect("standard file");
        assert!(inspect(&file, &a, 1, limit, None).is_err());
        for (i, b) in [
            (256 + 768 + 5, b'9'),
            (256 + 768 + 25, b'9'),
            (256 + 651, b'1'),
            (256 + 767, b'1'),
            (file.len() - 256 + 19, b'3'),
        ] {
            let mut changed = file.clone();
            changed[i] = b;
            assert!(inspect(&changed, &a, 0, limit, None).is_err());
        }
        let mut h = Handbook {
            year: 2009,
            max_transfer_records: 2,
            reporting_threshold: limit,
            reporting_records: vec![],
            instruction_keys: vec![],
            max_instruction_keys: None,
            destinations: vec![Some(Destination {
                country: "AT".into(),
                limit: None,
            })],
        };
        assert!(inspect(&file, &a, 0, limit, Some(&h)).is_err());
        let e = fixture(true);
        inspect(&e, &a, 2, limit, Some(&h)).expect("express file");
        h.destinations[0].as_mut().expect("destination").limit = Some(Amount {
            value: Decimal::from_parts(198, 2).expect("limit"),
            currency: "EUR".parse().expect("currency"),
        });
        assert!(inspect(&e, &a, 0, limit, Some(&h)).is_err());
        h.destinations.clear();
        assert!(inspect(&e, &a, 0, limit, Some(&h)).is_err());
    }
    #[test]
    fn selects_only_the_requested_advertised_handbook() {
        let rows = parse_message(b"HIAUBS:3:8:2+1+1+0+2004:5:12500,::::10:2009:2:1000,::::00;10'")
            .expect("BPD wire");
        let b = rows[0].decode_as::<hi::Hiaubs8>().expect("two editions");
        let p = b.parameter_auslandsueberweisung;
        assert!(
            aub_limits(&p, Edition::July2003)
                .expect("missing edition")
                .is_none()
        );
        assert!(aub_limits(&p, Edition::May2004).is_err());
        assert_eq!(
            aub_limits(&p, Edition::October2009)
                .expect("valid parameters")
                .expect("supported")
                .0,
            2
        );
    }
}
