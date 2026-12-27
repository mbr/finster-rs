//! Exports booked period reports as original XML or hledger journals.

mod journal;

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

use buchfink_export::camt::{
    self,
    raw::{self, Namespace},
};
use clap::ValueEnum;
use finster::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities, CapabilityError},
        statements::turnover::{TurnoverFormat, TurnoverPage, TurnoverReport},
    },
    field::{Iban, catalog::turnover::ReportAccount},
    segments::hi::Hicazs1,
    transport::https::HttpsTransport,
};

/// Representation of booked account history.
#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Format {
    /// Original camt.052 XML reports.
    Camt,
    /// One journal per account using equity:unclassified (camt.052.001.02 or .08).
    Hledger,
}

/// Selects an advertised account-report namespace for a permitted period order.
fn descriptor(caps: &Capabilities, id: &AccountId, format: Format) -> Result<String, Error> {
    let version = caps.negotiate(id, "HKCAZ", "HICAZS", &[1])?;
    if caps.tan_required("HKCAZ")?.is_none() {
        return Err(Error::Unsupported("no PIN/TAN rule for HKCAZ"));
    }
    let params = caps
        .parameter("HICAZS", version)
        .ok_or(Error::Unsupported("missing HKCAZ parameters"))?
        .decode_as::<Hicazs1>()?;
    let formats = params.0.formats.into_iter();
    match format {
        Format::Camt => formats
            .filter(|s| matches!(s.parse(), Ok(Namespace::Report(_))))
            .max()
            .ok_or(Error::Unsupported("no camt.052 schema advertised")),
        Format::Hledger => formats
            .filter(|s| s.parse::<camt::Version>().is_ok())
            .max()
            .ok_or(Error::Unsupported(
                "hledger export requires camt.052.001.02 or camt.052.001.08",
            )),
    }
}

/// Creates missing directories privately and rejects unsafe destinations.
#[cfg(unix)]
fn prepare(directory: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)?;
    let metadata = fs::symlink_metadata(directory)?;
    if !metadata.is_dir() || metadata.permissions().mode() & 0o022 != 0 {
        return Err(io::Error::other(
            "use a directory not writable by other users",
        ));
    }
    Ok(())
}

/// Refuses export when private creation permissions cannot be enforced.
#[cfg(not(unix))]
fn prepare(_: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "private export requires Unix file permissions",
    ))
}

/// Writes one document without replacing an earlier export or following a link.
fn save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.write(true).create_new(true).open(path)?;
    if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}

/// Keeps booked fields in wire order across records and continuation pages.
fn booked_documents(
    pages: Vec<TurnoverPage<TurnoverReport>>,
    schema: &str,
    mut expected: Option<Iban>,
) -> Result<Vec<Vec<u8>>, Error> {
    let mut fields = Vec::new();
    for record in pages.into_iter().flat_map(|page| page.records) {
        let TurnoverReport::Camt052(report) = record else {
            return Err(Error::Protocol("expected camt.052 turnover"));
        };
        let international = match &report.account {
            ReportAccount::Standard(account) => account.international(),
            ReportAccount::InternationalWithGermanCountry(account) => Some(account),
        };
        if let Some(account) = international
            && *expected.get_or_insert_with(|| account.iban.clone()) != account.iban
        {
            return Err(Error::Protocol("conflicting CAMT account identifiers"));
        }
        fields.extend(report.booked);
    }
    let Ok(namespace @ Namespace::Report(_)) = schema.parse() else {
        return Err(Error::Protocol("invalid CAMT report descriptor"));
    };
    let documents = raw::documents(fields, namespace)
        .map_err(|_| Error::Protocol("invalid booked CAMT XML"))?;
    if let Some(expected) = expected
        && documents
            .iter()
            .flat_map(|doc| &doc.ibans)
            .any(|iban| iban != expected.as_str())
    {
        return Err(Error::Protocol("CAMT XML names a different account"));
    }
    Ok(documents.into_iter().map(|doc| doc.bytes).collect())
}

