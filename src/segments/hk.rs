//! Concrete `HK` segment payloads.

/// Binds each verified identifier/version pair to exactly one body type.
macro_rules! business_transactions_hk {
    ($($variant:ident($body:ident) = ($code:literal, $version:literal);)+) => {
        $(
            #[doc = concat!("`", $code, "` segment, version ", $version, ".")]
            #[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
            #[serde(transparent)]
            pub struct $variant(#[doc = "Transaction fields."] pub crate::field::business::transactions::$body);

            impl crate::segments::SegmentPayload for $variant {
                const TYPE: &'static str = $code;
                const VERSION: u16 = $version;
            }
        )+
    };
}

use crate::field::{
    catalog::sepa as catalog_sepa,
    schema::layouts::{self as schema_layouts, FixedField as _},
};

/// Defines inventory selection orders.
macro_rules! media_inventory_order {
    ($request:ident, $version:literal $(, $class:ident)?) => {
        /// Selects TAN media by activation state.
        pub struct $request {
            /// Activation state filter.
            pub selection: crate::field::security::media::Selection,
            $(/// Medium class filter, including `A` for all classes.
            pub $class: char,)?
        }
        impl ::serde::Serialize for $request {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let selection = self.selection.code($version);
                $(let $class = crate::field::security::media::layout::class($version, self.$class).map_err(<S::Error as ::serde::ser::Error>::custom)?;)?
                (selection, $($class,)?).serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $request {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (selection, $($class,)?) = ::serde::Deserialize::deserialize(deserializer)?;
                Ok(Self {
                    selection: crate::field::security::media::Selection::from_code($version, selection).map_err(<D::Error as ::serde::de::Error>::custom)?,
                    $($class: crate::field::security::media::layout::class($version, $class).map_err(<D::Error as ::serde::de::Error>::custom)?,)?
                })
            }
        }
        impl crate::segments::SegmentPayload for $request {
            const TYPE: &'static str = "HKTAB";
            const VERSION: u16 = $version;
        }
    };
}

/// Defines the two registration orders, which differ only by identifier.
macro_rules! mobile_registration {
    ($ty:ident, $id:literal) => {
        /// Registers a new mobile connection.
        #[derive(Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Registration details.
            pub connection: crate::field::security::mobile::order::Connection,
        }
        impl ::serde::Serialize for $ty {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                crate::field::security::mobile::connection_codec::encode(&self.connection, None)
                    .map_err(<S::Error as ::serde::ser::Error>::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let (connection, _) = crate::field::security::mobile::connection_codec::decode(
                    crate::serde::value::Body::deserialize(deserializer)?,
                    false,
                )
                .map_err(<D::Error as ::serde::de::Error>::custom)?;
                Ok(Self { connection })
            }
        }
        impl crate::segments::SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 3;
        }
    };
}

/// Defines the two change orders, which insert the existing connection name.
macro_rules! mobile_change {
    ($ty:ident, $id:literal) => {
        /// Changes an existing mobile connection.
        #[derive(Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Existing connection name.
            pub old: sec::Secret<String>,
            /// Replacement details.
            pub connection: crate::field::security::mobile::order::Connection,
        }
        impl ::serde::Serialize for $ty {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                crate::field::security::mobile::connection_codec::encode(
                    &self.connection,
                    Some(&self.old),
                )
                .map_err(<S::Error as ::serde::ser::Error>::custom)?
                .serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let (connection, old) = crate::field::security::mobile::connection_codec::decode(
                    crate::serde::value::Body::deserialize(deserializer)?,
                    true,
                )
                .map_err(<D::Error as ::serde::de::Error>::custom)?;
                Ok(Self {
                    connection,
                    old: old.ok_or_else(|| {
                        <D::Error as ::serde::de::Error>::custom("missing old name")
                    })?,
                })
            }
        }
        impl crate::segments::SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 3;
        }
    };
}

/// Defines a TAN payload with a fixed identifier, version and group limit.
macro_rules! tan_payload_hk {
    ($name:ident, $id:literal, $v:literal, $details:ty, $groups:literal) => {
        #[doc = concat!("Carries the `", $id, "` version ", $v, " body.")]
        #[derive(Debug)]
        pub struct $name {
            /// Step in the two-step authorization process.
            pub process: crate::field::security::tan::Process,
            /// Step-dependent fields in wire order.
            pub details: $details,
        }

        impl $name {
            /// Checks version-specific process availability and field dependencies.
            fn validate(&self) -> Result<(), &'static str> {
                if <Self as crate::segments::SegmentPayload>::VERSION < 7
                    && self.process == crate::field::security::tan::Process::Status
                {
                    return Err("TAN process");
                }
                self.details.validate(self.process)
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.validate()
                    .map_err(<S::Error as ::serde::ser::Error>::custom)?;
                self.details
                    .body(self.process)
                    .map_err(<S::Error as ::serde::ser::Error>::custom)?
                    .serialize(serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let body = crate::serde::value::Body::deserialize(deserializer)?;
                if body.0.len() > $groups {
                    return Err(<D::Error as ::serde::de::Error>::custom("TAN group count"));
                }
                let process = crate::field::security::tan::value::process(&body)
                    .map_err(<D::Error as ::serde::de::Error>::custom)?;
                let details = <$details>::from_value(&body)
                    .map_err(<D::Error as ::serde::de::Error>::custom)?;
                let result = Self { process, details };
                result
                    .validate()
                    .map_err(<D::Error as ::serde::de::Error>::custom)?;
                Ok(result)
            }
        }

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $v;
        }
    };
}

/// Defines a PIN administration order without body fields.
macro_rules! pin_order {
    ($name:ident, $kind:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        pub struct $name;

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $kind;
            const VERSION: u16 = 1;
        }
    };
}

/// Defines a versioned TAN registration order.
macro_rules! tan_registration_order {
    ($order:ident, $v:ident) => {
        /// Selects and authenticates a TAN medium for activation.
        pub struct $order {
            /// Medium selection and authentication data.
            pub registration: $crate::field::security::pintan::generator::Registration,
        }

        impl ::serde::Serialize for $order {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.registration
                    .to_body($crate::field::security::pintan::generator::Version::$v)
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $order {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let body = $crate::serde::value::Body::deserialize(deserializer)?;
                Ok(Self {
                    registration:
                        $crate::field::security::pintan::generator::Registration::from_body(
                            body,
                            $crate::field::security::pintan::generator::Version::$v,
                        )
                        .map_err(::serde::de::Error::custom)?,
                })
            }
        }

        impl $crate::segments::SegmentPayload for $order {
            const TYPE: &'static str = "HKTAU";
            const VERSION: u16 = $crate::field::security::pintan::generator::Version::$v as u16;
        }
    };
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkadr1,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHkadr1Adressdaten::put", deserialize_with = "schema_layouts::RowHkadr1Adressdaten::required")] adressdaten: schema_layouts::AdressdatenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkaom2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::put", deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::required")] auftraggebername_azv: String,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] kontoverbindung_empfaenger: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_empfaenger: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::put", deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::required")] institutsname_empfaenger_azv: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::put", deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::required")] empfaengername_azv: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] betrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHkaom2Kostentraeger::put", deserialize_with = "schema_layouts::RowHkaom2Kostentraeger::required")] kostentraeger: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::maybe", deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::optional")] verwendungszweck_azv: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkape1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::put", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::required")] kontoauszugsnummer: u64,
    #[serde(serialize_with = "schema_layouts::RowHkape1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkape1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
);

