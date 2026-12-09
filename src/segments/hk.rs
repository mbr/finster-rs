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

/// Decoded `Hkadr1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkadr1 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `adressdaten`.
    #[serde(
        serialize_with = "schema_layouts::RowHkadr1Adressdaten::put",
        deserialize_with = "schema_layouts::RowHkadr1Adressdaten::required"
    )]
    pub adressdaten: schema_layouts::AdressdatenV1,
}

/// Decoded `Hkaom2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkaom2 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `auftraggebername_azv`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::put",
        deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::required"
    )]
    pub auftraggebername_azv: String,
    /// Table field `kontoverbindung_empfaenger`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub kontoverbindung_empfaenger: Option<crate::field::NationalAccount>,
    /// Table field `iban_empfaenger`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_empfaenger: Option<crate::field::Iban>,
    /// Table field `institutsname_empfaenger_azv`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::put",
        deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::required"
    )]
    pub institutsname_empfaenger_azv: String,
    /// Table field `empfaengername_azv`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::put",
        deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::required"
    )]
    pub empfaengername_azv: String,
    /// Table field `betrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub betrag: crate::field::Amount,
    /// Table field `kostentraeger`.
    #[serde(
        serialize_with = "schema_layouts::RowHkaom2Kostentraeger::put",
        deserialize_with = "schema_layouts::RowHkaom2Kostentraeger::required"
    )]
    pub kostentraeger: String,
    /// Table field `verwendungszweck_azv`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::maybe",
        deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::optional"
    )]
    pub verwendungszweck_azv: Option<String>,
}

/// Decoded `Hkape1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkape1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::put",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::required"
    )]
    pub kontoauszugsnummer: u64,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkape1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkape1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
}

/// Decoded `Hkapn1` table.
pub struct Hkapn1 {
    /// Table field `nachrichtentyp`.
    pub nachrichtentyp: Vec<String>,
}

/// Decoded `Hkaub6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkaub6 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `dtazvdatensatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dtazvdatensatz: Vec<u8>,
}

/// Decoded `Hkaub7` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkaub7 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `dtazvdatensatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dtazvdatensatz: Vec<u8>,
}

/// Decoded `Hkaub8` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkaub8 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `dtazvhandbuch`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::put",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::required"
    )]
    pub dtazvhandbuch: u64,
    /// Table field `dtazvdatensatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dtazvdatensatz: Vec<u8>,
}

/// Decoded `Hkaub9` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkaub9 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `dtazvhandbuch`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::put",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::required"
    )]
    pub dtazvhandbuch: u64,
    /// Table field `dtazvdatensatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dtazvdatensatz: Vec<u8>,
}

/// Decoded `Hkaup1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkaup1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `azv_pain_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub azv_pain_descriptor: String,
    /// Table field `azv_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub azv_pain_message: Vec<u8>,
}

/// Decoded `Hkazk2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkazk2 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
}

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

/// Decoded `Hkbaz1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbaz1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `alle_konten`.
    pub alle_konten: Option<bool>,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkbbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbbs1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkbbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbbs2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkbmb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbmb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkbme1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbme1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkbme2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbme2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkbml1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbml1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `einreichungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::put",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required"
    )]
    pub einreichungsdatum: jiff::civil::Date,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::put",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required"
    )]
    pub ausfuehrungsdatum: jiff::civil::Date,
    /// Table field `anzahl_der_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put",
        deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required"
    )]
    pub anzahl_der_auftraege: u64,
    /// Table field `summe_der_betraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub summe_der_betraege: crate::field::Amount,
}

/// Decoded `Hkbsa1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbsa1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

catalog_layouts! {
    reference = false;
    Hkbse1, "HKBSE", 1, catalog_sepa::Order;
}

catalog_layouts! {
    reference = false;
    Hkbse2, "HKBSE", 2, catalog_sepa::Order;
}

/// Decoded `Hkbsl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbsl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub sepa_descriptor: Option<String>,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub sepa_pain_message: Option<Vec<u8>>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkbva1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbva1 {
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `epaymentreferenzkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub epaymentreferenzkonto: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `offline_autorisierungslimit`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub offline_autorisierungslimit: Option<crate::field::Decimal>,
}

/// Decoded `Hkbvb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbvb1 {
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `epaymentbenutzername`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub epaymentbenutzername: String,
    /// Table field `epaymenttoken`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe",
        deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional"
    )]
    pub epaymenttoken: Option<String>,
}

/// Decoded `Hkbvd1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbvd1 {
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `epaymentvertrag_deregistrieren`.
    pub epaymentvertrag_deregistrieren: Option<bool>,
    /// Table field `epaymentvertrag_sperren`.
    pub epaymentvertrag_sperren: Option<bool>,
}

/// Decoded `Hkbve1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbve1 {
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `entsperren_status_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbve1EntsperrenStatusAendern::put",
        deserialize_with = "schema_layouts::RowHkbve1EntsperrenStatusAendern::required"
    )]
    pub entsperren_status_aendern: String,
}

/// Decoded `Hkbvp1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbvp1 {
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `epaymentpasswort`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::put",
        deserialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::required"
    )]
    pub epaymentpasswort: String,
    /// Table field `epaymenttoken`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe",
        deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional"
    )]
    pub epaymenttoken: Option<String>,
}

/// Decoded `Hkbvr1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbvr1 {
    /// Table field `epaymentreferenzkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub epaymentreferenzkonto: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `epaymentbenutzername`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub epaymentbenutzername: String,
    /// Table field `lieferadresse`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbvr1Lieferadresse::put",
        deserialize_with = "schema_layouts::RowHkbvr1Lieferadresse::required"
    )]
    pub lieferadresse: schema_layouts::LieferadresseV1,
    /// Table field `telefonnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbvr1Telefonnummer::maybe",
        deserialize_with = "schema_layouts::RowHkbvr1Telefonnummer::optional"
    )]
    pub telefonnummer: Option<schema_layouts::TelefonnummerV1>,
    /// Table field `email`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbvr1Email::put",
        deserialize_with = "schema_layouts::RowHkbvr1Email::required"
    )]
    pub email: schema_layouts::EmailV1,
    /// Table field `geburtsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub geburtsdatum: Option<jiff::civil::Date>,
    /// Table field `epaymentpasswort`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::put",
        deserialize_with = "schema_layouts::RowHkbvp1Epaymentpasswort::required"
    )]
    pub epaymentpasswort: String,
    /// Table field `epaymenttoken`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe",
        deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional"
    )]
    pub epaymenttoken: Option<String>,
    /// Table field `epayment_zwei_faktor_authentifizierung_immer_nutzen`.
    pub epayment_zwei_faktor_authentifizierung_immer_nutzen: Option<bool>,
    /// Table field `bezeichnung_des_tanmediums`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbvr1BezeichnungDesTanmediums::maybe",
        deserialize_with = "schema_layouts::RowHkbvr1BezeichnungDesTanmediums::optional"
    )]
    pub bezeichnung_des_tanmediums: Option<String>,
    /// Table field `offline_autorisierungslimit`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub offline_autorisierungslimit: Option<crate::field::Decimal>,
}

/// Decoded `Hkbvs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkbvs1 {
    /// Table field `epaymentanbieter`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub epaymentanbieter: u64,
    /// Table field `epaymentbenutzername`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub epaymentbenutzername: Option<String>,
}

/// Decoded `Hkcan1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcan1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_camtmessages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::put",
        deserialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::required"
    )]
    pub unterstuetzte_camtmessages: schema_layouts::UnterstuetzteCamtmessagesV1,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcaz1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcaz1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_camtmessages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::put",
        deserialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::required"
    )]
    pub unterstuetzte_camtmessages: schema_layouts::UnterstuetzteCamtmessagesV1,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkccm1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkccm1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

