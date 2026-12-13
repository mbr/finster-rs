//! Transfer inventory, cancellation details and instant-payment status inquiries.

use std::time::{Duration, Instant};

use crate::{
    client::{Client, Error, capabilities::AccountId, payments::Pages},
    dialog::request::{ResponseCode, ResponseSegments},
    field::{
        Iban,
        business::sal::International,
        schema::{
            codes::SepaCancellation,
            layouts::{
                AngabenZuEmpfaengerkontenV1, KontoverbindungInternationalV1 as Kti,
                UnterstuetzePaymentStatusReportsV1 as ReportFormats,
                UnterstuetzteSepaPainMessagesV1 as PainFormats,
            },
        },
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

mod deletion;
mod queries;
#[cfg(test)]
mod tests;

/// Identifies the login, account and final page of a completed inventory.
struct Source {
    /// Account in the active login snapshot.
    account: AccountId,
    /// Dialog position after all pages were read.
    message: u32,
}

/// A prepared payment with the original bank-supplied skeleton for deletion.
pub struct PreparedTransfer(hi::Hicvb1, Source);

impl PreparedTransfer {
    /// Returns inventory metadata and the untouched payment skeleton.
    pub fn details(&self) -> &hi::Hicvb1 {
        &self.0
    }
}

/// Scheduled payment inventory metadata returned by the bank.
pub enum ScheduledDetails {
    /// Carries explicit deletion and amendment flags.
    Flags(hi::Hicsb1),
    /// Carries the cancellation procedure and processing status.
    Status(hi::Hicsb2),
}

/// A scheduled payment with the original bank-supplied order for deletion.
pub struct ScheduledTransfer(ScheduledDetails, Source);

impl ScheduledTransfer {
    /// Returns the bank's version-specific inventory information.
    pub fn details(&self) -> &ScheduledDetails {
        &self.0
    }
}

/// A scheduled batch identified by the bank's inventory, not individual transfers.
pub struct ScheduledBatch(hi::Hicmb1, Source);

impl ScheduledBatch {
    /// Returns the order identifier, dates, count and total.
    pub fn details(&self) -> &hi::Hicmb1 {
        &self.0
    }
}

/// Cancellation references and the corresponding unmodified payment files, by page.
pub struct RecallDetails {
    /// Snapshot authorizing the inventory request.
    id: AccountId,
    /// Ordering account used to request the details.
    iban: Iban,
    /// Bank order identifier checked against each page.
    order_id: String,
    /// Checked responses in received order.
    pages: Vec<hi::Hictd1>,
}

impl RecallDetails {
    /// Returns the snapshot-bound account handle.
    pub fn account_id(&self) -> &AccountId {
        &self.id
    }
    /// Returns the ordering account.
    pub fn iban(&self) -> &Iban {
        &self.iban
    }
    /// Returns the batch order identifier.
    pub fn order_id(&self) -> &str {
        &self.order_id
    }
    /// Returns each original file alongside its cancellation references.
    pub fn pages(&self) -> &[hi::Hictd1] {
        &self.pages
    }
}

/// Feedback for a single status inquiry; another inquiry is never automatic.
pub struct InstantStatus<R> {
    /// Bank data if present, with payment files left in their original format.
    pub details: Option<R>,
    /// Correlated feedback, including instructions to inquire again.
    pub feedback: Vec<ResponseCode>,
}

/// Builds the request's account group from the negotiated SEPA identifiers.
fn kti(account: &International) -> Kti {
    Kti {
        iban: Some(account.iban.clone()),
        bic: Some(account.bic.clone()),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    }
}

/// Validates the account echoed by a bank reply.
fn account_matches(account: &Kti, expected: &International) -> Result<(), Error> {
    if account.iban.as_ref() != Some(&expected.iban) || account.bic.as_ref() != Some(&expected.bic)
    {
        return Err(Error::Protocol("payment response account mismatch"));
    }
    Ok(())
}

/// Checks that a returned file uses one of the requested descriptors.
fn check_descriptor(formats: &[String], descriptor: &str) -> Result<(), Error> {
    if !formats.iter().any(|d| d == descriptor) {
        return Err(Error::Protocol("unrequested payment descriptor"));
    }
    Ok(())
}

/// Chooses the payment families the inquiry can receive without altering the descriptor.
fn select_formats(formats: Vec<String>, families: &[&str]) -> Result<Vec<String>, Error> {
    let selected: Vec<_> = formats
        .into_iter()
        .filter(|descriptor| {
            let name = descriptor.rsplit([':', '/']).next().unwrap_or(descriptor);
            let name = name.strip_prefix("sepade.").unwrap_or(name);
            let name = name.strip_suffix(".xsd").unwrap_or(name);
            families.iter().any(|family| {
                name.strip_prefix(family)
                    .and_then(|v| v.split_once('.'))
                    .is_some_and(|(schema, revision)| {
                        schema.len() == 3
                            && revision.len() == 2
                            && schema
                                .bytes()
                                .chain(revision.bytes())
                                .all(|b| b.is_ascii_digit())
                    })
            })
        })
        .collect();
    if selected.is_empty() {
        return Err(Error::Unsupported("no applicable payment descriptor"));
    }
    Ok(selected)
}

/// Checks that a requested instant follow-up respects the advertised minimum delay.
fn check_delay(since: Instant, delay: Duration) -> Result<(), Error> {
    if since.elapsed() < delay {
        return Err(Error::Unsupported(
            "instant status minimum wait not elapsed",
        ));
    }
    Ok(())
}

/// Decodes only the exact reply layout; an unrelated job cannot satisfy an inquiry.
fn rows<R: SegmentPayload>(response: &ResponseSegments) -> Result<Vec<R>, Error> {
    response
        .data
        .iter()
        .map(|s| s.decode_as::<R>().map_err(Error::Decode))
        .collect()
}

/// Checks for an explicit correlated feedback code.
fn has_code(response: &ResponseSegments, code: &str) -> bool {
    response.codes.iter().any(|c| c.message.code() == code)
}

impl<T: Transport> Client<T> {
    /// Binds every row to the point at which the whole inventory was available.
    fn inventory_source(&self, account: AccountId) -> Source {
        Source {
            account,
            message: self.dialog.message_number(),
        }
    }

    /// Resolves an account in the active login snapshot and checks its job permission.
    async fn inventory_account(
        &mut self,
        id: &AccountId,
        job: &'static str,
        parameter: &'static str,
        versions: &[u16],
    ) -> Result<(International, u16), Error> {
        let caps = self.capabilities();
        let version = caps.negotiate(id, job, parameter, versions)?;
        let kti = self.payment_account(id).await?;
        let iban = kti
            .iban
            .ok_or(Error::Protocol("missing SEPA account IBAN"))?;
        let bic = kti.bic.ok_or(Error::Protocol("missing SEPA account BIC"))?;
        Ok((International { iban, bic }, version))
    }

    /// Decodes the selected job's specific parameters.
    fn inventory_parameter<P: SegmentPayload>(&self) -> Result<P, Error> {
        self.capabilities()
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported("missing payment inventory parameters"))?
            .decode_as()
            .map_err(Error::Decode)
    }

    /// Reads an inventory across bounded continuation pages with unchanged request criteria.
    async fn inventory_pages<P: SegmentPayload, R: SegmentPayload>(
        &mut self,
        make: impl Fn(Option<String>) -> P,
        singleton: bool,
        validate: impl Fn(&R) -> Result<(), Error>,
    ) -> Result<Vec<R>, Error> {
        let mut pages = Pages::default();
        let mut result = Vec::new();
        let mut token = None;
        loop {
            let response = self.exchange(make(token)).await?;
            if has_code(&response, "3041") {
                return Err(Error::Unsupported("additional legacy inventory required"));
            }
            if has_code(&response, "3000") || has_code(&response, "3001") {
                return Err(Error::Protocol("partial inventory result"));
            }
            let page = rows::<R>(&response)?;
            if page.is_empty() != has_code(&response, "3010") || singleton && page.len() > 1 {
                return Err(Error::Protocol("invalid inventory page cardinality"));
            }
            for row in &page {
                validate(row)?;
            }
            token = pages.next(&response)?;
            if page.is_empty() && token.is_some() {
                return Err(Error::Protocol("empty inventory with continuation"));
            }
            result.extend(page);
            if token.is_none() {
                return Ok(result);
            }
        }
    }

    /// Selects the operation's descriptors before considering the global defaults.
    fn inventory_formats(
        &self,
        local: Vec<String>,
        families: &[&str],
    ) -> Result<Vec<String>, Error> {
        select_formats(
            if local.is_empty() {
                self.pain_formats()?
            } else {
                local
            },
            families,
        )
    }
}