record!(Hkapn1,
    nachrichtentyp: Vec<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkaub6,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dtazvdatensatz: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkaub7,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dtazvdatensatz: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkaub8,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::put", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::required")] dtazvhandbuch: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dtazvdatensatz: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkaub9,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::put", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::required")] dtazvhandbuch: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dtazvdatensatz: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkaup1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] azv_pain_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] azv_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkazk2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
);

/// Function-811 customer security data (`HKAZS:1`).
#[derive(Debug)]
pub struct Hkazs1 {
    /// Profile used by the signing key.
    pub profile: crate::field::security::secoder::Profile,
    /// Identifies the corresponding signature header.
    pub control_reference: sec::Secret<String>,
    /// Signature material supplied by the caller.
    pub signature: crate::field::security::secoder::Signature,
    /// Optional continuation token.
    pub continuation: Option<sec::Secret<String>>,
}

impl crate::segments::SegmentPayload for Hkazs1 {
    const TYPE: &'static str = "HKAZS";
    const VERSION: u16 = 1;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbaz1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    alle_konten: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbbs1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbbs2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbmb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbme1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbme2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbml1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] einreichungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] ausfuehrungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put", deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required")] anzahl_der_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] summe_der_betraege: crate::field::Amount,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbsa1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

catalog_layouts! {
    reference = false;
    Hkbse1, "HKBSE", 1, catalog_sepa::Order;
}

catalog_layouts! {
    reference = false;
    Hkbse2, "HKBSE", 2, catalog_sepa::Order;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbsl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbva1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] epaymentreferenzkonto: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] offline_autorisierungslimit: Option<crate::field::Decimal>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbvb1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] epaymentbenutzername: String,
    #[serde(serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe", deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional")] epaymenttoken: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbvd1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    epaymentvertrag_deregistrieren: Option<bool>,
    epaymentvertrag_sperren: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbve1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    #[serde(serialize_with = "schema_layouts::RowHkbve1EntsperrenStatusAendern::put", deserialize_with = "schema_layouts::RowHkbve1EntsperrenStatusAendern::required")] entsperren_status_aendern: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbvp1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    #[serde(serialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::put", deserialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::required")] epaymentpasswort: String,
    #[serde(serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe", deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional")] epaymenttoken: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbvr1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] epaymentreferenzkonto: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] epaymentbenutzername: String,
    #[serde(serialize_with = "schema_layouts::RowHkbvr1Lieferadresse::put", deserialize_with = "schema_layouts::RowHkbvr1Lieferadresse::required")] lieferadresse: schema_layouts::LieferadresseV1,
    #[serde(serialize_with = "schema_layouts::RowHkbvr1Telefonnummer::maybe", deserialize_with = "schema_layouts::RowHkbvr1Telefonnummer::optional")] telefonnummer: Option<schema_layouts::TelefonnummerV1>,
    #[serde(serialize_with = "schema_layouts::RowHkbvr1Email::put", deserialize_with = "schema_layouts::RowHkbvr1Email::required")] email: schema_layouts::EmailV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] geburtsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::put", deserialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::required")] epaymentpasswort: String,
    #[serde(serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe", deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional")] epaymenttoken: Option<String>,
    epayment_zwei_faktor_authentifizierung_immer_nutzen: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHkbvr1BezeichnungDesTanmediums::maybe", deserialize_with = "schema_layouts::RowHkbvr1BezeichnungDesTanmediums::optional")] bezeichnung_des_tanmediums: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] offline_autorisierungslimit: Option<crate::field::Decimal>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkbvs1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] epaymentanbieter: u64,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] epaymentbenutzername: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcan1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::put", deserialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::required")] unterstuetzte_camtmessages: schema_layouts::UnterstuetzteCamtmessagesV1,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcaz1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::put", deserialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::required")] unterstuetzte_camtmessages: schema_layouts::UnterstuetzteCamtmessagesV1,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkccm1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

catalog_layouts! {
    reference = false;
    Hkccs1, "HKCCS", 1, catalog_sepa::Order;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcda1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcdb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcde1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required")] dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcdl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required")] dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcdn1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::maybe", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::optional")] dauerauftragdetails: Option<schema_layouts::DauerauftragdetailsV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcdu1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required")] dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
    #[serde(serialize_with = "schema_layouts::RowHicda1Aussetzung::put", deserialize_with = "schema_layouts::RowHicda1Aussetzung::required")] aussetzung: schema_layouts::AussetzungV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcmb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcme1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcml1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] einreichungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::maybe", deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::optional")] anzahl_der_auftraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summe_der_betraege: Option<crate::field::Amount>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcmu1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcsa1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcsb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcsb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

catalog_layouts! {
    reference = false;
    Hkcse1, "HKCSE", 1, catalog_sepa::Order;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcsl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcsu1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(Hkcta1,
    auftragsidentifikation: String,
    kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    referenz: Vec<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkctd1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcub1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcum1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcva1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message_skeleton: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcvb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcve1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message_skeleton: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkcvl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message_skeleton: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdbs1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdbs2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdda1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkddb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdde1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put", deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required")] sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkddl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put", deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required")] sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkddn1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::maybe", deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::optional")] sepadauereinzellastschriftdetails: Option<schema_layouts::SepadauereinzellastschriftdetailsV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkddu1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put", deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required")] sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
    #[serde(serialize_with = "schema_layouts::RowHicda1Aussetzung::put", deserialize_with = "schema_layouts::RowHicda1Aussetzung::required")] aussetzung: schema_layouts::AussetzungV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdmb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdmc1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdme1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdme2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    einzelbuchung_gewuenscht: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdml1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] einreichungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] ausfuehrungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put", deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required")] anzahl_der_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] summe_der_betraege: crate::field::Amount,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdsa1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdsb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international_kunde: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

catalog_layouts! {
    reference = false;
    Hkdsc1, "HKDSC", 1, catalog_sepa::Order;
}

catalog_layouts! {
    reference = false;
    Hkdse1, "HKDSE", 1, catalog_sepa::Order;
}

