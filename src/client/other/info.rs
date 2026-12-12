//! Customer correspondence and the bank's information catalog (FinTS C.8).

use std::collections::HashSet;

use jiff::civil::Date;

use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::{
        NationalAccount,
        schema::layouts::{AdresseV2, InformationenV3, InformationscodesV1, ZeitstempelV1},
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// Describes how a catalog item can be used.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OfferKind {
    /// A heading used to organize the catalog, not an orderable item.
    Heading,
    /// Text provided in the order response.
    Text,
    /// A document delivered separately by post.
    Paper,
}

/// Describes a bank information catalog entry without discarding its metadata.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BankOffer {
    /// Bank-defined code used for ordering.
    pub code: String,
    /// Short display description.
    pub description: String,
    /// Purpose and delivery medium.
    pub kind: OfferKind,
    /// Date of the offered revision.
    pub revision: Option<Date>,
    /// Optional format identifier supplied by the bank.
    pub format: Option<String>,
    /// Additional explanatory lines in bank order.
    pub notes: Vec<String>,
}

impl TryFrom<InformationenV3> for BankOffer {
    type Error = Error;

    fn try_from(value: InformationenV3) -> Result<Self, Error> {
        let kind = match value.informationsart.as_str() {
            "T" => OfferKind::Heading,
            "F" => OfferKind::Text,
            "S" => OfferKind::Paper,
            _ => return Err(Error::Protocol("unknown catalog entry type")),
        };
        Ok(Self {
            code: value.informationscode,
            description: value.beschreibung,
            kind,
            revision: value.version_der_information,
            format: value.format_der_information,
            notes: value.erlaeuterungen,
        })
    }
}

/// Addresses a customer message to an account, department or adviser.
#[derive(Default)]
pub struct MessageOptions {
    /// Account to which the message relates, if any.
    pub account: Option<AccountId>,
    /// Subject line.
    pub subject: Option<String>,
    /// Intended recipient within the bank.
    pub recipient: Option<String>,
}

/// Describes preferences for a consultation, not a confirmed booking.
#[derive(Default)]
pub struct AppointmentPreferences {
    /// Requested date and, optionally, time.
    pub when: Option<ZeitstempelV1>,
    /// Preferred branch.
    pub branch: Option<String>,
    /// Preferred adviser.
    pub adviser: Option<String>,
    /// Phone number for confirmation.
    pub callback: Option<String>,
    /// Catalog code identifying the consultation topic.
    pub information_code: Option<String>,
    /// Free-text topic.
    pub topic: Option<String>,
}

/// Constructs a message only within the bank's advertised text limit.
fn message(
    text: String,
    account: Option<NationalAccount>,
    options: MessageOptions,
    parameters: hi::Hikdms5,
) -> Option<hk::Hkkdm5> {
    let length = text.chars().count() as u64;
    (1..=parameters.parameter_kundenmeldung.maximale_laenge.min(2048))
        .contains(&length)
        .then_some(hk::Hkkdm5 {
            kontoverbindung_auftraggeber: account,
            freitextmeldung: text,
            betreff: options.subject,
            empfaengerangaben: options.recipient,
        })
}

/// Validates scope and decodes the complete negotiated BPD declaration.
fn declaration<P: SegmentPayload>(
    caps: &Capabilities,
    job: &str,
    account: Option<&AccountId>,
) -> Result<P, Error> {
    match account {
        Some(id) => caps.check_account(id, job)?,
        None => caps.check_general(job)?,
    }
    let version = caps.negotiate_bank(P::TYPE, &[P::VERSION])?;
    Ok(caps
        .parameter(P::TYPE, version)
        .ok_or(Error::Unsupported("missing information service parameters"))?
        .decode_as::<P>()?)
}

/// Resolves national identifiers without deriving them from the IBAN.
fn national(caps: &Capabilities, id: &AccountId) -> Result<NationalAccount, Error> {
    caps.account(id)?
        .account
        .clone()
        .ok_or(Error::Unsupported("missing national account identifiers"))
}

/// Identifies an orderable document rather than a topic heading.
fn orderable(offers: &[BankOffer], code: &str) -> Option<OfferKind> {
    let mut matching = offers.iter().filter(|offer| offer.code == code);
    let kind = matching.next()?.kind;
    (kind != OfferKind::Heading && matching.next().is_none()).then_some(kind)
}

/// Requests dispatch of the selected document or delivery of its free text.
fn information_order(code: &str, address: Option<AdresseV2>) -> hk::Hkinf4 {
    hk::Hkinf4 {
        informationscodes: InformationscodesV1 {
            informationscode: vec![code.to_owned()],
        },
        adresse: address,
    }
}

/// Builds the customer's nonbinding consultation request.
fn appointment(account: NationalAccount, preferences: AppointmentPreferences) -> hk::Hktmv3 {
    hk::Hktmv3 {
        kontoverbindung_auftraggeber: account,
        terminwunsch: preferences.when,
        geschaeftsstelle: preferences.branch,
        kundenberater: preferences.adviser,
        telefonnummer_fuer_bestaetigung: preferences.callback,
        informationscode: preferences.information_code,
        thema: preferences.topic,
    }
}