catalog_layouts! {
    reference = false;
    Hkccs1, "HKCCS", 1, catalog_sepa::Order;
}

/// Decoded `Hkcda1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcda1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcdb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcdb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcde1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcde1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `dauerauftragdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put",
        deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required"
    )]
    pub dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
}

/// Decoded `Hkcdl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcdl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub sepa_descriptor: Option<String>,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub sepa_pain_message: Option<Vec<u8>>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `dauerauftragdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put",
        deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required"
    )]
    pub dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
}

/// Decoded `Hkcdn1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcdn1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `dauerauftragdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::maybe",
        deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::optional"
    )]
    pub dauerauftragdetails: Option<schema_layouts::DauerauftragdetailsV3>,
}

/// Decoded `Hkcdu1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcdu1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `dauerauftragdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put",
        deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required"
    )]
    pub dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
    /// Table field `aussetzung`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Aussetzung::put",
        deserialize_with = "schema_layouts::RowHicda1Aussetzung::required"
    )]
    pub aussetzung: schema_layouts::AussetzungV3,
}

/// Decoded `Hkcmb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcmb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcme1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcme1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkcml1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcml1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `einreichungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub einreichungsdatum: Option<jiff::civil::Date>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `anzahl_der_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::maybe",
        deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::optional"
    )]
    pub anzahl_der_auftraege: Option<u64>,
    /// Table field `summe_der_betraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summe_der_betraege: Option<crate::field::Amount>,
}

/// Decoded `Hkcmu1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcmu1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkcsa1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcsa1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkcsb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcsb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcsb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcsb2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

catalog_layouts! {
    reference = false;
    Hkcse1, "HKCSE", 1, catalog_sepa::Order;
}

/// Decoded `Hkcsl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcsl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub sepa_descriptor: Option<String>,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub sepa_pain_message: Option<Vec<u8>>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkcsu1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcsu1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkcta1` table.
pub struct Hkcta1 {
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: String,
    /// Table field `kontoverbindung_international`.
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `referenz`.
    pub referenz: Vec<String>,
}

/// Decoded `Hkctd1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkctd1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcub1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcub1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcum1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcum1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkcva1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcva1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message_skeleton`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message_skeleton: Vec<u8>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkcvb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcvb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkcve1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcve1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message_skeleton`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message_skeleton: Vec<u8>,
}

/// Decoded `Hkcvl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkcvl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub sepa_descriptor: Option<String>,
    /// Table field `sepa_pain_message_skeleton`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub sepa_pain_message_skeleton: Option<Vec<u8>>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkdbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdbs1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkdbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdbs2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkdda1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdda1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkddb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkddb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkdde1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdde1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `sepadauereinzellastschriftdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put",
        deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required"
    )]
    pub sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
}

/// Decoded `Hkddl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkddl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub sepa_descriptor: Option<String>,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub sepa_pain_message: Option<Vec<u8>>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `sepadauereinzellastschriftdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put",
        deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required"
    )]
    pub sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
}

/// Decoded `Hkddn1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkddn1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `sepadauereinzellastschriftdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::maybe",
        deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::optional"
    )]
    pub sepadauereinzellastschriftdetails:
        Option<schema_layouts::SepadauereinzellastschriftdetailsV1>,
}

/// Decoded `Hkddu1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkddu1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `sepadauereinzellastschriftdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put",
        deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required"
    )]
    pub sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
    /// Table field `aussetzung`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Aussetzung::put",
        deserialize_with = "schema_layouts::RowHicda1Aussetzung::required"
    )]
    pub aussetzung: schema_layouts::AussetzungV3,
}

/// Decoded `Hkdmb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdmb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkdmc1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdmc1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkdme1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdme1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkdme2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdme2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `einzelbuchung_gewuenscht`.
    pub einzelbuchung_gewuenscht: Option<bool>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkdml1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdml1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `einreichungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::put",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required"
    )]
    pub einreichungsdatum: jiff::civil::Date,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::put",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required"
    )]
    pub ausfuehrungsdatum: jiff::civil::Date,
    /// Table field `anzahl_der_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put",
        deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required"
    )]
    pub anzahl_der_auftraege: u64,
    /// Table field `summe_der_betraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub summe_der_betraege: crate::field::Amount,
}

/// Decoded `Hkdsa1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdsa1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkdsb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdsb1 {
    /// Table field `kontoverbindung_international_kunde`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international_kunde: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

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

/// Decoded `Hkdsl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdsl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub sepa_descriptor: Option<String>,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub sepa_pain_message: Option<Vec<u8>>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkdsw1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdsw1 {
    /// Table field `kontoverbindung_international_kunde`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_kunde: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `buchungszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub buchungszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `betrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Betrag::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Betrag::optional"
    )]
    pub betrag: Option<schema_layouts::PositiverBetragV1>,
    /// Table field `kontoverbindung_international_zahlungsempfaenger`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_zahlungsempfaenger:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `name_zahlungsempfaenger`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub name_zahlungsempfaenger: Option<String>,
    /// Table field `code_zur_identifizierung_des_geschaefts`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub code_zur_identifizierung_des_geschaefts: Option<String>,
    /// Table field `endezuendeidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub endezuendeidentifikation: Option<String>,
    /// Table field `mandatsreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub mandatsreferenz: Option<String>,
    /// Table field `glaeubigerid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub glaeubigerid: Option<String>,
    /// Table field `rueckgabegrund`.
    #[serde(
        serialize_with = "schema_layouts::RowHkdsw1Rueckgabegrund::maybe",
        deserialize_with = "schema_layouts::RowHkdsw1Rueckgabegrund::optional"
    )]
    pub rueckgabegrund: Option<crate::field::schema::codes::DirectDebitReturnReason>,
    /// Table field `verwendungszweck_sepa`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::maybe",
        deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::optional"
    )]
    pub verwendungszweck_sepa: Option<String>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
}

/// Decoded `Hkdvk2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkdvk2 {
    /// Table field `fremdwaehrung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::optional"
    )]
    pub fremdwaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `abrechnungswaehrung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required"
    )]
    pub abrechnungswaehrung: crate::field::CurrencyCode,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkeca1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkeca1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_camtmessages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::put",
        deserialize_with = "schema_layouts::RowHkcan1UnterstuetzteCamtmessages::required"
    )]
    pub unterstuetzte_camtmessages: schema_layouts::UnterstuetzteCamtmessagesV1,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkeka3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkeka3 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional"
    )]
    pub kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkeka4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkeka4 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional"
    )]
    pub kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkeka5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkeka5 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional"
    )]
    pub kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkeka6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkeka6 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::maybe",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::optional"
    )]
    pub kontoauszugsformat: Option<crate::field::schema::codes::StatementFormat>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
    /// Table field `dokumentenid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dokumentenid: Option<String>,
}

/// Decoded `Hkekb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkekb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
}

/// Decoded `Hkekp1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkekp1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkekp2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkekp2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHkeca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// End the named dialog (`HKEND:1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkend1 {
    /// Identifier of the dialog to close.
    pub id: String,
}

impl crate::field::administration::NumberedPayload for Hkend1 {}

impl crate::segments::SegmentPayload for Hkend1 {
    const TYPE: &'static str = "HKEND";
    const VERSION: u16 = 1;
}

/// Decoded `Hkeue2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkeue2 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `dtazvhandbuch`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::put",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::required"
    )]
    pub dtazvhandbuch: u64,
    /// Table field `dtazvdatensatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dtazvdatensatz: Vec<u8>,
}