catalog_layouts! {
    reference = false;
    Hkdse2, "HKDSE", 2, catalog_sepa::Order;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdsl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdsw1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_kunde: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] buchungszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Betrag::maybe", deserialize_with = "schema_layouts::RowHidsb1Betrag::optional")] betrag: Option<schema_layouts::PositiverBetragV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_zahlungsempfaenger: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] name_zahlungsempfaenger: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] code_zur_identifizierung_des_geschaefts: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] endezuendeidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] mandatsreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] glaeubigerid: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkdsw1Rueckgabegrund::maybe", deserialize_with = "schema_layouts::RowHkdsw1Rueckgabegrund::optional")] rueckgabegrund: Option<crate::field::schema::codes::DirectDebitReturnReason>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::maybe", deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::optional")] verwendungszweck_sepa: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkdvk2,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::maybe", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::optional")] fremdwaehrung: Option<crate::field::CurrencyCode>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required")] abrechnungswaehrung: crate::field::CurrencyCode,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkeca1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::put", deserialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::required")] unterstuetzte_camtmessages: schema_layouts::UnterstuetzteCamtmessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkeka3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional")] kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkeka4,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional")] kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkeka5,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional")] kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkeka6,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional")] kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dokumentenid: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkekb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkekp1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkekp2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

/// End the named dialog (`HKEND:1`).
#[derive(Clone, Eq, PartialEq)]
pub struct Hkend1 {
    /// Identifier of the dialog to close.
    pub id: String,
}

redacted_debug!(Hkend1);

impl crate::field::administration::NumberedPayload for Hkend1 {}

impl crate::segments::SegmentPayload for Hkend1 {
    const TYPE: &'static str = "HKEND";
    const VERSION: u16 = 1;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkeue2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::put", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::required")] dtazvhandbuch: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dtazvdatensatz: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfda3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] dokumentid: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfdb3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] dokumentid: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfdl3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] dokumentenart: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifda3Formatinformation::maybe", deserialize_with = "schema_layouts::RowHifda3Formatinformation::optional")] formatinformation: Option<schema_layouts::FormatinformationV2>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfds3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHifda3Formatinformation::put", deserialize_with = "schema_layouts::RowHifda3Formatinformation::required")] formatinformation: schema_layouts::FormatinformationV2,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dokument: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfga4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] anlagekonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] anlagebetrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put", deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required")] festgeldkondition: schema_layouts::FestgeldkonditionV3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] belastungskonto: Option<crate::field::NationalAccount>,
    eigene_rechnung: bool,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::maybe", deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::optional")] wiederanlagekennzeichen: Option<crate::field::schema::codes::MaturityInstruction>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kontoauszugskennzeichen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] ausbuchungskonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] zinsgutschriftkonto: Option<crate::field::NationalAccount>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfgb4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] anlagekonto: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfgk3,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required")] waehrung_der_konditionen: crate::field::CurrencyCode,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfgn4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] anlagekonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] anlagebetrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put", deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required")] festgeldkondition: schema_layouts::FestgeldkonditionV3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] belastungskonto: crate::field::NationalAccount,
    eigene_rechnung: bool,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put", deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required")] wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kontoauszugskennzeichen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] ausbuchungskonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::put", deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::required")] version_der_konditionen: schema_layouts::VersionDerKonditionenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfgp4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] anlagekonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] anlagebetrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put", deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required")] festgeldkondition: schema_layouts::FestgeldkonditionV3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] belastungskonto: crate::field::NationalAccount,
    eigene_rechnung: bool,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put", deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required")] wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kontoauszugskennzeichen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] ausbuchungskonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::maybe", deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::optional")] version_der_konditionen: Option<schema_layouts::VersionDerKonditionenV1>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Prolongation::put", deserialize_with = "schema_layouts::RowHifgb4Prolongation::required")] prolongation: schema_layouts::ProlongationV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfgw4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] anlagekonto: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] anlagebetrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put", deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required")] festgeldkondition: schema_layouts::FestgeldkonditionV3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] belastungskonto: crate::field::NationalAccount,
    eigene_rechnung: bool,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put", deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required")] wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kontoauszugskennzeichen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] ausbuchungskonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::maybe", deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::optional")] version_der_konditionen: Option<schema_layouts::VersionDerKonditionenV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfpb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    alle_konten: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfpb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    alle_konten: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hkfpo2,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    festpreisangebotsnummer: Option<String>,
    verrechnungskonto: Option<crate::field::NationalAccount>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(Hkfpo3,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    festpreisangebotsnummer: Option<String>,
    verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    priipsidentifikation: Option<String>,
    link_kid_wai: Option<String>,
    versionsnummer_link_kid_wai: Option<String>,
    maximale_anzahl_eintraege: Option<u64>,
    aufsetzpunkt: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfpw4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] anlagekonto: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] anlagebetrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put", deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required")] festgeldkondition: schema_layouts::FestgeldkonditionV3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] belastungskonto: crate::field::NationalAccount,
    eigene_rechnung: bool,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put", deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required")] wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kontoauszugskennzeichen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] ausbuchungskonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::maybe", deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::optional")] version_der_konditionen: Option<schema_layouts::VersionDerKonditionenV1>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Prolongation::put", deserialize_with = "schema_layouts::RowHifgb4Prolongation::required")] prolongation: schema_layouts::ProlongationV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfra1,
    #[serde(serialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::maybe", deserialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::optional")] kreditinstitutskennung: Option<crate::field::BankId>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] gueltig_ab: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] freistellungsbetrag: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::put", deserialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::required")] familienstand_freistellungsauftrag: String,
    einverstaendnis_des_partners: Option<bool>,
);

record!(Hkfrd2,
    kreditinstitutskennung: Option<crate::field::BankId>,
    konto_depotnummer: Option<String>,
    jahr_der_gueltigkeit: Vec<u64>,
);

record!(Hkfrd3,
    kreditinstitutskennung: Option<crate::field::BankId>,
    konto_depotnummer: Option<String>,
    jahr_der_gueltigkeit: Vec<u64>,
);

/// Names the institution, account and years whose exemption data are sought.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct Hkfrd4 {
    /// Bank selected by national identifier.
    pub bank: Option<crate::field::BankId>,
    /// Institution selector from the bank parameters.
    pub institution: Option<u8>,
    /// Whether to query all institutions in the bank's list.
    pub all_institutions: Option<bool>,
    /// Account or custody-account identifier (leading zeros are significant).
    pub account: Option<String>,
    /// Maximum number of entries to return.
    pub max_entries: Option<u16>,
    /// Positional validity-year slots; omitting every year requests all years.
    pub years: [Option<u16>; 9],
    /// Opaque continuation supplied by the bank.
    pub continuation: Option<String>,
}

redacted_debug!(Hkfrd4, all_institutions, max_entries, years);

impl crate::segments::SegmentPayload for Hkfrd4 {
    const TYPE: &'static str = "HKFRD";
    const VERSION: u16 = 4;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfrl1,
    #[serde(serialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::put", deserialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::required")] kreditinstitutskennung: crate::field::BankId,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] gueltig_ab: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] freistellungsbetrag: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] einreichungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::put", deserialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::required")] familienstand_freistellungsauftrag: String,
    einverstaendnis_des_partners: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkfrn1,
    #[serde(serialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::put", deserialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::required")] kreditinstitutskennung: crate::field::BankId,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_ab: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] freistellungsbetrag: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] einreichungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::put", deserialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::required")] familienstand_freistellungsauftrag: String,
    einverstaendnis_des_partners: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkgam4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] kontoverbindung_auftraggeber: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Bemerkungen::put", deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::required")] freitextmeldung: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] betreff: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkgam4Adresse::maybe", deserialize_with = "schema_layouts::RowHkgam4Adresse::optional")] adresse: Option<schema_layouts::AdresseV2>,
);