/// Decodes the single offer catalog segment for one page.
fn offer_page(reply: &ResponseSegments) -> Result<Vec<BankOffer>, Error> {
    match reply.data.as_slice() {
        [one] => one
            .decode_as::<hi::Hikia4>()?
            .informationen
            .into_iter()
            .map(BankOffer::try_from)
            .collect(),
        [] if reply.codes.iter().any(|c| c.message.code() == "3010") => Ok(Vec::new()),
        _ => Err(Error::Protocol("expected one bank offer catalog page")),
    }
}

/// Validates the information order response against the selected catalog item.
fn ordered_text(
    reply: &ResponseSegments,
    code: &str,
    electronic: bool,
) -> Result<Option<String>, Error> {
    super::acknowledge(reply)?;
    let mut items = match reply.data.as_slice() {
        [] => Vec::new(),
        [one] => {
            one.decode_as::<hi::Hiinf4>()
                .map_err(Error::Decode)?
                .freitextinformationen
        }
        _ => return Err(Error::Protocol("ambiguous information order response")),
    };
    if items.is_empty() && !electronic {
        return Ok(None);
    }
    if items.len() == 1 && electronic && items[0].informationscode == code {
        return Ok(items.pop().map(|item| item.freitextmeldung));
    }
    Err(Error::Protocol(
        "information reply does not match the ordered document",
    ))
}

impl<T: Transport> Client<T> {
    /// Sends one signed customer message. Success acknowledges receipt only.
    pub fn send_customer_message(
        &mut self,
        text: String,
        options: MessageOptions,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let parameters = declaration::<hi::Hikdms5>(caps, "HKKDM", options.account.as_ref())?;
            let account = options
                .account
                .as_ref()
                .map(|id| national(caps, id))
                .transpose()?;
            let request = message(text, account, options, parameters).ok_or(Error::Unsupported(
                "message exceeds allowed length or is empty",
            ))?;
            let reply = self.exchange(request).await?;
            super::feedback_only(&reply)
        })
    }

    /// Sends one consultation request. Receipt does not confirm the appointment.
    pub fn request_appointment(
        &mut self,
        id: &AccountId,
        preferences: AppointmentPreferences,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            declaration::<hi::Hitmvs3>(caps, "HKTMV", Some(id))?;
            let account = national(caps, id)?;
            super::feedback_only(&self.exchange(appointment(account, preferences)).await?)
        })
    }

    /// Reads the bank's full catalog, following referenced continuation tokens.
    pub fn bank_offers(
        &mut self,
    ) -> Operation<impl Future<Output = Result<Vec<BankOffer>, Error>>> {
        self.steps.clone().run(async move {
            declaration::<hi::Hikias4>(self.capabilities(), "HKKIA", None)?;
            let mut seen = HashSet::new();
            let mut cursor = None;
            let mut offers = Vec::new();
            loop {
                let mut reply = self
                    .exchange(hk::Hkkia4 {
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: cursor,
                    })
                    .await?;
                let page = offer_page(&reply)?;
                if reply.codes.iter().any(|c| c.message.code() == "3010") {
                    if !page.is_empty() || reply.codes.iter().any(|c| c.message.code() == "3040") {
                        return Err(Error::Protocol("inconsistent empty offer catalog"));
                    }
                    reply.codes.retain(|c| c.message.code() != "3010");
                }
                offers.extend(page);
                cursor = super::next_page(&reply, &mut seen)?;
                if cursor.is_none() {
                    return Ok(offers);
                }
            }
        })
    }

    /// Orders one current catalog item, returning free text for electronic items.
    ///
    /// For paper documents, success acknowledges the order, not delivery.
    pub fn bank_information(
        &mut self,
        code: &str,
        address: Option<AdresseV2>,
    ) -> Operation<impl Future<Output = Result<Option<String>, Error>>> {
        self.steps.clone().run(async move {
            declaration::<hi::Hiinfs4>(self.capabilities(), "HKINF", None)?;
            let offers = self.bank_offers().await?;
            let kind = orderable(&offers, code).ok_or(Error::Unsupported(
                "information code is not an orderable catalog item",
            ))?;
            let reply = self.exchange(information_order(code, address)).await?;
            ordered_text(&reply, code, kind == OfferKind::Text)
        })
    }
}

#[cfg(test)]
mod flow;

#[cfg(test)]
mod tests {
    use super::{BankOffer, MessageOptions, OfferKind, message, orderable};
    use crate::{
        parse_message,
        segments::hi::{Hikdms5, Hikia4},
    };

    #[test]
    fn uses_advertised_limit_and_excludes_catalog_headings() {
        let segments =
            parse_message(b"HIKDMS:5:5:3+1+1+1+2'HIKIA:6:4:3+CAT:Catalog:T+PLV:Prices:F'")
                .expect("bank fixtures");
        let parameters = || segments[0].decode_as::<Hikdms5>().expect("text limit");
        assert!(message("Gr".into(), None, MessageOptions::default(), parameters()).is_some());
        assert!(message("abc".into(), None, MessageOptions::default(), parameters()).is_none());
        let offers = segments[1]
            .decode_as::<Hikia4>()
            .expect("catalog")
            .informationen
            .into_iter()
            .map(BankOffer::try_from)
            .collect::<Result<Vec<_>, _>>()
            .expect("catalog types");
        assert_eq!(orderable(&offers, "PLV"), Some(OfferKind::Text));
        assert_eq!(orderable(&offers, "CAT"), None);
        assert_eq!(orderable(&offers, "unknown"), None);
    }
}