/// Decoded `Hkfda3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfda3 {
    /// Table field `kontoverbindung`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung: crate::field::NationalAccount,
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub dokumentid: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfdb3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfdb3 {
    /// Table field `kontoverbindung`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung: crate::field::NationalAccount,
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub dokumentid: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfdl3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfdl3 {
    /// Table field `kontoverbindung`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung: crate::field::NationalAccount,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `dokumentenart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub dokumentenart: Option<String>,
    /// Table field `formatinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifda3Formatinformation::maybe",
        deserialize_with = "schema_layouts::RowHifda3Formatinformation::optional"
    )]
    pub formatinformation: Option<schema_layouts::FormatinformationV2>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfds3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfds3 {
    /// Table field `kontoverbindung`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung: crate::field::NationalAccount,
    /// Table field `formatinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifda3Formatinformation::put",
        deserialize_with = "schema_layouts::RowHifda3Formatinformation::required"
    )]
    pub formatinformation: schema_layouts::FormatinformationV2,
    /// Table field `dokument`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dokument: Vec<u8>,
    /// Table field `bezugszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
}

/// Decoded `Hkfga4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfga4 {
    /// Table field `anlagekonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub anlagekonto: Option<crate::field::NationalAccount>,
    /// Table field `kontraktreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz: Option<String>,
    /// Table field `anlagebetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub anlagebetrag: crate::field::Amount,
    /// Table field `festgeldkondition`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put",
        deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required"
    )]
    pub festgeldkondition: schema_layouts::FestgeldkonditionV3,
    /// Table field `belastungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub belastungskonto: Option<crate::field::NationalAccount>,
    /// Table field `eigene_rechnung`.
    pub eigene_rechnung: bool,
    /// Table field `wiederanlagekennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::maybe",
        deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::optional"
    )]
    pub wiederanlagekennzeichen: Option<crate::field::schema::codes::MaturityInstruction>,
    /// Table field `kontoauszugskennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kontoauszugskennzeichen: Option<String>,
    /// Table field `ausbuchungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub ausbuchungskonto: Option<crate::field::NationalAccount>,
    /// Table field `zinsgutschriftkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub zinsgutschriftkonto: Option<crate::field::NationalAccount>,
}

/// Decoded `Hkfgb4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfgb4 {
    /// Table field `anlagekonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub anlagekonto: crate::field::NationalAccount,
    /// Table field `kontraktreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz: Option<String>,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfgk3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfgk3 {
    /// Table field `waehrung_der_konditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required"
    )]
    pub waehrung_der_konditionen: crate::field::CurrencyCode,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfgn4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfgn4 {
    /// Table field `anlagekonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub anlagekonto: Option<crate::field::NationalAccount>,
    /// Table field `kontraktreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz: Option<String>,
    /// Table field `anlagebetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub anlagebetrag: crate::field::Amount,
    /// Table field `festgeldkondition`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put",
        deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required"
    )]
    pub festgeldkondition: schema_layouts::FestgeldkonditionV3,
    /// Table field `belastungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub belastungskonto: crate::field::NationalAccount,
    /// Table field `eigene_rechnung`.
    pub eigene_rechnung: bool,
    /// Table field `wiederanlagekennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put",
        deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required"
    )]
    pub wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    /// Table field `kontoauszugskennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kontoauszugskennzeichen: Option<String>,
    /// Table field `ausbuchungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub ausbuchungskonto: Option<crate::field::NationalAccount>,
    /// Table field `zinsgutschriftkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    /// Table field `version_der_konditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::put",
        deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::required"
    )]
    pub version_der_konditionen: schema_layouts::VersionDerKonditionenV1,
}

/// Decoded `Hkfgp4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfgp4 {
    /// Table field `anlagekonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub anlagekonto: Option<crate::field::NationalAccount>,
    /// Table field `kontraktreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz: Option<String>,
    /// Table field `anlagebetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub anlagebetrag: crate::field::Amount,
    /// Table field `festgeldkondition`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put",
        deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required"
    )]
    pub festgeldkondition: schema_layouts::FestgeldkonditionV3,
    /// Table field `belastungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub belastungskonto: crate::field::NationalAccount,
    /// Table field `eigene_rechnung`.
    pub eigene_rechnung: bool,
    /// Table field `wiederanlagekennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put",
        deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required"
    )]
    pub wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    /// Table field `kontoauszugskennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kontoauszugskennzeichen: Option<String>,
    /// Table field `ausbuchungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub ausbuchungskonto: Option<crate::field::NationalAccount>,
    /// Table field `zinsgutschriftkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    /// Table field `version_der_konditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::maybe",
        deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::optional"
    )]
    pub version_der_konditionen: Option<schema_layouts::VersionDerKonditionenV1>,
    /// Table field `prolongation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Prolongation::put",
        deserialize_with = "schema_layouts::RowHifgb4Prolongation::required"
    )]
    pub prolongation: schema_layouts::ProlongationV2,
}

/// Decoded `Hkfgw4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfgw4 {
    /// Table field `anlagekonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub anlagekonto: crate::field::NationalAccount,
    /// Table field `kontraktreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz: Option<String>,
    /// Table field `anlagebetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub anlagebetrag: crate::field::Amount,
    /// Table field `festgeldkondition`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put",
        deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required"
    )]
    pub festgeldkondition: schema_layouts::FestgeldkonditionV3,
    /// Table field `belastungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub belastungskonto: crate::field::NationalAccount,
    /// Table field `eigene_rechnung`.
    pub eigene_rechnung: bool,
    /// Table field `wiederanlagekennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put",
        deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required"
    )]
    pub wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    /// Table field `kontoauszugskennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kontoauszugskennzeichen: Option<String>,
    /// Table field `ausbuchungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub ausbuchungskonto: Option<crate::field::NationalAccount>,
    /// Table field `zinsgutschriftkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    /// Table field `version_der_konditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::maybe",
        deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::optional"
    )]
    pub version_der_konditionen: Option<schema_layouts::VersionDerKonditionenV1>,
}

/// Decoded `Hkfpb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfpb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `alle_konten`.
    pub alle_konten: Option<bool>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfpb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfpb2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `alle_konten`.
    pub alle_konten: Option<bool>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkfpo2` table.
pub struct Hkfpo2 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `festpreisangebotsnummer`.
    pub festpreisangebotsnummer: Option<String>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<crate::field::NationalAccount>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkfpo3` table.
pub struct Hkfpo3 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `festpreisangebotsnummer`.
    pub festpreisangebotsnummer: Option<String>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `priipsidentifikation`.
    pub priipsidentifikation: Option<String>,
    /// Table field `link_kid_wai`.
    pub link_kid_wai: Option<String>,
    /// Table field `versionsnummer_link_kid_wai`.
    pub versionsnummer_link_kid_wai: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    pub aufsetzpunkt: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkfpw4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfpw4 {
    /// Table field `anlagekonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub anlagekonto: crate::field::NationalAccount,
    /// Table field `kontraktreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz: Option<String>,
    /// Table field `anlagebetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub anlagebetrag: crate::field::Amount,
    /// Table field `festgeldkondition`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::put",
        deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::required"
    )]
    pub festgeldkondition: schema_layouts::FestgeldkonditionV3,
    /// Table field `belastungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub belastungskonto: crate::field::NationalAccount,
    /// Table field `eigene_rechnung`.
    pub eigene_rechnung: bool,
    /// Table field `wiederanlagekennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::put",
        deserialize_with = "schema_layouts::RowHifgb4Wiederanlagekennzeichen::required"
    )]
    pub wiederanlagekennzeichen: crate::field::schema::codes::MaturityInstruction,
    /// Table field `kontoauszugskennzeichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kontoauszugskennzeichen: Option<String>,
    /// Table field `ausbuchungskonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub ausbuchungskonto: Option<crate::field::NationalAccount>,
    /// Table field `zinsgutschriftkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub zinsgutschriftkonto: Option<crate::field::NationalAccount>,
    /// Table field `version_der_konditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::maybe",
        deserialize_with = "schema_layouts::RowHifgb4VersionDerKonditionen::optional"
    )]
    pub version_der_konditionen: Option<schema_layouts::VersionDerKonditionenV1>,
    /// Table field `prolongation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Prolongation::put",
        deserialize_with = "schema_layouts::RowHifgb4Prolongation::required"
    )]
    pub prolongation: schema_layouts::ProlongationV2,
}