/// Reports a reader and the customer's explicit procedure confirmation.
#[derive(Debug)]
pub enum Hkhsi1 {
    /// Reports an HHD, optionally identified to the bank.
    Generator {
        /// Identifies the reader to the bank.
        reader_id: Option<sec::Secret<String>>,
        /// Records the customer's explicit procedure confirmation.
        confirmation: Option<bool>,
    },
    /// Reports a Secoder without disclosing its shared secret reader ID.
    Secoder {
        /// Records the customer's explicit procedure confirmation.
        confirmation: Option<bool>,
    },
}

/// Customer identification (`HKIDN:2`).
#[derive(Clone, Eq, PartialEq)]
pub struct Hkidn2 {
    /// Requested institution.
    pub bank: crate::field::BankId,
    /// Customer role identifier.
    pub customer: String,
    /// Customer system identifier.
    pub system: String,
    /// Whether a system ID is required.
    pub system_required: bool,
}

redacted_debug!(Hkidn2, bank, system_required);

impl crate::field::administration::NumberedPayload for Hkidn2 {}

impl crate::segments::SegmentPayload for Hkidn2 {
    const TYPE: &'static str = "HKIDN";
    const VERSION: u16 = 2;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkinf4,
    #[serde(serialize_with = "schema_layouts::RowHkinf4Informationscodes::put", deserialize_with = "schema_layouts::RowHkinf4Informationscodes::required")] informationscodes: schema_layouts::InformationscodesV1,
    #[serde(serialize_with = "schema_layouts::RowHkgam4Adresse::maybe", deserialize_with = "schema_layouts::RowHkgam4Adresse::optional")] adresse: Option<schema_layouts::AdresseV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkipe1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkipe2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    umwandlung_nach_sepaueberweisung_zulaessig: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkipm1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkipm2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    umwandlung_nach_sepaueberweisung_zulaessig: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkips1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

catalog_layouts! {
    reference = false;
    Hkipz1, "HKIPZ", 1, catalog_sepa::Order;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkipz2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    umwandlung_nach_sepaueberweisung_zulaessig: Option<bool>,
);

/// Requests the institute key.
#[derive(Clone, Debug)]
pub struct Hkisa3 {
    /// Key targeted by the operation.
    pub name: crate::field::security::hbci::KeyName,
    /// RAH profile version.
    pub profile: u16,
    /// Optional certificate for the named key.
    pub certificate: Option<crate::field::security::hbci::Certificate>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkiss1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkiss1UnterstuetzePaymentStatusReports::put", deserialize_with = "schema_layouts::RowHkiss1UnterstuetzePaymentStatusReports::required")] unterstuetze_payment_status_reports: schema_layouts::UnterstuetzePaymentStatusReportsV1,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkaa1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dokumentid: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHikaa1Formattyp::maybe", deserialize_with = "schema_layouts::RowHikaa1Formattyp::optional")] formattyp: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] alle_dokumente: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkaa2,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dokumentid: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional")] formattyp: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] alle_dokumente: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkan6,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

business_transactions_hk! {
    Hkkan7(Inquiry) = ("HKKAN", 7);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkas2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] kartenart: u64,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::put", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required")] kartennummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kartenfolgenummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] name_karteninhaber: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_bis: Option<jiff::civil::Date>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkau1,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkau2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkau3,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

/// HBCI 2.2 VII.2.1.1 uses the same national period selector as [`Hkkaz6`].
#[derive(::serde::Deserialize, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hkkaz5(#[doc = "National account, period and paging options."] pub Hkkaz6);

impl crate::segments::SegmentPayload for Hkkaz5 {
    const TYPE: &'static str = "HKKAZ";
    const VERSION: u16 = 5;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkaz6,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

business_transactions_hk! {
    Hkkaz7(PeriodInquiry) = ("HKKAZ", 7);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkdd1,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkdm5,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] kontoverbindung_auftraggeber: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Bemerkungen::put", deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::required")] freitextmeldung: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] betreff: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] empfaengerangaben: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkia4,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkkif2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

business_transactions_hk! {
    Hkkif3(Inquiry) = ("HKKIF", 3);
}

business_transactions_hk! {
    Hkkif4(Inquiry) = ("HKKIF", 4);
}

business_transactions_hk! {
    Hkkif5(Inquiry) = ("HKKIF", 5);
}

business_transactions_hk! {
    Hkkif6(Inquiry) = ("HKKIF", 6);
}

business_transactions_hk! {
    Hkkif7(Inquiry) = ("HKKIF", 7);
}

/// Request access details (`HKKOM:4`).
#[derive(Clone, Eq, PartialEq)]
pub struct Hkkom4 {
    /// Inclusive lower institution bound.
    pub from: Option<crate::field::BankId>,
    /// Inclusive upper institution bound.
    pub to: Option<crate::field::BankId>,
    /// Maximum entries in the reply.
    pub limit: Option<u16>,
    /// Continuation value returned by the bank.
    pub continuation: Option<String>,
}

redacted_debug!(Hkkom4, from, to, limit);

impl crate::field::administration::NumberedPayload for Hkkom4 {}

impl crate::segments::SegmentPayload for Hkkom4 {
    const TYPE: &'static str = "HKKOM";
    const VERSION: u16 = 4;
}

/// Signals that the client is still active.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
pub struct Hklif1;

impl crate::field::administration::NumberedPayload for Hklif1 {}

impl crate::segments::SegmentPayload for Hklif1 {
    const TYPE: &'static str = "HKLIF";
    const VERSION: u16 = 1;
}

legacy_mobile_change!(Hkmta1, "HKMTA", 1, Options1);

legacy_mobile_change!(Hkmta2, "HKMTA", 2, Options2);

mobile_change!(Hkmta3, "HKMTA");

legacy_mobile_change!(Hkmtb1, "HKMTB", 1, Options1);

legacy_mobile_change!(Hkmtb2, "HKMTB", 2, Options2);

mobile_change!(Hkmtb3, "HKMTB");

legacy_mobile_activate!(
    Hkmtf1,
    1,
    "crate::field::security::legacy_mobile::representation::Field::<8>"
);

legacy_mobile_activate!(
    Hkmtf2,
    2,
    "crate::field::security::legacy_mobile::representation::Field::<64>"
);

/// Activates a registered medium.
#[derive(Debug, Eq, PartialEq)]
pub struct Hkmtf3 {
    /// Class of medium to activate.
    pub class: crate::field::security::mobile::order::Class,
    /// Registered medium name.
    pub name: sec::Secret<String>,
    /// Activation code supplied by the bank.
    pub code: sec::Secret<String>,
}

impl crate::segments::SegmentPayload for Hkmtf3 {
    const TYPE: &'static str = "HKMTF";
    const VERSION: u16 = 3;
}

legacy_mobile_register!(Hkmtr1, "HKMTR", 1, Options1);

legacy_mobile_register!(Hkmtr2, "HKMTR", 2, Options2);

