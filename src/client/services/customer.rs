//! Customer master records, address changes, and bank-local time.

use jiff::civil::{Date, Time};

use super::{check_unpaged, records, single_record, status_only};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::ResponseSegments,
    field::{
        CountryCode, NationalAccount,
        schema::layouts::{AdressdatenV1, PersonendatenV2},
    },
    segments::{
        SegmentPayload,
        hi::{Hiadrs1, Hikdd1, Hikdds1, Hiszt1, Hiszts1},
        hk::{Hkadr1, Hkkdd1, Hkszt1},
    },
    transport::Transport,
};

/// The bank's local civil clock and unmodified zone designation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerTime {
    /// Bank-local date.
    pub date: Date,
    /// Bank-local time of day.
    pub time: Time,
    /// FinTS time-zone designation, not necessarily an IANA zone.
    pub zone: String,
}

/// Distinguishes residential, mailing and business addresses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressKind {
    /// Residential address.
    Home,
    /// Address for delivery of mail.
    Mailing,
    /// Place of business.
    Business,
}

/// An address in the customer's master record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustomerAddress {
    /// Purpose of this address.
    pub kind: AddressKind,
    /// Postal code.
    pub postal_code: String,
    /// Town or city.
    pub city: String,
    /// Street name, excluding the house number.
    pub street: Option<String>,
    /// Number on the street.
    pub house_number: Option<String>,
    /// Postal delivery box.
    pub po_box: Option<String>,
    /// Postal country prefix, if supplied.
    pub foreign_postcode: Option<String>,
    /// Country of the address.
    pub country: Option<CountryCode>,
    /// Business telephone number.
    pub work_phone: Option<String>,
    /// Personal telephone number.
    pub home_phone: Option<String>,
    /// Facsimile number.
    pub fax: Option<String>,
    /// Contact email address.
    pub email: Option<String>,
}

impl CustomerAddress {
    /// Constructs an address with its required postal fields only.
    pub fn new(kind: AddressKind, postal_code: impl Into<String>, city: impl Into<String>) -> Self {
        Self {
            kind,
            postal_code: postal_code.into(),
            city: city.into(),
            street: None,
            house_number: None,
            po_box: None,
            foreign_postcode: None,
            country: None,
            work_phone: None,
            home_phone: None,
            fax: None,
            email: None,
        }
    }
}

impl From<CustomerAddress> for AdressdatenV1 {
    fn from(a: CustomerAddress) -> Self {
        Self {
            adresstyp: match a.kind {
                AddressKind::Home => "1",
                AddressKind::Mailing => "2",
                AddressKind::Business => "3",
            }
            .into(),
            strasse: a.street,
            hausnummer: a.house_number,
            postfach: a.po_box,
            plz: a.postal_code,
            ort: a.city,
            auslaendischer_postcode: a.foreign_postcode,
            laenderkennzeichen: a.country,
            telefonnummer_dienstlich: a.work_phone,
            telefonnummer_privat: a.home_phone,
            telefaxnummer: a.fax,
            emailadresse: a.email,
        }
    }
}

impl TryFrom<AdressdatenV1> for CustomerAddress {
    type Error = Error;

    fn try_from(a: AdressdatenV1) -> Result<Self, Error> {
        Ok(Self {
            kind: match a.adresstyp.as_str() {
                "1" => AddressKind::Home,
                "2" => AddressKind::Mailing,
                "3" => AddressKind::Business,
                _ => return Err(Error::Protocol("invalid address kind")),
            },
            street: a.strasse,
            house_number: a.hausnummer,
            po_box: a.postfach,
            postal_code: a.plz,
            city: a.ort,
            foreign_postcode: a.auslaendischer_postcode,
            country: a.laenderkennzeichen,
            work_phone: a.telefonnummer_dienstlich,
            home_phone: a.telefonnummer_privat,
            fax: a.telefaxnummer,
            email: a.emailadresse,
        })
    }
}

/// Identifies the individual or community represented by a master record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustomerRole {
    /// Individual customer.
    Individual,
    /// Spouse of the customer.
    Spouse,
    /// Married couple.
    Couple,
    /// Community of heirs.
    Heirs,
    /// Association of owners.
    Owners,
    /// Other group.
    OtherGroup,
}

/// Personal details supplied by the bank.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Person {
    /// Family name.
    pub surname: String,
    /// Given name.
    pub given_name: Option<String>,
    /// Name at birth.
    pub birth_name: Option<String>,
    /// Date of birth.
    pub birth_date: Option<Date>,
    /// Bank salutation code.
    pub salutation: Option<String>,
    /// Academic or professional title.
    pub title: Option<String>,
    /// Bank marital status code.
    pub marital_status: String,
}

impl From<PersonendatenV2> for Person {
    fn from(p: PersonendatenV2) -> Self {
        Self {
            surname: p.name,
            given_name: p.vorname,
            birth_name: p.geburtsname,
            birth_date: p.geburtsdatum,
            salutation: p.anrede,
            title: p.titel,
            marital_status: p.familienstand,
        }
    }
}

/// One customer master record, preserving all of its associated addresses.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustomerRecord {
    /// Kind of person or community, when identified.
    pub role: Option<CustomerRole>,
    /// Personal details, if disclosed.
    pub person: Option<Person>,
    /// Addresses attached to this record rather than to the account as a whole.
    pub addresses: Vec<CustomerAddress>,
}