/// Decoded `Hkfra1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfra1 {
    /// Table field `kreditinstitutskennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::maybe",
        deserialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::optional"
    )]
    pub kreditinstitutskennung: Option<crate::field::BankId>,
    /// Table field `gueltig_ab`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::put",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required"
    )]
    pub gueltig_ab: jiff::civil::Date,
    /// Table field `gueltig_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub gueltig_bis: Option<jiff::civil::Date>,
    /// Table field `freistellungsbetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub freistellungsbetrag: crate::field::Amount,
    /// Table field `familienstand_freistellungsauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::put",
        deserialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::required"
    )]
    pub familienstand_freistellungsauftrag: String,
    /// Table field `einverstaendnis_des_partners`.
    pub einverstaendnis_des_partners: Option<bool>,
}

/// Decoded `Hkfrd2` table.
pub struct Hkfrd2 {
    /// Table field `kreditinstitutskennung`.
    pub kreditinstitutskennung: Option<crate::field::BankId>,
    /// Table field `konto_depotnummer`.
    pub konto_depotnummer: Option<String>,
    /// Table field `jahr_der_gueltigkeit`.
    pub jahr_der_gueltigkeit: Vec<u64>,
}

/// Decoded `Hkfrd3` table.
pub struct Hkfrd3 {
    /// Table field `kreditinstitutskennung`.
    pub kreditinstitutskennung: Option<crate::field::BankId>,
    /// Table field `konto_depotnummer`.
    pub konto_depotnummer: Option<String>,
    /// Table field `jahr_der_gueltigkeit`.
    pub jahr_der_gueltigkeit: Vec<u64>,
}

/// Names the institution, account and years whose exemption data are sought.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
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

impl crate::segments::SegmentPayload for Hkfrd4 {
    const TYPE: &'static str = "HKFRD";
    const VERSION: u16 = 4;
}

/// Decoded `Hkfrl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfrl1 {
    /// Table field `kreditinstitutskennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::put",
        deserialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::required"
    )]
    pub kreditinstitutskennung: crate::field::BankId,
    /// Table field `gueltig_ab`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::put",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required"
    )]
    pub gueltig_ab: jiff::civil::Date,
    /// Table field `gueltig_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub gueltig_bis: Option<jiff::civil::Date>,
    /// Table field `freistellungsbetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub freistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `einreichungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub einreichungsdatum: Option<jiff::civil::Date>,
    /// Table field `familienstand_freistellungsauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::put",
        deserialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::required"
    )]
    pub familienstand_freistellungsauftrag: String,
    /// Table field `einverstaendnis_des_partners`.
    pub einverstaendnis_des_partners: Option<bool>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkfrn1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkfrn1 {
    /// Table field `kreditinstitutskennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::put",
        deserialize_with = "schema_layouts::RowHkfra1Kreditinstitutskennung::required"
    )]
    pub kreditinstitutskennung: crate::field::BankId,
    /// Table field `gueltig_ab`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub gueltig_ab: Option<jiff::civil::Date>,
    /// Table field `gueltig_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub gueltig_bis: Option<jiff::civil::Date>,
    /// Table field `freistellungsbetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub freistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `einreichungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub einreichungsdatum: Option<jiff::civil::Date>,
    /// Table field `familienstand_freistellungsauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::put",
        deserialize_with = "schema_layouts::RowHkfra1FamilienstandFreistellungsauftrag::required"
    )]
    pub familienstand_freistellungsauftrag: String,
    /// Table field `einverstaendnis_des_partners`.
    pub einverstaendnis_des_partners: Option<bool>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkgam4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkgam4 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub kontoverbindung_auftraggeber: Option<crate::field::NationalAccount>,
    /// Table field `freitextmeldung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Bemerkungen::put",
        deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::required"
    )]
    pub freitextmeldung: String,
    /// Table field `betreff`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub betreff: Option<String>,
    /// Table field `adresse`.
    #[serde(
        serialize_with = "schema_layouts::RowHkgam4Adresse::maybe",
        deserialize_with = "schema_layouts::RowHkgam4Adresse::optional"
    )]
    pub adresse: Option<schema_layouts::AdresseV2>,
}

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
#[derive(Clone, Debug, Eq, PartialEq)]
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

impl crate::field::administration::NumberedPayload for Hkidn2 {}

impl crate::segments::SegmentPayload for Hkidn2 {
    const TYPE: &'static str = "HKIDN";
    const VERSION: u16 = 2;
}

/// Decoded `Hkinf4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkinf4 {
    /// Table field `informationscodes`.
    #[serde(
        serialize_with = "schema_layouts::RowHkinf4Informationscodes::put",
        deserialize_with = "schema_layouts::RowHkinf4Informationscodes::required"
    )]
    pub informationscodes: schema_layouts::InformationscodesV1,
    /// Table field `adresse`.
    #[serde(
        serialize_with = "schema_layouts::RowHkgam4Adresse::maybe",
        deserialize_with = "schema_layouts::RowHkgam4Adresse::optional"
    )]
    pub adresse: Option<schema_layouts::AdresseV2>,
}

/// Decoded `Hkipe1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkipe1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkipe2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkipe2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `umwandlung_nach_sepaueberweisung_zulaessig`.
    pub umwandlung_nach_sepaueberweisung_zulaessig: Option<bool>,
}

/// Decoded `Hkipm1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkipm1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkipm2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkipm2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `umwandlung_nach_sepaueberweisung_zulaessig`.
    pub umwandlung_nach_sepaueberweisung_zulaessig: Option<bool>,
}

/// Decoded `Hkips1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkips1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

catalog_layouts! {
    reference = false;
    Hkipz1, "HKIPZ", 1, catalog_sepa::Order;
}

/// Decoded `Hkipz2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkipz2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
    /// Table field `umwandlung_nach_sepaueberweisung_zulaessig`.
    pub umwandlung_nach_sepaueberweisung_zulaessig: Option<bool>,
}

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

/// Decoded `Hkiss1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkiss1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `unterstuetze_payment_status_reports`.
    #[serde(
        serialize_with = "schema_layouts::RowHkiss1UnterstuetzePaymentStatusReports::put",
        deserialize_with = "schema_layouts::RowHkiss1UnterstuetzePaymentStatusReports::required"
    )]
    pub unterstuetze_payment_status_reports: schema_layouts::UnterstuetzePaymentStatusReportsV1,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
}

