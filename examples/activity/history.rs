//! Reads the complete available period without advancing a new-entry cursor.

mod camt;
mod swift;

use finster::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities, CapabilityError},
        statements::turnover::{TurnoverFormat, TurnoverPage, TurnoverReport},
    },
    segments::{
        SegmentPayload,
        hi::{Hicazs1, Hikazs6, Hikazs7},
    },
    transport::https::HttpsTransport,
};
use jiff::{Span, Timestamp, civil::Date};

/// One posting in the account currency, not a balance or a pending entry.
struct Entry {
    /// Bank booking date, or the MT940 value date if no booking date is given.
    date: Date,
    /// Signed decimal amount and currency, never converted through floating point.
    amount: String,
    /// Narrative from the transaction, escaped only on display.
    description: String,
}

/// Binds the negotiated format to its own BPD storage period.
#[derive(Clone, Copy)]
struct Plan {
    /// Requested document family and schema.
    format: TurnoverFormat<'static>,
    /// Version of the period order.
    version: u16,
    /// Advertised storage period, not a guarantee of postings on every day.
    days: u16,
}

/// Selects a locally usable layout without probing the bank.
fn version(
    caps: &Capabilities,
    id: &AccountId,
    job: &str,
    bpd: &str,
    versions: &[u16],
) -> Result<Option<u16>, Error> {
    let candidate = caps
        .negotiate(id, job, bpd, versions)
        .and_then(|v| Ok(caps.tan_required(job)?.map(|_| v)));
    match candidate {
        Ok(v) => Ok(v),
        Err(
            CapabilityError::Forbidden
            | CapabilityError::Unsupported
            | CapabilityError::MultipleSignatures,
        ) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Decodes the same parameter version that the client will use for retrieval.
fn params<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported(P::TYPE))?
        .decode_as()
        .map_err(Error::Decode)
}

/// Maximizes advertised history, preferring structured CAMT on ties.
fn plan(caps: &Capabilities, id: &AccountId) -> Result<Option<Plan>, Error> {
    let mut best = None;
    if let Some(version) = version(caps, id, "HKCAZ", "HICAZS", &[1])? {
        let p = params::<Hicazs1>(caps)?.0;
        if let Some(schema) = [camt::V08, camt::V02]
            .into_iter()
            .find(|schema| p.formats.iter().any(|f| f == schema))
        {
            best = Some(Plan {
                format: TurnoverFormat::Camt052(schema),
                version,
                days: p.retention_days,
            });
        }
    }
    if let Some(version) = version(caps, id, "HKKAZ", "HIKAZS", &[6, 7])? {
        let p = match version {
            7 => params::<Hikazs7>(caps)?.0,
            6 if caps.account(id)?.account.is_some() => params::<Hikazs6>(caps)?.0,
            _ => return Ok(best),
        };
        if best.is_none_or(|b| b.days < p.retention_days) {
            best = Some(Plan {
                format: TurnoverFormat::Swift,
                version,
                days: p.retention_days,
            });
        }
    }
    Ok(best)
}

/// Reassembles only booked payloads, in order, across continuation pages.
fn entries(
    format: TurnoverFormat<'_>,
    pages: Vec<TurnoverPage<TurnoverReport>>,
) -> Result<Vec<Entry>, Error> {
    let records = pages.into_iter().flat_map(|p| p.records);
    match format {
        TurnoverFormat::Swift => {
            let mut bytes = Vec::new();
            for record in records {
                let TurnoverReport::Swift { booked, .. } = record else {
                    return Err(Error::Protocol("expected MT940 report"));
                };
                bytes.extend(booked);
            }
            swift::parse(&bytes)
        }
        TurnoverFormat::Camt052(schema) => {
            let mut documents = Vec::new();
            for record in records {
                let TurnoverReport::Camt052(report) = record else {
                    return Err(Error::Protocol("expected camt.052 report"));
                };
                documents.extend(report.booked);
            }
            camt::parse(documents, schema)
        }
    }
}