impl TryFrom<Hikdd1> for CustomerRecord {
    type Error = Error;
    fn try_from(record: Hikdd1) -> Result<Self, Error> {
        let role = match record.kundenstammdatenart.as_deref() {
            None => None,
            Some(s) => Some(match s {
                "1" => CustomerRole::Individual,
                "2" => CustomerRole::Spouse,
                "3" => CustomerRole::Couple,
                "4" => CustomerRole::Heirs,
                "5" => CustomerRole::Owners,
                "9" => CustomerRole::OtherGroup,
                _ => return Err(Error::Protocol("invalid customer role")),
            }),
        };
        Ok(Self {
            role,
            person: record.personendaten.map(Into::into),
            addresses: record
                .adressdaten
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

/// Interprets an unpaged directory reply without losing person/address grouping.
fn customer_records(reply: &ResponseSegments) -> Result<Vec<CustomerRecord>, Error> {
    check_unpaged(reply)?;
    let rows = records::<Hikdd1>(reply)?;
    let no_entries = reply.codes.iter().any(|c| c.message.code() == "3010");
    if rows.is_empty() != no_entries {
        return Err(Error::Protocol("missing or contradictory customer records"));
    }
    rows.into_iter().map(TryInto::try_into).collect()
}

/// Distinguishes acceptance for processing from a completed address change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressChangeStatus {
    /// Bank accepted the order but did not confirm execution.
    Accepted,
    /// Bank confirmed execution of the change.
    Executed,
}

impl<T: Transport> Client<T> {
    /// Resolves the negotiated account and validates the specific BPD layout.
    fn customer_account<P: SegmentPayload>(
        &self,
        id: &AccountId,
        job: &'static str,
    ) -> Result<NationalAccount, Error> {
        self.ensure_active()?;
        let caps = self.capabilities();
        caps.negotiate(id, job, P::TYPE, &[P::VERSION])?;
        caps.parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported(P::TYPE))?
            .decode_as::<P>()
            .map_err(Error::Decode)?;
        caps.account(id)?
            .account
            .clone()
            .ok_or(Error::Unsupported("missing national account identifiers"))
    }

    /// Reads all authorized customer and spouse records for this account.
    pub fn customer_details(
        &mut self,
        account: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<CustomerRecord>, Error>>> {
        self.steps.clone().run(async move {
            let account = self.customer_account::<Hikdds1>(account, "HKKDD")?;
            customer_records(
                &self
                    .exchange(Hkkdd1 {
                        kontoverbindung_auftraggeber: account,
                    })
                    .await?,
            )
        })
    }

    /// Submits one address change; never resubmits after an ambiguous reply.
    pub fn change_address(
        &mut self,
        account: &AccountId,
        address: CustomerAddress,
    ) -> Operation<impl Future<Output = Result<AddressChangeStatus, Error>>> {
        self.steps.clone().run(async move {
            let account = self.customer_account::<Hiadrs1>(account, "HKADR")?;
            let reply = self
                .exchange(Hkadr1 {
                    kontoverbindung_auftraggeber: account,
                    adressdaten: address.into(),
                })
                .await?;
            status_only(&reply)?;
            if reply.codes.iter().any(|c| c.message.code() == "0020") {
                Ok(AddressChangeStatus::Executed)
            } else if reply.codes.iter().any(|c| c.message.code() == "0010") {
                Ok(AddressChangeStatus::Accepted)
            } else {
                Err(Error::Protocol("unrecognized address change status"))
            }
        })
    }

    /// Reads the bank's full civil timestamp and zone from the current dialog.
    pub fn server_time(&mut self) -> Operation<impl Future<Output = Result<ServerTime, Error>>> {
        self.steps.clone().run(async move {
            self.ensure_active()?;
            let caps = self.capabilities();
            caps.check_general("HKSZT")?;
            caps.negotiate_bank("HISZTS", &[1])?;
            caps.parameter("HISZTS", 1)
                .ok_or(Error::Unsupported("HISZTS"))?
                .decode_as::<Hiszts1>()
                .map_err(Error::Decode)?;
            let reply = self.exchange(Hkszt1 {}).await?;
            check_unpaged(&reply)?;
            let result = single_record::<Hiszt1>(&reply)?;
            Ok(ServerTime {
                date: result.serverzeit.datum,
                time: result
                    .serverzeit
                    .uhrzeit
                    .ok_or(Error::Protocol("missing bank time of day"))?,
                zone: result.zeitzone,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{AddressKind, CustomerRole, customer_records};
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        wire::parse_message,
    };

    #[test]
    fn multiple_addresses_stay_with_their_owner() {
        let mut reply = ResponseSegments::new();
        reply.data =
            parse_message(b"HIKDD:4:1:3+1++1:Weg:4::12345:Ort+2:::99:24680:Stadt'HIKDD:5:1:3+2'")
                .expect("wire");
        let rows = customer_records(&reply).expect("two owners");
        assert_eq!(rows[0].addresses[1].kind, AddressKind::Mailing);
        assert_eq!(rows[0].addresses[1].po_box.as_deref(), Some("99"));
        assert_eq!(rows[1].role, Some(CustomerRole::Spouse));
        assert!(rows[1].addresses.is_empty());
        reply
            .codes
            .push(ResponseCode::new("3040".into(), "partial".into()));
        assert!(customer_records(&reply).is_err());
    }
}