/// Decoded `Hkkaa1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkaa1 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dokumentid: Option<String>,
    /// Table field `formattyp`.
    #[serde(
        serialize_with = "schema_layouts::RowHikaa1Formattyp::maybe",
        deserialize_with = "schema_layouts::RowHikaa1Formattyp::optional"
    )]
    pub formattyp: Option<String>,
    /// Table field `alle_dokumente`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub alle_dokumente: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkkaa2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkaa2 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dokumentid: Option<String>,
    /// Table field `formattyp`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional"
    )]
    pub formattyp: Option<String>,
    /// Table field `alle_dokumente`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub alle_dokumente: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkkan6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkan6 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

business_transactions_hk! {
    Hkkan7(Inquiry) = ("HKKAN", 7);
}

/// Decoded `Hkkas2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkas2 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `kartenart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub kartenart: u64,
    /// Table field `kartennummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required"
    )]
    pub kartennummer: String,
    /// Table field `kartenfolgenummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kartenfolgenummer: Option<String>,
    /// Table field `name_karteninhaber`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub name_karteninhaber: Option<String>,
    /// Table field `gueltig_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub gueltig_bis: Option<jiff::civil::Date>,
}

/// Decoded `Hkkau1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkau1 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkkau2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkau2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkkau3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkau3 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkkaz6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkaz6 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

business_transactions_hk! {
    Hkkaz7(PeriodInquiry) = ("HKKAZ", 7);
}

/// Decoded `Hkkdd1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkdd1 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
}

/// Decoded `Hkkdm5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkdm5 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub kontoverbindung_auftraggeber: Option<crate::field::NationalAccount>,
    /// Table field `freitextmeldung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Bemerkungen::put",
        deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::required"
    )]
    pub freitextmeldung: String,
    /// Table field `betreff`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub betreff: Option<String>,
    /// Table field `empfaengerangaben`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub empfaengerangaben: Option<String>,
}

/// Decoded `Hkkia4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkia4 {
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkkif2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkkif2 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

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
#[derive(Clone, Debug, Eq, PartialEq)]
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

/// Decoded `Hknea2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hknea2 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `filter_neuemissionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHknea2FilterNeuemissionen::maybe",
        deserialize_with = "schema_layouts::RowHknea2FilterNeuemissionen::optional"
    )]
    pub filter_neuemissionen: Option<schema_layouts::FilterNeuemissionenV1>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hknez2` table.
pub struct Hknez2 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `beguenstigter`.
    pub beguenstigter: Option<schema_layouts::AdresseV2>,
    /// Table field `geburtsdatum_beguenstigter`.
    pub geburtsdatum_beguenstigter: Option<jiff::civil::Date>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<crate::field::NationalAccount>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hknez3` table.
pub struct Hknez3 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `beguenstigter`.
    pub beguenstigter: Option<schema_layouts::AdresseV2>,
    /// Table field `geburtsdatum_beguenstigter`.
    pub geburtsdatum_beguenstigter: Option<jiff::civil::Date>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `priipsidentifikation`.
    pub priipsidentifikation: Option<String>,
    /// Table field `link_kid_wai`.
    pub link_kid_wai: Option<String>,
    /// Table field `versionsnummer_link_kid_wai`.
    pub versionsnummer_link_kid_wai: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    pub aufsetzpunkt: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkoan2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkoan2 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkoan3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkoan3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `nur_selbst_erteilte_auftraege`.
    pub nur_selbst_erteilte_auftraege: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkoan4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkoan4 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `nur_selbst_erteilte_auftraege`.
    pub nur_selbst_erteilte_auftraege: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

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

/// Decoded `Hkpba1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpba1 {
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkpcr1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpcr1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `tpp_name`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub tpp_name: String,
    /// Table field `eidasregistrierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub eidasregistrierung: String,
    /// Table field `piispkartennummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub piispkartennummer: String,
    /// Table field `piispkartenproduktbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub piispkartenproduktbezeichnung: Option<String>,
}

/// Decoded `Hkpcr2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpcr2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `tpp_name`.
    #[serde(
        serialize_with = "schema_layouts::RowHkpcr2TppName::put",
        deserialize_with = "schema_layouts::RowHkpcr2TppName::required"
    )]
    pub tpp_name: String,
    /// Table field `eidasregistrierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub eidasregistrierung: String,
    /// Table field `piispkartennummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub piispkartennummer: Option<String>,
    /// Table field `piispkartenproduktbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub piispkartenproduktbezeichnung: Option<String>,
}

/// Decoded `Hkpka1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpka1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `zugang_ueber_drittdienstleister_moeglich`.
    pub zugang_ueber_drittdienstleister_moeglich: Option<bool>,
    /// Table field `anzahl_tage_ohne_sca`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::maybe",
        deserialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::optional"
    )]
    pub anzahl_tage_ohne_sca: Option<u64>,
    /// Table field `anzahl_unbedienter_abrufe_pro_tag`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1AnzahlUnbedienterAbrufeProTag::maybe",
        deserialize_with = "schema_layouts::RowHipkb1AnzahlUnbedienterAbrufeProTag::optional"
    )]
    pub anzahl_unbedienter_abrufe_pro_tag: Option<u64>,
    /// Table field `whitelist_verwenden`.
    pub whitelist_verwenden: Option<bool>,
    /// Table field `zahlung_an_sich_selbst`.
    pub zahlung_an_sich_selbst: Option<bool>,
    /// Table field `maximaler_kleinbetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::maybe",
        deserialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::optional"
    )]
    pub maximaler_kleinbetrag: Option<u64>,
    /// Table field `summe_kleinbetragszahlungen_in_folge`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::maybe",
        deserialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::optional"
    )]
    pub summe_kleinbetragszahlungen_in_folge: Option<u64>,
    /// Table field `anzahl_kleinbetragszahlungen_in_folge`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::maybe",
        deserialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::optional"
    )]
    pub anzahl_kleinbetragszahlungen_in_folge: Option<u64>,
    /// Table field `tra_verwenden`.
    pub tra_verwenden: Option<bool>,
    /// Table field `maximaler_betrag_gemaess_tra`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1MaximalerBetragGemaessTra::maybe",
        deserialize_with = "schema_layouts::RowHipkb1MaximalerBetragGemaessTra::optional"
    )]
    pub maximaler_betrag_gemaess_tra: Option<u64>,
    /// Table field `sca_ausnahmen_verwenden`.
    pub sca_ausnahmen_verwenden: Option<bool>,
}

/// Decoded `Hkpka2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpka2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `scaausnahmen_verwenden_fuer_kontozugriff`.
    pub scaausnahmen_verwenden_fuer_kontozugriff: Option<bool>,
    /// Table field `anzahl_tage_ohne_sca`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::maybe",
        deserialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::optional"
    )]
    pub anzahl_tage_ohne_sca: Option<u64>,
    /// Table field `status_whitelist_zahlungsempfaengerkonten`.
    #[serde(
        serialize_with = "schema_layouts::RowHkpka2StatusWhitelistZahlungsempfaengerkonten::maybe",
        deserialize_with = "schema_layouts::RowHkpka2StatusWhitelistZahlungsempfaengerkonten::optional"
    )]
    pub status_whitelist_zahlungsempfaengerkonten: Option<String>,
    /// Table field `zahlung_an_sich_selbst`.
    pub zahlung_an_sich_selbst: Option<bool>,
    /// Table field `scaausnahmen_verwenden_fuer_kleinbetragszahlungen`.
    pub scaausnahmen_verwenden_fuer_kleinbetragszahlungen: Option<bool>,
    /// Table field `maximaler_kleinbetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::maybe",
        deserialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::optional"
    )]
    pub maximaler_kleinbetrag: Option<u64>,
    /// Table field `summe_kleinbetragszahlungen_in_folge`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::maybe",
        deserialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::optional"
    )]
    pub summe_kleinbetragszahlungen_in_folge: Option<u64>,
    /// Table field `anzahl_kleinbetragszahlungen_in_folge`.
    #[serde(
        serialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::maybe",
        deserialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::optional"
    )]
    pub anzahl_kleinbetragszahlungen_in_folge: Option<u64>,
}

