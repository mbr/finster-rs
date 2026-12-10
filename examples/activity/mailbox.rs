//! Lists document metadata without requesting delivery or acknowledging receipt.
//!
//! FinTS 3.0 business transactions distinguish the mailbox list (`HKPOF`),
//! financial document list (`HKFDL`) and statement index (`HKKAU`) from
//! delivery. A delivery can affect retrieval status even without a receipt.

use finster::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities, CapabilityError},
        services::documents::DocumentFilter,
    },
    segments::hi::Hipof1,
    transport::https::HttpsTransport,
};

/// Checks bank layouts, user permissions and the presence of a PIN/TAN rule.
fn offered(
    caps: &Capabilities,
    account: Option<&AccountId>,
    job: &str,
    parameter: &str,
    versions: &[u16],
) -> Result<bool, Error> {
    let layouts: Vec<_> = caps.parameters(parameter).map(|p| p.version()).collect();
    if layouts.is_empty() {
        println!("  {job}: not advertised in bank parameters");
        return Ok(false);
    }
    let selection = match account {
        None => caps.negotiate_general(job, parameter, versions),
        Some(id) => caps.negotiate(id, job, parameter, versions),
    };
    match selection {
        Ok(v) => match caps.tan_required(job) {
            Ok(Some(_)) => {
                println!("  {job}:{v}");
                Ok(true)
            }
            Ok(None) | Err(CapabilityError::Unsupported) => {
                println!("  {job}:{v} skipped: no PIN/TAN rule");
                Ok(false)
            }
            Err(e) => Err(e.into()),
        },
        Err(
            e @ (CapabilityError::Forbidden
            | CapabilityError::Unsupported
            | CapabilityError::MultipleSignatures),
        ) => {
            println!("  {job} skipped: {e} (advertised versions: {layouts:?})");
            Ok(false)
        }
        Err(e) => Err(e.into()),
    }
}

/// Recognizes PDF only from the entry's `Formatinformation` v3 (type 4).
fn mailbox_offers_pdf(row: &Hipof1) -> bool {
    row.formatinformation.iter().any(|f| f.formattyp == "4")
}

/// Shows mailbox, financial document and statement index entries when offered.
pub(super) async fn show(client: &mut Client<HttpsTransport>) -> Result<(), Error> {
    println!("Mailbox messages:");
    if offered(client.capabilities(), None, "HKPOF", "HIPOFS", &[1])? {
        let entries = client.list_mailbox_messages(None).await?;
        println!("  {} messages", entries.len());
        for entry in entries {
            let row = entry.details();
            let pdf = if mailbox_offers_pdf(row) {
                ", PDF offered"
            } else {
                ""
            };
            println!(
                "    {:?} {} {:?} (retrieved: {}, receipt: {:?}{pdf})",
                row.dokumentid,
                row.bereitstellungsdatum,
                row.betrefftext,
                row.nachricht_abgerufen,
                row.quittierung
            );
        }
    }

    let accounts: Vec<_> = client
        .capabilities()
        .accounts()
        .map(|(id, row)| (*id, row.account.is_some()))
        .collect();
    if accounts.is_empty() {
        println!("No accounts for document or statement listings.");
    }
    for (index, (id, national)) in accounts.into_iter().enumerate() {
        println!("Account {} documents and statements:", index + 1);
        if offered(client.capabilities(), Some(&id), "HKFDL", "HIFDLS", &[3])? {
            if national {
                let documents = client
                    .list_documents(&id, &DocumentFilter::default())
                    .await?;
                println!("  {} financial documents", documents.len());
                for doc in documents {
                    println!(
                        "    {:?} {:?} (category: {:?}, format: {:?})",
                        doc.id, doc.subject, doc.category, doc.format
                    );
                }
            } else {
                println!("  HKFDL skipped: missing national account identifiers");
            }
        }
        println!("  PDF statement delivery capability (not a list or download):");
        offered(client.capabilities(), Some(&id), "HKEKP", "HIEKPS", &[2, 1])?;
        if offered(
            client.capabilities(),
            Some(&id),
            "HKKAU",
            "HIKAUS",
            &[3, 2, 1],
        )? {
            let statements = client.list_statements(&id).await?;
            println!(
                "  {} statement index entries (format not specified)",
                statements.len()
            );
            for statement in statements {
                println!(
                    "    {:?} (available: {})",
                    statement.selector()?,
                    statement.available()
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use finster::parse_message;

    use super::{Capabilities, Hipof1, mailbox_offers_pdf, offered};

    /// A delivery rule or a newer mailbox layout does not enable listing.
    #[test]
    fn requires_both_listing_layout_and_pin_tan_rule() {
        for (layout, rule, expected) in [
            ("1:4+1+1+1+N:N:001;Letters", "HKPOF", true),
            ("1:4+1+1+1+N:N:001;Letters", "HKKAA", false),
            ("2:4+1+1+1+N:N:N:N:N:001;Letters", "HKPOF", false),
        ] {
            let wire = format!(
                "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'\
                 HIPOFS:4:{layout}'HIPINS:5:1:4+1+1+0+:::::{rule}:N'"
            );
            let segments = parse_message(wire.as_bytes()).expect("init parameters");
            let caps = Capabilities::from_init(&segments).expect("valid declarations");
            assert_eq!(
                offered(&caps, None, "HKPOF", "HIPOFS", &[1]).expect("checked parameters"),
                expected
            );
        }
    }

    /// A suggestive subject or bilateral designation is not the PDF type.
    #[test]
    fn detects_pdf_from_listed_formats_only() {
        for (formats, expected) in [("9:PDF:1", false), ("2:text:1+4:Portable:1", true)] {
            let wire = format!("HIPOF:4:1:3+doc-7++invoice.pdf+20250131+N++0+++++{formats}'");
            let segments = parse_message(wire.as_bytes()).expect("mailbox listing");
            let row: Hipof1 = segments[0].decode_as().expect("message metadata");
            assert_eq!(mailbox_offers_pdf(&row), expected);
        }
    }
}