mobile_registration!(Hkmtr3, "HKMTR");

legacy_mobile_register!(Hkmts1, "HKMTS", 1, Options1);

legacy_mobile_register!(Hkmts2, "HKMTS", 2, Options2);

mobile_registration!(Hkmts3, "HKMTS");

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hknea2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] depot: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHknea2FilterNeuemissionen::maybe", deserialize_with = "schema_layouts::RowHknea2FilterNeuemissionen::optional")] filter_neuemissionen: Option<schema_layouts::FilterNeuemissionenV1>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hknez2,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    beguenstigter: Option<schema_layouts::AdresseV2>,
    geburtsdatum_beguenstigter: Option<jiff::civil::Date>,
    verrechnungskonto: Option<crate::field::NationalAccount>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(Hknez3,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    beguenstigter: Option<schema_layouts::AdresseV2>,
    geburtsdatum_beguenstigter: Option<jiff::civil::Date>,
    verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    priipsidentifikation: Option<String>,
    link_kid_wai: Option<String>,
    versionsnummer_link_kid_wai: Option<String>,
    maximale_anzahl_eintraege: Option<u64>,
    aufsetzpunkt: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkoan2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkoan3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    nur_selbst_erteilte_auftraege: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkoan4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    nur_selbst_erteilte_auftraege: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

/// Carries a replacement PIN for a PIN change order.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpae1 {
    /// New PIN, if supplied in the order.
    #[serde(with = "crate::field::security::pintan::replacement_pin")]
    pub pin: Option<sec::Secret<String>>,
}

impl crate::segments::SegmentPayload for Hkpae1 {
    const TYPE: &'static str = "HKPAE";
    const VERSION: u16 = 1;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpba1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpcr1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] tpp_name: String,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] eidasregistrierung: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] piispkartennummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] piispkartenproduktbezeichnung: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpcr2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHkpcr2TppName::put", deserialize_with = "schema_layouts::RowHkpcr2TppName::required")] tpp_name: String,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] eidasregistrierung: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] piispkartennummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] piispkartenproduktbezeichnung: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpka1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    zugang_ueber_drittdienstleister_moeglich: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::optional")] anzahl_tage_ohne_sca: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlUnbedienterAbrufeProTag::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlUnbedienterAbrufeProTag::optional")] anzahl_unbedienter_abrufe_pro_tag: Option<u64>,
    whitelist_verwenden: Option<bool>,
    zahlung_an_sich_selbst: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::maybe", deserialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::optional")] maximaler_kleinbetrag: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::optional")] summe_kleinbetragszahlungen_in_folge: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::optional")] anzahl_kleinbetragszahlungen_in_folge: Option<u64>,
    tra_verwenden: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1MaximalerBetragGemaessTra::maybe", deserialize_with = "schema_layouts::RowHipkb1MaximalerBetragGemaessTra::optional")] maximaler_betrag_gemaess_tra: Option<u64>,
    sca_ausnahmen_verwenden: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpka2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    scaausnahmen_verwenden_fuer_kontozugriff: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::optional")] anzahl_tage_ohne_sca: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHkpka2StatusWhitelistZahlungsempfaengerkonten::maybe", deserialize_with = "schema_layouts::RowHkpka2StatusWhitelistZahlungsempfaengerkonten::optional")] status_whitelist_zahlungsempfaengerkonten: Option<String>,
    zahlung_an_sich_selbst: Option<bool>,
    scaausnahmen_verwenden_fuer_kleinbetragszahlungen: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::maybe", deserialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::optional")] maximaler_kleinbetrag: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::optional")] summe_kleinbetragszahlungen_in_folge: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::optional")] anzahl_kleinbetragszahlungen_in_folge: Option<u64>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpkb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpkb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
);

record!(Hkpks1,
    sachgebietsindex: Option<u64>,
    dokumentid: Option<String>,
    betrefftext: String,
    konversation: schema_layouts::KonversationV1,
    kontaktartindex: Vec<u64>,
    dateiname: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpna1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hkpnl1,
    dokumentid: Vec<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpof1,
    #[serde(serialize_with = "schema_layouts::RowHkpof1Nachrichtentyp::maybe", deserialize_with = "schema_layouts::RowHkpof1Nachrichtentyp::optional")] nachrichtentyp: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkppb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkppd1,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] mobilfunkprovider: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] mobilfunknummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] ladebetrag_prepaid: crate::field::Amount,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkppd2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] mobilfunkprovider: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] mobilfunknummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] ladebetrag_prepaid: crate::field::Amount,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkppe1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] mobilfunkprovider: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] mobilfunknummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] ladebetrag_prepaid: crate::field::Amount,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required")] dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkppl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ausfuehrungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
);

/// Requests a page of registered products.
#[derive(Clone, Default, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkprb1 {
    /// Maximum entries, only if the bank permits this request parameter.
    #[serde(with = "crate::field::extensions::fields::PageSize")]
    pub max_entries: Option<u16>,
    /// Continuation point previously returned by the bank.
    #[serde(with = "crate::field::extensions::fields::OptionalText::<35>")]
    pub continuation: Option<String>,
}

redacted_debug!(Hkprb1, max_entries);

/// Requests removal of a named installation.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkprl1 {
    /// Name of the registered customer system to remove.
    #[serde(with = "crate::field::extensions::fields::Bounded::<32>")]
    pub system_name: String,
}

/// Requests status entries within optional date and pagination limits.
#[derive(Clone, Default, Eq, PartialEq, ::serde::Deserialize)]
#[serde(try_from = "crate::field::administration::status::body::Request")]
pub struct Hkpro4 {
    /// Inclusive first date.
    pub from: Option<jiff::civil::Date>,
    /// Inclusive last date.
    pub until: Option<jiff::civil::Date>,
    /// Maximum entries requested.
    pub max_entries: Option<u16>,
    /// Opaque continuation token returned by the bank.
    pub continuation: Option<String>,
}

redacted_debug!(Hkpro4, from, until, max_entries);

impl crate::field::administration::NumberedPayload for Hkpro4 {}

impl crate::segments::SegmentPayload for Hkpro4 {
    const TYPE: &'static str = "HKPRO";
    const VERSION: u16 = 4;
}

pin_order!(Hkpsa1, "HKPSA", "Requests removal of a PIN block.");

pin_order!(Hkpsp1, "HKPSP", "Requests a PIN block.");

/// Replaces a product's registrations or requests deregistration.
#[derive(Clone, Debug)]
pub struct Hkpua1 {
    /// Existing push token.
    pub token: ::sec::Secret<String>,
    /// Updated product name.
    pub name: Option<String>,
    /// Updated version.
    pub version: Option<String>,
    /// Updated manufacturer.
    pub manufacturer: Option<String>,
    /// Installation to update.
    pub system_name: String,
    /// Complete replacement list; empty deregisters this installation.
    pub services: Vec<String>,
}