/// Requests the entire available period, independently for each eligible account.
pub(super) async fn run(
    client: &mut Client<HttpsTransport>,
    directory: &Path,
    format: Format,
) -> Result<(), Box<dyn std::error::Error>> {
    prepare(directory).map_err(|e| format!("export directory {}: {e}", directory.display()))?;
    let caps = client.capabilities().clone();
    let mut eligible = false;
    for (index, (id, details)) in caps.accounts().enumerate() {
        let account = index + 1;
        let schema = match descriptor(&caps, id, format) {
            Ok(s) => s,
            Err(
                e @ (Error::Unsupported(_)
                | Error::NotAllowed { .. }
                | Error::NotSupported { .. }
                | Error::Capability(CapabilityError::MultipleSignatures)),
            ) => {
                eprintln!("Skipping account {account}: HKCAZ unavailable: {e}");
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        eligible = true;
        let pages = super::session::headless::run(client.transactions(
            id,
            None,
            None,
            TurnoverFormat::Camt052(&schema),
        ))
        .await
        .map_err(|e| format!("account {account}: HKCAZ retrieval failed: {e}"))?;
        let docs = booked_documents(pages, &schema, details.iban.clone())
            .map_err(|e| format!("account {account}: {e}"))?;
        let write = |name: String, bytes: &[u8]| {
            let path = directory.join(name);
            save(&path, bytes).map_err(|e| format!("cannot export {}: {e}", path.display()))
        };
        match format {
            Format::Camt => {
                for (i, bytes) in docs.iter().enumerate() {
                    write(format!("account-{account}-report-{}.xml", i + 1), bytes)?;
                }
                println!(
                    "Account {account}: exported {} booked camt.052 reports.",
                    docs.len()
                );
            }
            Format::Hledger => {
                let (bytes, count) =
                    journal::render(docs).map_err(|e| format!("account {account}: {e}"))?;
                write(format!("account-{account}.journal"), &bytes)?;
                println!("Account {account}: exported {count} booked transactions.");
            }
        }
    }
    if !eligible {
        return Err(
            Error::Unsupported("no account eligible for booked camt.052 history (HKCAZ)").into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::{fs, io::ErrorKind, os::unix::fs::PermissionsExt};

    use finster::{
        client::{
            capabilities::Capabilities,
            statements::turnover::{TurnoverPage, TurnoverReport},
        },
        parse_message,
        segments::hi::Hicaz1,
    };

    use super::{Format, booked_documents, descriptor};
    #[cfg(unix)]
    use super::{prepare, save};

    /// Requires account permission and an advertised account-report schema.
    #[test]
    fn negotiates_only_booked_camt_period_orders() {
        let report = buchfink_export::camt::NAMESPACE;
        let newer = report.replace(".08", ".09");
        let older = report.replace(".08", ".02");
        let statement = report.replace(".052.", ".053.");
        for (job, offered, raw, journal) in [
            (
                "HKCAZ",
                vec![report, &newer],
                Some(newer.as_str()),
                Some(report),
            ),
            // ING offers only camt.052.001.02. Prefer .08 when both are available.
            (
                "HKCAZ",
                vec![&older],
                Some(older.as_str()),
                Some(older.as_str()),
            ),
            ("HKCAZ", vec![&older, report], Some(report), Some(report)),
            ("HKCAZ", vec![&newer], Some(newer.as_str()), None),
            ("HKCAN", vec![report], None, None),
            ("HKCAZ", vec![&statement], None, None),
        ] {
            let formats = offered
                .iter()
                .map(|s| s.replace(':', "?:"))
                .collect::<Vec<_>>()
                .join(":");
            let wire = format!(
                "HIUPA:2:4:4+12345+4+0'HIUPD:3:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++{job}:1'HICAZS:4:1:4+1+1+1+90:N:N:{formats}'HIPINS:6:1:4+1+1+0+:::::HKCAZ:N'"
            );
            let caps = Capabilities::from_init(
                &parse_message(wire.as_bytes()).expect("synthetic parameters"),
            )
            .expect("capabilities");
            let id = caps.accounts().next().expect("one account").0;
            assert_eq!(descriptor(&caps, id, Format::Camt).ok().as_deref(), raw);
            assert_eq!(
                descriptor(&caps, id, Format::Hledger).ok().as_deref(),
                journal
            );
        }
    }

    /// Reassembles the booked payload alone when a report spans pages.
    #[test]
    fn ignores_pending_fields_on_every_page() {
        let schema = "urn:iso:std:iso:20022:tech:xsd:camt.052.001.08";
        let report = "<Rpt><Acct><Id><IBAN>IBAN</IBAN></Id></Acct></Rpt>";
        let document = format!(
            "<Document xmlns='{schema}'><BkToCstmrAcctRpt>{report}{report}</BkToCstmrAcctRpt></Document>"
        );
        let pages = |document: &str| {
            document
                .as_bytes()
                .chunks(50)
                .enumerate()
                .map(|(i, part)| {
                    let mut wire = format!(
                        "HICAZ:4:1:3+IBAN:BIC+{}+@{}@",
                        schema.replace(':', "?:"),
                        part.len()
                    )
                    .into_bytes();
                    wire.extend(part);
                    wire.extend(b"+@7@pending'");
                    let report = parse_message(&wire).expect("synthetic response")[0]
                        .decode_as::<Hicaz1>()
                        .expect("CAMT fields")
                        .0;
                    TurnoverPage {
                        records: vec![TurnoverReport::Camt052(report)],
                        more: (i + 1) * 50 < document.len(),
                    }
                })
                .collect()
        };
        assert_eq!(
            booked_documents(pages(&document), schema, None).expect("booked report"),
            [document.as_bytes()]
        );
        let other = document.replace(
            &format!("{report}{report}"),
            &format!("{report}{}", report.replace(">IBAN<", ">OTHER<")),
        );
        assert!(booked_documents(pages(&other), schema, None).is_err());
    }

    /// Creates private exports and preserves an existing destination on collision.
    #[cfg(unix)]
    #[test]
    fn private_creation_never_replaces_files() {
        let directory =
            std::env::temp_dir().join(format!("finster-export-{:032x}", rand::random::<u128>()));
        prepare(&directory).expect("new directory");
        let path = directory.join("account-1-report-1.xml");
        save(&path, b"original").expect("new file");
        assert_eq!(
            fs::metadata(&directory)
                .expect("directory")
                .permissions()
                .mode()
                & 0o077,
            0
        );
        assert_eq!(
            fs::metadata(&path).expect("file").permissions().mode() & 0o077,
            0
        );
        assert_eq!(
            save(&path, b"new").expect_err("existing file").kind(),
            ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(path).expect("unchanged file"), b"original");
        fs::remove_dir_all(directory).expect("remove test directory");
    }
}