/// Shows observed dates separately from the nominal retention window.
fn print_entries(mut rows: Vec<Entry>, start: Date, end: Date) {
    rows.sort_by_key(|row| row.date);
    if let (Some(first), Some(last)) = (rows.first(), rows.last()) {
        println!(
            "  {} booked entries dated {} through {}",
            rows.len(),
            first.date,
            last.date
        );
    } else {
        println!("  No booked entries returned.");
    }
    let days = |a: Date, b: Date| a.duration_until(b).as_secs() / 86_400;
    let mut within = rows.iter().filter(|e| (start..=end).contains(&e.date));
    if let Some(first) = within.next() {
        let last = within.next_back().unwrap_or(first);
        println!(
            "  Days without entries at window edges: {} before first, {} after last.",
            days(start, first.date),
            days(last.date, end)
        );
    } else {
        println!("  No dated entries in the nominal window.");
    }
    println!("  Days without postings do not establish that transactions are missing.");
    for row in rows {
        println!(
            "    {}  {}  {}",
            row.date,
            row.amount.escape_debug(),
            row.description.escape_debug()
        );
    }
}

/// Retrieves all available booked data once per eligible account.
pub(super) async fn show(client: &mut Client<HttpsTransport>) -> Result<(), Error> {
    let today = Timestamp::now()
        .in_tz("Europe/Berlin")
        .map_err(|_| Error::Protocol("German banking time zone unavailable"))?
        .date();
    let accounts: Vec<_> = client.accounts().map(|(id, _)| *id).collect();
    if accounts.is_empty() {
        println!("No accounts for booked history.");
    }
    for (i, id) in accounts.into_iter().enumerate() {
        println!("Account {} booked history:", i + 1);
        let Some(p) = plan(client.capabilities(), &id)? else {
            println!(
                "  No permitted period order with a supported layout, format and PIN/TAN rule."
            );
            continue;
        };
        let start = today
            .checked_sub(Span::new().days(i64::from(p.days) - 1))
            .map_err(|_| Error::Protocol("retention date out of range"))?;
        let (job, schema) = match p.format {
            TurnoverFormat::Swift => ("HKKAZ", "MT940; value date when booking date absent"),
            TurnoverFormat::Camt052(s) => ("HKCAZ", s),
        };
        println!(
            "  {job}:{} ({schema}); advertised retention {} days (nominally {start} through {today}).",
            p.version, p.days
        );
        // Formals B.6.3: omitting both dates requests all available entries.
        // The client bounds bytes and continuations; never retry a failed page.
        let pages = client.transactions(&id, None, None, p.format).await?;
        print_entries(entries(p.format, pages)?, start, today);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use finster::{
        client::{
            capabilities::Capabilities,
            statements::turnover::{TurnoverFormat, TurnoverPage, TurnoverReport},
        },
        parse_message,
    };

    use super::{camt, entries, plan};

    #[test]
    fn reassembles_only_booked_swift_bytes_across_pages() {
        let pages = [
            b":60F:C250301EUR0,\r\n:61:250301D5,".as_slice(),
            b"50NTRFREF\r\n:62F:D250301EUR5,50",
        ]
        .into_iter()
        .enumerate()
        .map(|(index, bytes)| TurnoverPage {
            records: vec![TurnoverReport::Swift {
                booked: bytes.to_vec(),
                pending: Some(b":61:250301D9,NTRFREF".to_vec()),
            }],
            more: index == 0,
        })
        .collect();
        let rows = entries(TurnoverFormat::Swift, pages).expect("one complete statement");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].amount, "-5.50 EUR");
    }

    #[test]
    fn selects_longest_permitted_decodable_format_without_probing() {
        for (camt_days, schema, permission, expected) in [
            (90, "02", "HKCAZ", Some(TurnoverFormat::Camt052(camt::V02))),
            (89, "08", "HKCAZ", Some(TurnoverFormat::Swift)),
            (999, "42", "HKCAZ", Some(TurnoverFormat::Swift)),
            (999, "08", "HKFOO", Some(TurnoverFormat::Swift)),
        ] {
            let wire = format!(
                "HIUPA:2:4:4+12345+4+0'\
                 HIUPD:3:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKKAZ:1+{permission}:1'\
                 HICAZS:4:1:4+1+1+1+{camt_days}:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.{schema}'\
                 HIKAZS:5:7:4+1+1+1+90:N:N'\
                 HIPINS:6:1:4+1+1+0+:::::HKCAZ:N:HKKAZ:N'"
            );
            let caps = Capabilities::from_init(
                &parse_message(wire.as_bytes()).expect("synthetic parameters"),
            )
            .expect("capabilities");
            let id = caps.accounts().next().expect("one account").0;
            assert_eq!(
                plan(&caps, id).expect("valid plan").map(|p| p.format),
                expected
            );
        }
    }
}