/// Requests registration of an installation for one or more services.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkpur1 {
    /// Product to register.
    pub product: crate::field::extensions::push::Product,
    /// Requested service codes.
    pub services: Vec<String>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpvb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    alle_konten: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpvb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    alle_konten: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipvb1Tpprolle::maybe", deserialize_with = "schema_layouts::RowHipvb1Tpprolle::optional")] tpprolle: Option<crate::field::schema::codes::ThirdPartyRole>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpvl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] tpp_name: String,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] eidasregistrierung: String,
    #[serde(serialize_with = "schema_layouts::RowHipvb1Tpprolle::put", deserialize_with = "schema_layouts::RowHipvb1Tpprolle::required")] tpprolle: crate::field::schema::codes::ThirdPartyRole,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] technische_kennung: Option<String>,
    nur_abonnement_widerrufen: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpvl2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHkpcr2TppName::put", deserialize_with = "schema_layouts::RowHkpcr2TppName::required")] tpp_name: String,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] eidasregistrierung: String,
    #[serde(serialize_with = "schema_layouts::RowHipvb1Tpprolle::put", deserialize_with = "schema_layouts::RowHipvb1Tpprolle::required")] tpprolle: crate::field::schema::codes::ThirdPartyRole,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] technische_kennung: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkpvl2InformationAisp::maybe", deserialize_with = "schema_layouts::RowHkpvl2InformationAisp::optional")] information_aisp: Option<schema_layouts::InformationAispV1>,
    #[serde(serialize_with = "schema_layouts::RowHkpvl2InformationPiisp::maybe", deserialize_with = "schema_layouts::RowHkpvl2InformationPiisp::optional")] information_piisp: Option<schema_layouts::InformationPiispV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwa1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] technische_kennung: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] name_whitelisteintrag: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] sepaname_beguenstigter: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_beguenstigter: Option<schema_layouts::KontoverbindungInternationalV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwa2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] technische_kennung: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] name_whitelisteintrag: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] sepaname_beguenstigter: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_beguenstigter: Option<schema_layouts::KontoverbindungInternationalV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwe1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] name_whitelisteintrag: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] sepaname_beguenstigter: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international_beguenstigter: schema_layouts::KontoverbindungInternationalV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwe2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] name_whitelisteintrag: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] sepaname_beguenstigter: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international_beguenstigter: schema_layouts::KontoverbindungInternationalV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkpwl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_auftraggeber: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] technische_kennung: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] name_whitelisteintrag: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] sepaname_beguenstigter: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_beguenstigter: Option<schema_layouts::KontoverbindungInternationalV1>,
    alle_eintraege: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkqtg1,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

/// Announces a replacement customer key.
#[derive(Clone, Debug)]
pub struct Hksak3 {
    /// Key targeted by the operation.
    pub name: crate::field::security::hbci::KeyName,
    /// RAH profile version.
    pub profile: u16,
    /// RSA public key.
    pub key: crate::field::security::hbci::PublicKey,
    /// Optional certificate for the named key.
    pub certificate: Option<crate::field::security::hbci::Certificate>,
}

/// Requests balance information for the given account or all accounts.
#[derive(Clone, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hksal6 {
    /// Identifiers of the customer account.
    #[serde(with = "crate::field::business::sal::payload::account")]
    pub account: crate::field::NationalAccount,
    /// Requests balances for all accounts.
    pub all_accounts: bool,
    /// Maximum entries per reply.
    #[serde(with = "crate::field::business::sal::payload::limit")]
    pub max_entries: Option<u16>,
    /// Bank's continuation token.
    #[serde(with = "crate::field::business::sal::payload::token")]
    pub continuation: Option<String>,
}

redacted_debug!(Hksal6, all_accounts, max_entries);

impl crate::segments::SegmentPayload for Hksal6 {
    const TYPE: &'static str = "HKSAL";
    const VERSION: u16 = 6;
}

/// Requests balance information for the given account or all accounts.
#[derive(Clone, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hksal7 {
    /// Identifiers of the customer account.
    #[serde(with = "crate::field::business::sal::payload::account")]
    pub account: crate::field::business::sal::Account,
    /// Requests balances for all accounts.
    pub all_accounts: bool,
    /// Maximum entries per reply.
    #[serde(with = "crate::field::business::sal::payload::limit")]
    pub max_entries: Option<u16>,
    /// Bank's continuation token.
    #[serde(with = "crate::field::business::sal::payload::token")]
    pub continuation: Option<String>,
}

redacted_debug!(Hksal7, all_accounts, max_entries);

impl crate::segments::SegmentPayload for Hksal7 {
    const TYPE: &'static str = "HKSAL";
    const VERSION: u16 = 7;
}

/// Requests balance information for the given account or all accounts.
#[derive(Clone, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hksal8 {
    /// Identifiers of the customer account.
    #[serde(with = "crate::field::business::sal::payload::account")]
    pub account: crate::field::business::sal::Account,
    /// Requests balances for all accounts.
    pub all_accounts: bool,
    /// Maximum entries per reply.
    #[serde(with = "crate::field::business::sal::payload::limit")]
    pub max_entries: Option<u16>,
    /// Bank's continuation token.
    #[serde(with = "crate::field::business::sal::payload::token")]
    pub continuation: Option<String>,
}

redacted_debug!(Hksal8, all_accounts, max_entries);

impl crate::segments::SegmentPayload for Hksal8 {
    const TYPE: &'static str = "HKSAL";
    const VERSION: u16 = 8;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkscc1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] summenfeld: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
);

record!(Hkspa1,
    kontoverbindung: Vec<crate::field::NationalAccount>,
);

record!(Hkspa2,
    kontoverbindung: Vec<crate::field::NationalAccount>,
    maximale_anzahl_eintraege: Option<u64>,
    aufsetzpunkt: Option<String>,
);

record!(Hkspa3,
    kontoverbindung: Vec<crate::field::NationalAccount>,
    maximale_anzahl_eintraege: Option<u64>,
    aufsetzpunkt: Option<String>,
);

record!(Hksrb2,
    kontoverbindung_auftraggeber: crate::field::NationalAccount,
    produktart_sorten_reiseschecks: String,
    konditionenversion: Option<String>,
    auslieferungsart: Option<String>,
    abweichende_lieferadresse: Option<schema_layouts::AdresseV2>,
    abweichende_geschaeftsstelle: Option<String>,
    gewuenschtes_ausfuehrungsdatum: Option<jiff::civil::Date>,
    bestellung: Vec<schema_layouts::BestellungV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hksrk2,
    #[serde(serialize_with = "schema_layouts::RowHkaom2Kostentraeger::put", deserialize_with = "schema_layouts::RowHkaom2Kostentraeger::required")] produktart_sorten_reiseschecks: String,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::maybe", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::optional")] fremdwaehrung: Option<crate::field::CurrencyCode>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required")] abrechnungswaehrung: crate::field::CurrencyCode,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

/// Revokes the customer signing key.
#[derive(Clone, Debug)]
pub struct Hkssp3 {
    /// Key targeted by the operation.
    pub name: crate::field::security::hbci::KeyName,
    /// RAH profile version.
    pub profile: u16,
    /// Reason code.
    pub reason: u16,
    /// Effective revocation timestamp.
    pub effective: Option<crate::field::security::hbci::RevocationTime>,
    /// Optional certificate for the named key.
    pub certificate: Option<crate::field::security::hbci::Certificate>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkssr1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] von_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bis_datum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put", deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required")] unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