/// Decoded `Hkpkb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpkb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
}

/// Decoded `Hkpkb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpkb2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
}

/// Decoded `Hkpks1` table.
pub struct Hkpks1 {
    /// Table field `sachgebietsindex`.
    pub sachgebietsindex: Option<u64>,
    /// Table field `dokumentid`.
    pub dokumentid: Option<String>,
    /// Table field `betrefftext`.
    pub betrefftext: String,
    /// Table field `konversation`.
    pub konversation: schema_layouts::KonversationV1,
    /// Table field `kontaktartindex`.
    pub kontaktartindex: Vec<u64>,
    /// Table field `dateiname`.
    pub dateiname: Option<String>,
}

/// Decoded `Hkpna1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpna1 {
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkpnl1` table.
pub struct Hkpnl1 {
    /// Table field `dokumentid`.
    pub dokumentid: Vec<String>,
}

/// Decoded `Hkpof1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpof1 {
    /// Table field `nachrichtentyp`.
    #[serde(
        serialize_with = "schema_layouts::RowHkpof1Nachrichtentyp::maybe",
        deserialize_with = "schema_layouts::RowHkpof1Nachrichtentyp::optional"
    )]
    pub nachrichtentyp: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkppb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkppb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkppd1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkppd1 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `mobilfunkprovider`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub mobilfunkprovider: u64,
    /// Table field `mobilfunknummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub mobilfunknummer: String,
    /// Table field `ladebetrag_prepaid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub ladebetrag_prepaid: crate::field::Amount,
}

/// Decoded `Hkppd2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkppd2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `mobilfunkprovider`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub mobilfunkprovider: u64,
    /// Table field `mobilfunknummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub mobilfunknummer: String,
    /// Table field `ladebetrag_prepaid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub ladebetrag_prepaid: crate::field::Amount,
}

/// Decoded `Hkppe1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkppe1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `mobilfunkprovider`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub mobilfunkprovider: u64,
    /// Table field `mobilfunknummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub mobilfunknummer: String,
    /// Table field `ladebetrag_prepaid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required"
    )]
    pub ladebetrag_prepaid: crate::field::Amount,
    /// Table field `dauerauftragdetails`.
    #[serde(
        serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put",
        deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required"
    )]
    pub dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
}

/// Decoded `Hkppl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkppl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `ausfuehrungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
}

/// Requests a page of registered products.
#[derive(Clone, Debug, Default, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkprb1 {
    /// Maximum entries, only if the bank permits this request parameter.
    #[serde(with = "crate::field::extensions::fields::PageSize")]
    pub max_entries: Option<u16>,
    /// Continuation point previously returned by the bank.
    #[serde(with = "crate::field::extensions::fields::OptionalText::<35>")]
    pub continuation: Option<String>,
}

/// Requests removal of a named installation.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkprl1 {
    /// Name of the registered customer system to remove.
    #[serde(with = "crate::field::extensions::fields::Bounded::<32>")]
    pub system_name: String,
}

/// Requests status entries within optional date and pagination limits.
#[derive(Clone, Debug, Default, Eq, PartialEq, ::serde::Deserialize)]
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

/// Decoded `Hkpvb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpvb1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `alle_konten`.
    pub alle_konten: Option<bool>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkpvb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpvb2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `alle_konten`.
    pub alle_konten: Option<bool>,
    /// Table field `tpprolle`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvb1Tpprolle::maybe",
        deserialize_with = "schema_layouts::RowHipvb1Tpprolle::optional"
    )]
    pub tpprolle: Option<crate::field::schema::codes::ThirdPartyRole>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkpvl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpvl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `tpp_name`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub tpp_name: String,
    /// Table field `eidasregistrierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub eidasregistrierung: String,
    /// Table field `tpprolle`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvb1Tpprolle::put",
        deserialize_with = "schema_layouts::RowHipvb1Tpprolle::required"
    )]
    pub tpprolle: crate::field::schema::codes::ThirdPartyRole,
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub technische_kennung: Option<String>,
    /// Table field `nur_abonnement_widerrufen`.
    pub nur_abonnement_widerrufen: Option<bool>,
}

/// Decoded `Hkpvl2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpvl2 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `tpp_name`.
    #[serde(
        serialize_with = "schema_layouts::RowHkpcr2TppName::put",
        deserialize_with = "schema_layouts::RowHkpcr2TppName::required"
    )]
    pub tpp_name: String,
    /// Table field `eidasregistrierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub eidasregistrierung: String,
    /// Table field `tpprolle`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvb1Tpprolle::put",
        deserialize_with = "schema_layouts::RowHipvb1Tpprolle::required"
    )]
    pub tpprolle: crate::field::schema::codes::ThirdPartyRole,
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub technische_kennung: Option<String>,
    /// Table field `information_aisp`.
    #[serde(
        serialize_with = "schema_layouts::RowHkpvl2InformationAisp::maybe",
        deserialize_with = "schema_layouts::RowHkpvl2InformationAisp::optional"
    )]
    pub information_aisp: Option<schema_layouts::InformationAispV1>,
    /// Table field `information_piisp`.
    #[serde(
        serialize_with = "schema_layouts::RowHkpvl2InformationPiisp::maybe",
        deserialize_with = "schema_layouts::RowHkpvl2InformationPiisp::optional"
    )]
    pub information_piisp: Option<schema_layouts::InformationPiispV1>,
}

/// Decoded `Hkpwa1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwa1 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub technische_kennung: String,
    /// Table field `name_whitelisteintrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub name_whitelisteintrag: Option<String>,
    /// Table field `sepaname_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub sepaname_beguenstigter: Option<String>,
    /// Table field `kontoverbindung_international_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_beguenstigter:
        Option<schema_layouts::KontoverbindungInternationalV1>,
}

/// Decoded `Hkpwa2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwa2 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub technische_kennung: String,
    /// Table field `name_whitelisteintrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub name_whitelisteintrag: Option<String>,
    /// Table field `sepaname_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub sepaname_beguenstigter: Option<String>,
    /// Table field `kontoverbindung_international_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_beguenstigter:
        Option<schema_layouts::KontoverbindungInternationalV1>,
}

/// Decoded `Hkpwb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwb1 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkpwb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwb2 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkpwe1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwe1 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `name_whitelisteintrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub name_whitelisteintrag: String,
    /// Table field `sepaname_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub sepaname_beguenstigter: String,
    /// Table field `kontoverbindung_international_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international_beguenstigter: schema_layouts::KontoverbindungInternationalV1,
}

/// Decoded `Hkpwe2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwe2 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `name_whitelisteintrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub name_whitelisteintrag: String,
    /// Table field `sepaname_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub sepaname_beguenstigter: String,
    /// Table field `kontoverbindung_international_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international_beguenstigter: schema_layouts::KontoverbindungInternationalV1,
}

/// Decoded `Hkpwl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpwl1 {
    /// Table field `kontoverbindung_international_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_auftraggeber:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub technische_kennung: String,
    /// Table field `name_whitelisteintrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub name_whitelisteintrag: Option<String>,
    /// Table field `sepaname_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional"
    )]
    pub sepaname_beguenstigter: Option<String>,
    /// Table field `kontoverbindung_international_beguenstigter`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub kontoverbindung_international_beguenstigter:
        Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `alle_eintraege`.
    pub alle_eintraege: Option<bool>,
}