/// Synchronization request (`HKSYN:3`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hksyn3 {
    /// Requested synchronization mode (0 through 2).
    #[serde(with = "crate::field::administration::misc::sync_mode")]
    pub mode: u16,
}

impl crate::field::administration::NumberedPayload for Hksyn3 {}

impl crate::segments::SegmentPayload for Hksyn3 {
    const TYPE: &'static str = "HKSYN";
    const VERSION: u16 = 3;
}

record!(
    #[derive(::serde::Deserialize, ::serde::Serialize)]
    Hkszt1,
);

media_inventory_order!(Hktab1, 1);

media_inventory_order!(Hktab2, 2);

media_inventory_order!(Hktab3, 3);

media_inventory_order!(Hktab4, 4, class);

media_inventory_order!(Hktab5, 5, class);

legacy_tan_layout! {
    Hktan1, "HKTAN", 1, 6,
    |r| legacy_tan_request!(r)
        && (!matches!(r.process, 1 | 4) || r.order_reference.is_none())
        && (r.additional_info.is_none() || r.process == 1);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<sec::Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Additional method-specific TAN information.
    5 additional_info: Option<sec::Secret<String>>, 99;
}

legacy_tan_layout! {
    Hktan2, "HKTAN", 2, 8,
    |r| legacy_tan_request!(r)
        && legacy_tan_challenge_class!(r);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<sec::Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    5 cancel: Option<bool>, 1;
    /// Method-specific challenge class.
    6 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    7 parameters: Vec<Option<sec::Secret<String>>>, 999;
}

legacy_tan_layout! {
    Hktan3, "HKTAN", 3, 9,
    |r| legacy_tan_request!(r)
        && legacy_tan_challenge_class!(r);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<sec::Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    5 cancel: Option<bool>, 1;
    /// Method-specific challenge class.
    6 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    7 parameters: Vec<Option<sec::Secret<String>>>, 999;
    /// Designated TAN medium.
    8 medium: Option<sec::Secret<String>>, 32;
}

legacy_tan_layout! {
    Hktan4, "HKTAN", 4, 10,
    |r| legacy_tan_request!(r)
        && legacy_tan_challenge_class!(r)
        && (r.sms_account.is_none() || r.process != 2);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<sec::Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    5 cancel: Option<bool>, 1;
    /// Account to debit for SMS charges.
    6 sms_account: Option<crate::field::security::tan::Account>, 0;
    /// Method-specific challenge class.
    7 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    8 parameters: Vec<Option<sec::Secret<String>>>, 999;
    /// Designated TAN medium.
    9 medium: Option<sec::Secret<String>>, 32;
}

legacy_tan_layout! {
    Hktan5, "HKTAN", 5, 12,
    |r| legacy_tan_request!(r)
        && legacy_tan_challenge_class!(r)
        && (r.order_type.is_some() == (r.process == 1))
        && (r.account.is_none() || r.process == 1);
    /// Segment identifier of the order being authorized.
    1 order_type: Option<sec::Secret<String>>, 6;
    /// Ordering account.
    2 account: Option<crate::field::security::tan::Account>, 0;
    /// Hash of the authorized order.
    3 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    4 order_reference: Option<sec::Secret<String>>, 35;
    /// Designated TAN list.
    5 list_number: Option<sec::Secret<String>>, 20;
    /// Whether a further TAN will follow.
    6 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    7 cancel: Option<bool>, 1;
    /// Account to debit for SMS charges.
    8 sms_account: Option<crate::field::security::tan::Account>, 0;
    /// Method-specific challenge class.
    9 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    10 parameters: Vec<Option<sec::Secret<String>>>, 999;
    /// Designated TAN medium.
    11 medium: Option<sec::Secret<String>>, 32;
}

tan_payload_hk!(
    Hktan6,
    "HKTAN",
    6,
    crate::field::security::tan::OrderDetails,
    12
);

tan_payload_hk!(
    Hktan7,
    "HKTAN",
    7,
    crate::field::security::tan::OrderDetails,
    12
);

tan_registration_order!(Hktau1, V1);

tan_registration_order!(Hktau2, V2);

tan_registration_order!(Hktau3, V3);

/// Requests all usage information with the original header-only order.
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hktaz1;

/// Requests usage information within optional date bounds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hktaz2 {
    /// First date to report.
    pub from: Option<jiff::civil::Date>,
    /// Last date to report.
    pub until: Option<jiff::civil::Date>,
}

/// Removes an active or available medium.
#[derive(Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hktml1 {
    /// Selected medium.
    pub target: crate::field::security::legacy_mobile::Target,
    /// Requested disposition.
    pub action: crate::field::security::legacy_mobile::Action,
}

legacy_mobile_layout!(Hktml1, "HKTML", 1);

/// Deactivates or deletes a medium.
#[derive(Debug, Eq, PartialEq)]
pub struct Hktml2 {
    /// Medium affected by the order.
    pub target: crate::field::security::mobile::order::Target,
    /// Requested state change.
    pub action: crate::field::security::mobile::order::Action,
}

impl crate::segments::SegmentPayload for Hktml2 {
    const TYPE: &'static str = "HKTML";
    const VERSION: u16 = 2;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hktmv3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] terminwunsch: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] geschaeftsstelle: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] kundenberater: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] telefonnummer_fuer_bestaetigung: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHktmv3Informationscode::maybe", deserialize_with = "schema_layouts::RowHktmv3Informationscode::optional")] informationscode: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHktmv3Thema::maybe", deserialize_with = "schema_layouts::RowHktmv3Thema::optional")] thema: Option<String>,
);

/// Synchronizes the bank's counter with the card's current counter.
#[derive(Clone, Debug)]
pub struct Hktsy1 {
    /// Application transaction counter displayed by the generator.
    pub atc: u32,
    /// TAN generated for the synchronization.
    pub tan: sec::Secret<String>,
    /// Card identifier, present if requested by the bank parameters.
    pub card_number: Option<sec::Secret<String>>,
    /// Card sequence identifier, independently requested by the bank.
    pub card_sequence: Option<sec::Secret<String>>,
}

business_transactions_hk! {
    Hkuta1(PeriodInquiry) = ("HKUTA", 1);
}

business_transactions_hk! {
    Hkuta2(PeriodInquiry) = ("HKUTA", 2);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkvdb3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::put", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::required")] auslieferung: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] formularcode: u64,
    #[serde(serialize_with = "schema_layouts::RowHkvdb3GewuenschteAnzahl::maybe", deserialize_with = "schema_layouts::RowHkvdb3GewuenschteAnzahl::optional")] gewuenschte_anzahl: Option<u64>,
    adressaufdruck: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHkgam4Adresse::maybe", deserialize_with = "schema_layouts::RowHkgam4Adresse::optional")] adresse: Option<schema_layouts::AdresseV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkvmk1,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] kontoverbindung_auftraggeber: crate::field::NationalAccount,
    alle_konten: bool,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