/// Decoded `Hkqtg1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkqtg1 {
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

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
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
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

impl crate::segments::SegmentPayload for Hksal6 {
    const TYPE: &'static str = "HKSAL";
    const VERSION: u16 = 6;
}

/// Requests balance information for the given account or all accounts.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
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

impl crate::segments::SegmentPayload for Hksal7 {
    const TYPE: &'static str = "HKSAL";
    const VERSION: u16 = 7;
}

/// Requests balance information for the given account or all accounts.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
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

impl crate::segments::SegmentPayload for Hksal8 {
    const TYPE: &'static str = "HKSAL";
    const VERSION: u16 = 8;
}

/// Decoded `Hkscc1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkscc1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `summenfeld`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub summenfeld: Option<crate::field::Amount>,
    /// Table field `sepa_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub sepa_pain_message: Vec<u8>,
}

/// Decoded `Hkspa1` table.
pub struct Hkspa1 {
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
}

/// Decoded `Hkspa2` table.
pub struct Hkspa2 {
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
    /// Table field `maximale_anzahl_eintraege`.
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkspa3` table.
pub struct Hkspa3 {
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
    /// Table field `maximale_anzahl_eintraege`.
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hksrb2` table.
pub struct Hksrb2 {
    /// Table field `kontoverbindung_auftraggeber`.
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `produktart_sorten_reiseschecks`.
    pub produktart_sorten_reiseschecks: String,
    /// Table field `konditionenversion`.
    pub konditionenversion: Option<String>,
    /// Table field `auslieferungsart`.
    pub auslieferungsart: Option<String>,
    /// Table field `abweichende_lieferadresse`.
    pub abweichende_lieferadresse: Option<schema_layouts::AdresseV2>,
    /// Table field `abweichende_geschaeftsstelle`.
    pub abweichende_geschaeftsstelle: Option<String>,
    /// Table field `gewuenschtes_ausfuehrungsdatum`.
    pub gewuenschtes_ausfuehrungsdatum: Option<jiff::civil::Date>,
    /// Table field `bestellung`.
    pub bestellung: Vec<schema_layouts::BestellungV2>,
}

/// Decoded `Hksrk2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hksrk2 {
    /// Table field `produktart_sorten_reiseschecks`.
    #[serde(
        serialize_with = "schema_layouts::RowHkaom2Kostentraeger::put",
        deserialize_with = "schema_layouts::RowHkaom2Kostentraeger::required"
    )]
    pub produktart_sorten_reiseschecks: String,
    /// Table field `fremdwaehrung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::optional"
    )]
    pub fremdwaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `abrechnungswaehrung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required"
    )]
    pub abrechnungswaehrung: crate::field::CurrencyCode,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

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

/// Decoded `Hkssr1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkssr1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `von_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub von_datum: Option<jiff::civil::Date>,
    /// Table field `bis_datum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bis_datum: Option<jiff::civil::Date>,
    /// Table field `unterstuetzte_sepa_pain_messages`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::put",
        deserialize_with = "schema_layouts::RowHkbbs1UnterstuetzteSepaPainMessages::required"
    )]
    pub unterstuetzte_sepa_pain_messages: schema_layouts::UnterstuetzteSepaPainMessagesV1,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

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

/// Decoded `Hkszt1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkszt1 {}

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

/// Decoded `Hktmv3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hktmv3 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `terminwunsch`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub terminwunsch: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `geschaeftsstelle`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub geschaeftsstelle: Option<String>,
    /// Table field `kundenberater`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub kundenberater: Option<String>,
    /// Table field `telefonnummer_fuer_bestaetigung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub telefonnummer_fuer_bestaetigung: Option<String>,
    /// Table field `informationscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHktmv3Informationscode::maybe",
        deserialize_with = "schema_layouts::RowHktmv3Informationscode::optional"
    )]
    pub informationscode: Option<String>,
    /// Table field `thema`.
    #[serde(
        serialize_with = "schema_layouts::RowHktmv3Thema::maybe",
        deserialize_with = "schema_layouts::RowHktmv3Thema::optional"
    )]
    pub thema: Option<String>,
}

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

/// Decoded `Hkvdb3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkvdb3 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `auslieferung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::put",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::required"
    )]
    pub auslieferung: String,
    /// Table field `formularcode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub formularcode: u64,
    /// Table field `gewuenschte_anzahl`.
    #[serde(
        serialize_with = "schema_layouts::RowHkvdb3GewuenschteAnzahl::maybe",
        deserialize_with = "schema_layouts::RowHkvdb3GewuenschteAnzahl::optional"
    )]
    pub gewuenschte_anzahl: Option<u64>,
    /// Table field `adressaufdruck`.
    pub adressaufdruck: Option<bool>,
    /// Table field `adresse`.
    #[serde(
        serialize_with = "schema_layouts::RowHkgam4Adresse::maybe",
        deserialize_with = "schema_layouts::RowHkgam4Adresse::optional"
    )]
    pub adresse: Option<schema_layouts::AdresseV2>,
}

/// Decoded `Hkvmk1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkvmk1 {
    /// Table field `kontoverbindung_auftraggeber`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub kontoverbindung_auftraggeber: crate::field::NationalAccount,
    /// Table field `alle_konten`.
    pub alle_konten: bool,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Opts out of verification for an eligible batch payment.
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkvoo1;

/// Confirms the verification result for the accompanying payment order.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hkvpa1 {
    /// Identifier from the corresponding bank result.
    #[serde(with = "crate::field::extensions::binary")]
    pub vop_id: Vec<u8>,
}

/// Requests verification or retrieves the next page of a pending result.
#[derive(Clone, Debug, Eq, PartialEq)]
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

/// Decoded `Hkwdu5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwdu5 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::optional"
    )]
    pub wertpapierreferenz: Option<schema_layouts::WertpapierreferenzV2>,
    /// Table field `zeitraum_von`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_von: Option<jiff::civil::Date>,
    /// Table field `zeitraum_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_bis: Option<jiff::civil::Date>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwek1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwek1 {
    /// Table field `ergebnis_kundeninteraktion`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwek1ErgebnisKundeninteraktion::put",
        deserialize_with = "schema_layouts::RowHkwek1ErgebnisKundeninteraktion::required"
    )]
    pub ergebnis_kundeninteraktion: crate::field::schema::codes::CustomerDecision,
    /// Table field `bestaetigungstext`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::optional"
    )]
    pub bestaetigungstext: Option<String>,
    /// Table field `bestaetigungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub bestaetigungscode: Option<Vec<u8>>,
    /// Table field `auftragsreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auftragsreferenz: Option<String>,
}

/// Decoded `Hkwfo2` table.
pub struct Hkwfo2 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<crate::field::NationalAccount>,
    /// Table field `wiederanlagerabatt`.
    pub wiederanlagerabatt: Option<bool>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwfo3` table.
pub struct Hkwfo3 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `wiederanlagerabatt`.
    pub wiederanlagerabatt: Option<bool>,
    /// Table field `priipsidentifikation`.
    pub priipsidentifikation: Option<String>,
    /// Table field `link_kid_wai`.
    pub link_kid_wai: Option<String>,
    /// Table field `versionsnummer_link_kid_wai`.
    pub versionsnummer_link_kid_wai: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    pub aufsetzpunkt: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwfp3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwfp3 {
    /// Table field `wertpapiergruppe_text`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub wertpapiergruppe_text: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwoa3` table.