/// Opts out of verification for an eligible batch payment.
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkvoo1;

/// Confirms the verification result for the accompanying payment order.
#[derive(Clone, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkvpa1 {
    /// Identifier from the corresponding bank result.
    #[serde(with = "crate::field::extensions::binary")]
    pub vop_id: Vec<u8>,
}

redacted_debug!(Hkvpa1);

/// Requests verification or retrieves the next page of a pending result.
#[derive(Clone, Eq, PartialEq)]
pub struct Hkvpp1 {
    /// Supported payment status report descriptors.
    pub report_descriptors: Vec<String>,
    /// Opaque identifier from the previous response, if supplied.
    pub polling_id: Option<Vec<u8>>,
    /// Optional page size when allowed by the bank's parameters.
    pub max_entries: Option<u16>,
    /// Continuation point from the previous response.
    pub continuation: Option<String>,
}

redacted_debug!(Hkvpp1, max_entries);

/// Processing preparation (`HKVVB:3`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkvvb3 {
    /// Cached bank parameter version.
    pub bpd: u16,
    /// Cached user parameter version.
    pub upd: u16,
    /// Requested dialog language; zero requests the bank default.
    pub language: u16,
    /// Registered product name.
    pub product: String,
    /// Product version.
    pub version: String,
}

impl crate::field::administration::NumberedPayload for Hkvvb3 {}

impl crate::segments::SegmentPayload for Hkvvb3 {
    const TYPE: &'static str = "HKVVB";
    const VERSION: u16 = 3;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwdu5,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::optional")] wertpapierreferenz: Option<schema_layouts::WertpapierreferenzV2>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_von: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwek1,
    #[serde(serialize_with = "schema_layouts::RowHkwek1ErgebnisKundeninteraktion::put", deserialize_with = "schema_layouts::RowHkwek1ErgebnisKundeninteraktion::required")] ergebnis_kundeninteraktion: crate::field::schema::codes::CustomerDecision,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::optional")] bestaetigungstext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] bestaetigungscode: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auftragsreferenz: Option<String>,
);

record!(Hkwfo2,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    verrechnungskonto: Option<crate::field::NationalAccount>,
    wiederanlagerabatt: Option<bool>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(Hkwfo3,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    wiederanlagerabatt: Option<bool>,
    priipsidentifikation: Option<String>,
    link_kid_wai: Option<String>,
    versionsnummer_link_kid_wai: Option<String>,
    maximale_anzahl_eintraege: Option<u64>,
    aufsetzpunkt: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwfp3,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] wertpapiergruppe_text: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hkwoa3,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    art_des_limits: Option<String>,
    preislimit: Option<crate::field::Amount>,
    prozentlimit: Option<crate::field::Decimal>,
    art_des_zeitlimits: Option<String>,
    zeitlimit: Option<jiff::civil::Date>,
    verrechnungskonto: Option<crate::field::NationalAccount>,
    nominale: Option<crate::field::Decimal>,
    telefon: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwoh3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwpd6,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::maybe", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::optional")] waehrung_der_depotaufstellung: Option<crate::field::CurrencyCode>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kursqualitaet: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hkwph3,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwpi3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] depot: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwpk3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] depot: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::optional")] wertpapierreferenz: Option<schema_layouts::WertpapierreferenzV2>,
    #[serde(serialize_with = "schema_layouts::RowHiwpk3Boersenplatz::maybe", deserialize_with = "schema_layouts::RowHiwpk3Boersenplatz::optional")] boersenplatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kurspaket: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] kursqualitaet: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hkwpo3,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    verrechnungskonto: Option<crate::field::NationalAccount>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(Hkwpo4,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(Hkwpo5,
    depot: crate::field::NationalAccount,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorder: Option<Vec<u8>>,
    verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    priipsidentifikation: Option<String>,
    link_kid_wai: Option<String>,
    versionsnummer_link_kid_wai: Option<String>,
    maximale_anzahl_eintraege: Option<u64>,
    aufsetzpunkt: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwpr3,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] wertpapierbezeichnung_suchbegriff: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkwpr3Region::put", deserialize_with = "schema_layouts::RowHkwpr3Region::required")] region: String,
    #[serde(serialize_with = "schema_layouts::RowHkwpr3Wertpapiergruppen::maybe", deserialize_with = "schema_layouts::RowHkwpr3Wertpapiergruppen::optional")] wertpapiergruppen: Option<schema_layouts::WertpapiergruppenV1>,
    nur_standardangebot: bool,
    nur_neuemissionen: bool,
    #[serde(serialize_with = "schema_layouts::RowHiwpk3Boersenplatz::maybe", deserialize_with = "schema_layouts::RowHiwpk3Boersenplatz::optional")] boersenplatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(Hkwps3,
    depot: Option<crate::field::NationalAccount>,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    referenz_auf_wichtige_informationen: Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwsd3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] depot: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwsd4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] depot: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwsd5,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] depot: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHkwsd5KennzeichenKaufVerkaufTausch::maybe", deserialize_with = "schema_layouts::RowHkwsd5KennzeichenKaufVerkaufTausch::optional")] kennzeichen_kauf_verkauf_tausch: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwso3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    weitere_informationen_gewuenscht: bool,
    nur_selbst_erteilte_auftraege: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_von: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkwso3Auftragsfilter::maybe", deserialize_with = "schema_layouts::RowHkwso3Auftragsfilter::optional")] auftragsfilter: Option<schema_layouts::AuftragsfilterV3>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwso4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    orderauskunft_gewuenscht: Option<bool>,
    weitere_informationen_gewuenscht: bool,
    nur_selbst_erteilte_auftraege: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_von: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkwso3Auftragsfilter::maybe", deserialize_with = "schema_layouts::RowHkwso3Auftragsfilter::optional")] auftragsfilter: Option<schema_layouts::AuftragsfilterV3>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkwso5,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    alle_depots: bool,
    orderauskunft_gewuenscht: Option<bool>,
    weitere_informationen_gewuenscht: bool,
    nur_selbst_erteilte_auftraege: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_von: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] zeitraum_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHkwso5AuftragsfilterV4::maybe", deserialize_with = "schema_layouts::RowHkwso5AuftragsfilterV4::optional")] auftragsfilter_v4: Option<schema_layouts::AuftragsfilterV4>,
    #[serde(serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe", deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional")] maximale_anzahl_eintraege: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] aufsetzpunkt: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkzda1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHkzda1Dateiinformation::put", deserialize_with = "schema_layouts::RowHkzda1Dateiinformation::required")] dateiinformation: schema_layouts::DateiinformationV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkzdf1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHkzda1Dateiinformation::put", deserialize_with = "schema_layouts::RowHkzda1Dateiinformation::required")] dateiinformation: schema_layouts::DateiinformationV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hkzdl1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHkzda1Dateiinformation::put", deserialize_with = "schema_layouts::RowHkzda1Dateiinformation::required")] dateiinformation: schema_layouts::DateiinformationV3,
);