pub struct Hkwoa3 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `art_des_limits`.
    pub art_des_limits: Option<String>,
    /// Table field `preislimit`.
    pub preislimit: Option<crate::field::Amount>,
    /// Table field `prozentlimit`.
    pub prozentlimit: Option<crate::field::Decimal>,
    /// Table field `art_des_zeitlimits`.
    pub art_des_zeitlimits: Option<String>,
    /// Table field `zeitlimit`.
    pub zeitlimit: Option<jiff::civil::Date>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<crate::field::NationalAccount>,
    /// Table field `nominale`.
    pub nominale: Option<crate::field::Decimal>,
    /// Table field `telefon`.
    pub telefon: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwoh3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwoh3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwpd6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwpd6 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `waehrung_der_depotaufstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::optional"
    )]
    pub waehrung_der_depotaufstellung: Option<crate::field::CurrencyCode>,
    /// Table field `kursqualitaet`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kursqualitaet: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwph3` table.
pub struct Hkwph3 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwpi3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwpi3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
}

/// Decoded `Hkwpk3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwpk3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::optional"
    )]
    pub wertpapierreferenz: Option<schema_layouts::WertpapierreferenzV2>,
    /// Table field `boersenplatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpk3Boersenplatz::maybe",
        deserialize_with = "schema_layouts::RowHiwpk3Boersenplatz::optional"
    )]
    pub boersenplatz: Option<String>,
    /// Table field `kurspaket`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kurspaket: Option<String>,
    /// Table field `kursqualitaet`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub kursqualitaet: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwpo3` table.
pub struct Hkwpo3 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<crate::field::NationalAccount>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwpo4` table.
pub struct Hkwpo4 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwpo5` table.
pub struct Hkwpo5 {
    /// Table field `depot`.
    pub depot: crate::field::NationalAccount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorder`.
    pub wertpapierorder: Option<Vec<u8>>,
    /// Table field `verrechnungskonto`.
    pub verrechnungskonto: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `priipsidentifikation`.
    pub priipsidentifikation: Option<String>,
    /// Table field `link_kid_wai`.
    pub link_kid_wai: Option<String>,
    /// Table field `versionsnummer_link_kid_wai`.
    pub versionsnummer_link_kid_wai: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    pub aufsetzpunkt: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwpr3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwpr3 {
    /// Table field `wertpapierbezeichnung_suchbegriff`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub wertpapierbezeichnung_suchbegriff: Option<String>,
    /// Table field `region`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwpr3Region::put",
        deserialize_with = "schema_layouts::RowHkwpr3Region::required"
    )]
    pub region: String,
    /// Table field `wertpapiergruppen`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwpr3Wertpapiergruppen::maybe",
        deserialize_with = "schema_layouts::RowHkwpr3Wertpapiergruppen::optional"
    )]
    pub wertpapiergruppen: Option<schema_layouts::WertpapiergruppenV1>,
    /// Table field `nur_standardangebot`.
    pub nur_standardangebot: bool,
    /// Table field `nur_neuemissionen`.
    pub nur_neuemissionen: bool,
    /// Table field `boersenplatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpk3Boersenplatz::maybe",
        deserialize_with = "schema_layouts::RowHiwpk3Boersenplatz::optional"
    )]
    pub boersenplatz: Option<String>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwps3` table.
pub struct Hkwps3 {
    /// Table field `depot`.
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `referenz_auf_wichtige_informationen`.
    pub referenz_auf_wichtige_informationen:
        Vec<schema_layouts::ReferenzAufWichtigeInformationenV2>,
}

/// Decoded `Hkwsd3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwsd3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
}

/// Decoded `Hkwsd4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwsd4 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
}

/// Decoded `Hkwsd5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwsd5 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `kennzeichen_kauf_verkauf_tausch`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwsd5KennzeichenKaufVerkaufTausch::maybe",
        deserialize_with = "schema_layouts::RowHkwsd5KennzeichenKaufVerkaufTausch::optional"
    )]
    pub kennzeichen_kauf_verkauf_tausch: Option<String>,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
}

/// Decoded `Hkwso3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwso3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `weitere_informationen_gewuenscht`.
    pub weitere_informationen_gewuenscht: bool,
    /// Table field `nur_selbst_erteilte_auftraege`.
    pub nur_selbst_erteilte_auftraege: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `zeitraum_von`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_von: Option<jiff::civil::Date>,
    /// Table field `zeitraum_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_bis: Option<jiff::civil::Date>,
    /// Table field `auftragsfilter`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwso3Auftragsfilter::maybe",
        deserialize_with = "schema_layouts::RowHkwso3Auftragsfilter::optional"
    )]
    pub auftragsfilter: Option<schema_layouts::AuftragsfilterV3>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwso4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwso4 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `orderauskunft_gewuenscht`.
    pub orderauskunft_gewuenscht: Option<bool>,
    /// Table field `weitere_informationen_gewuenscht`.
    pub weitere_informationen_gewuenscht: bool,
    /// Table field `nur_selbst_erteilte_auftraege`.
    pub nur_selbst_erteilte_auftraege: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `zeitraum_von`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_von: Option<jiff::civil::Date>,
    /// Table field `zeitraum_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_bis: Option<jiff::civil::Date>,
    /// Table field `auftragsfilter`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwso3Auftragsfilter::maybe",
        deserialize_with = "schema_layouts::RowHkwso3Auftragsfilter::optional"
    )]
    pub auftragsfilter: Option<schema_layouts::AuftragsfilterV3>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkwso5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkwso5 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `alle_depots`.
    pub alle_depots: bool,
    /// Table field `orderauskunft_gewuenscht`.
    pub orderauskunft_gewuenscht: Option<bool>,
    /// Table field `weitere_informationen_gewuenscht`.
    pub weitere_informationen_gewuenscht: bool,
    /// Table field `nur_selbst_erteilte_auftraege`.
    pub nur_selbst_erteilte_auftraege: bool,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub ordernummer: Option<String>,
    /// Table field `zeitraum_von`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_von: Option<jiff::civil::Date>,
    /// Table field `zeitraum_bis`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub zeitraum_bis: Option<jiff::civil::Date>,
    /// Table field `auftragsfilter_v4`.
    #[serde(
        serialize_with = "schema_layouts::RowHkwso5AuftragsfilterV4::maybe",
        deserialize_with = "schema_layouts::RowHkwso5AuftragsfilterV4::optional"
    )]
    pub auftragsfilter_v4: Option<schema_layouts::AuftragsfilterV4>,
    /// Table field `maximale_anzahl_eintraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::maybe",
        deserialize_with = "schema_layouts::RowHkbaz1MaximaleAnzahlEintraege::optional"
    )]
    pub maximale_anzahl_eintraege: Option<u64>,
    /// Table field `aufsetzpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub aufsetzpunkt: Option<String>,
}

/// Decoded `Hkzda1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkzda1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `dateiinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHkzda1Dateiinformation::put",
        deserialize_with = "schema_layouts::RowHkzda1Dateiinformation::required"
    )]
    pub dateiinformation: schema_layouts::DateiinformationV3,
}

/// Decoded `Hkzdf1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkzdf1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `dateiinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHkzda1Dateiinformation::put",
        deserialize_with = "schema_layouts::RowHkzda1Dateiinformation::required"
    )]
    pub dateiinformation: schema_layouts::DateiinformationV3,
}

/// Decoded `Hkzdl1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkzdl1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `dateiinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHkzda1Dateiinformation::put",
        deserialize_with = "schema_layouts::RowHkzda1Dateiinformation::required"
    )]
    pub dateiinformation: schema_layouts::DateiinformationV3,
}
