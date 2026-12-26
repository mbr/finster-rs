//! Concrete `HI` segment payloads.

/// Defines a response carrying booked and optional pending transactions.
macro_rules! business_statement_documents {
    ($name:ident, $id:literal, $version:literal) => {
        #[doc = concat!("Statement documents for `", $id, ":", stringify!($version), "`.")]
        #[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        pub struct $name {
            /// Booked transactions in MT 940 format.
            #[serde(
                serialize_with = "crate::field::business::binary::serialize_document",
                deserialize_with = "crate::field::business::binary::deserialize_document"
            )]
            pub booked: Vec<u8>,
            /// Pending transactions in MT 942 format, if supplied.
            #[serde(
                serialize_with = "crate::field::business::binary::serialize_pending",
                deserialize_with = "crate::field::business::binary::deserialize_pending"
            )]
            pub pending: Option<Vec<u8>>,
        }

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $version;
        }
    };
}

/// Defines a report with layout-specific rates, savings and optional fees.
macro_rules! business_kif_report {
    ($name:ident, $version:literal, $rates:ident, $extra:ty $(, $fees:ident)?) => {
        #[doc = concat!("Account information report, version ", stringify!($version), ".")]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Contract for the reported account.
            pub contract: crate::field::business::kif::Contract<
                crate::field::business::kif::$rates,
                crate::field::business::kif::details::Savings<$extra>,
            >,
            $(/// Reported charges.
            pub $fees: Vec<crate::field::business::kif::details::Fee>,)?
        }
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = "HIKIF";
            const VERSION: u16 = $version;
        }
    };
}

/// Binds each verified identifier/version pair to exactly one body type.
macro_rules! business_transactions_hi {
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

/// Defines a versioned turnover parameter segment.
macro_rules! business_turnover_parameters {
    ($name:ident, $code:literal, $version:literal) => {
        #[doc = concat!("`", $code, "` segment, version ", $version, ".")]
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name(
            #[doc = "Advertised turnover parameters."]
            pub  crate::field::business::settings::TurnoverParameters,
        );

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $code;
            const VERSION: u16 = $version;
        }
    };
}

/// Defines the body with three scalar DEGs and, when declared, one flag DEG.
macro_rules! catalog_parameter_struct {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common BPD prefix.
            pub common: $crate::field::job::JobParameters,
        }
    };
    ($(#[$doc:meta])* $name:ident $(, $field:ident)+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Common BPD prefix preceding the business-specific parameter DEG.
            pub common: $crate::field::job::JobParameters,
            $(#[doc = concat!("Parameter flag `", stringify!($field), "`.")]
            pub $field: bool,)+
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let (max, signatures, class) = self.common.into();
                (max, signatures, class, ($(self.$field,)+))
                    .serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (max, signatures, class, ($($field,)+)) =
                    ::serde::Deserialize::deserialize(deserializer)?;
                let common = $crate::field::job::JobParameters::new(max, signatures, class)
                    .map_err(::serde::de::Error::custom)?;
                Ok(Self { common, $($field,)+ })
            }
        }
    };
}

/// Defines concrete parameter payloads from verified schema tuples.
macro_rules! catalog_parameter_types {
    ($($name:ident, $id:literal, $ver:literal, {$($field:ident),*};)*) => {
        $(catalog_parameter_struct!(
            #[doc = concat!("Bank parameter body for `", $id, "` version ", stringify!($ver), ".")]
            $name $(, $field)*
        );
        impl $crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn accepts_reference(reference: Option<u16>) -> bool { reference.is_some() }
        }
        impl $name {
            /// Encodes the concrete parameter body with a checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, $crate::field::catalog::CatalogError> {
                $crate::field::catalog::encode(self, number, reference)
            }
        })*
    }
}

use crate::field::catalog::{retention as catalog_retention, turnover as catalog_turnover};

/// Defines a push BPD payload containing only the common bank parameters.
macro_rules! extension_push_common_bpd {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common bank job constraints.
            pub job: crate::field::job::JobParameters,
        }
    };
}

use crate::field::schema::layouts::{self as schema_layouts, FixedField as _};

/// Bridges variable-length media layouts to the positional Serde data model.
macro_rules! media_layout_serde {
    ($payload:ty) => {
        impl ::serde::Serialize for $payload {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                crate::field::security::media::layout::Layout::to_body(self)
                    .map_err(<S::Error as ::serde::ser::Error>::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $payload {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                <Self as crate::field::security::media::layout::Layout>::from_body(
                    ::serde::Deserialize::deserialize(deserializer)?,
                )
                .map_err(<D::Error as ::serde::de::Error>::custom)
            }
        }
    };
}

/// Defines inventory responses.
macro_rules! media_inventory_reply {
    ($reply:ident, $version:literal) => {
        /// Reports the parallel-use policy and matching media.
        pub struct $reply {
            /// Parallel-use code from the TAN-Einsatzoption dictionary entry.
            pub usage: u16,
            /// Zero to 99 media in wire order.
            pub entries: Vec<crate::field::security::media::medium::Medium>,
        }
        impl crate::field::security::media::layout::Layout for $reply {
            fn to_body(
                &self,
            ) -> Result<crate::serde::value::Body, crate::field::security::SecurityError> {
                crate::field::security::media::layout::inventory_body(
                    $version,
                    self.usage,
                    &self.entries,
                )
            }

            fn from_body(
                body: crate::serde::value::Body,
            ) -> Result<Self, crate::field::security::SecurityError> {
                let (usage, entries) =
                    crate::field::security::media::layout::inventory_entries($version, body)?;
                Ok(Self { usage, entries })
            }
        }
        media_layout_serde!($reply);
        impl crate::segments::SegmentPayload for $reply {
            const TYPE: &'static str = "HITAB";
            const VERSION: u16 = $version;
        }
    };
}

/// Defines bank parameters for inventory requests.
macro_rules! media_inventory_parameters {
    ($params:ident, $version:literal) => {
        /// Advertises limits for inventory requests.
        #[derive(::serde::Deserialize, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $params {
            /// Common business parameter fields.
            pub header: crate::field::job::JobParameters,
        }
        impl crate::segments::SegmentPayload for $params {
            const TYPE: &'static str = "HITABS";
            const VERSION: u16 = $version;
        }
    };
}

/// Defines parameter layouts with or without the connection requirements group.
macro_rules! mobile_parameters {
    ($ty:ident, $id:literal, $ver:literal $(, $requirements:ident)?) => {
        /// Describes the order constraints published by the bank.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Common order limits.
            pub header: crate::field::job::JobParameters,
            $(/// Connection-specific requirements.
            pub $requirements: crate::field::security::mobile::parameters::Requirements,)?
        }
        impl ::serde::Serialize for $ty {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let (orders, signatures, class) = self.header.into();
                (orders, signatures, class, $(self.$requirements,)?).serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (orders, signatures, class, $($requirements,)?) = ::serde::Deserialize::deserialize(deserializer)?;
                let header = crate::field::job::JobParameters::new(orders, signatures, class).map_err(<D::Error as ::serde::de::Error>::custom)?;
                Ok(Self { header, $($requirements,)? })
            }
        }
        impl crate::segments::SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
        }
    };
}

/// Defines a TAN advertisement whose method record width depends on its version.
macro_rules! tan_advertisement {
    ($name:ident, $version:literal) => {
        #[doc = concat!("Advertises bank authorization methods (`HITANS` version ", $version, ").")]
        #[derive(Debug, ::serde::Deserialize, Eq, PartialEq)]
        #[serde(try_from = "crate::serde::value::Body")]
        pub struct $name {
            /// Per-order parameter prefix.
            pub header: crate::field::job::JobParameters,
            /// Whether the one-step procedure is allowed.
            pub one_step: bool,
            /// Whether multiple TAN-requiring orders may appear in a message.
            pub multiple_orders: bool,
            /// Order hash algorithm code (0: none, 1: RIPEMD-160, 2: SHA-1).
            pub hash_algorithm: u16,
            /// Methods in bank-specified order.
            pub methods: Vec<crate::field::security::params::Method>,
        }

        impl TryFrom<crate::serde::value::Body> for $name {
            type Error = crate::field::security::SecurityError;

            fn try_from(body: crate::serde::value::Body) -> Result<Self, Self::Error> {
                let (header, parameters) =
                    crate::field::security::params::representation::split(&body)?;
                let mut fields =
                    crate::field::security::params::representation::Fields::new(parameters);
                let one_step = fields.flag()?;
                let multiple_orders = fields.flag()?;
                let hash_algorithm = fields.number()?;
                let methods = fields.methods($version == 7)?;
                crate::field::security::params::validate(hash_algorithm, &methods, $version == 7)?;
                Ok(Self {
                    header,
                    one_step,
                    multiple_orders,
                    hash_algorithm,
                    methods,
                })
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                crate::field::security::params::validate(
                    self.hash_algorithm,
                    &self.methods,
                    $version == 7,
                )
                .map_err(<S::Error as ::serde::ser::Error>::custom)?;
                crate::field::security::params::representation::body(
                    self.header,
                    self.one_step,
                    self.multiple_orders,
                    self.hash_algorithm,
                    &self.methods,
                    $version == 7,
                )
                .serialize(serializer)
            }
        }

        tan_parameter_layout!($name, $version);
    };
}

/// Defines a TAN payload with a fixed identifier, version and group limit.
macro_rules! tan_payload_hi {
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

/// Defines a bank parameter segment for a PIN management order.
macro_rules! pin_parameters {
    ($name:ident, $kind:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common business parameter fields.
            pub header: crate::field::job::JobParameters,
        }

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $kind;
            const VERSION: u16 = 1;
        }
    };
}

/// Defines a versioned TAN registration params.
macro_rules! tan_registration_params {
    ($params:ident, $v:ident) => {
        /// Describes the bank's TAN registration limits and requirements.
        pub struct $params {
            /// Common job parameters.
            pub job: $crate::field::job::JobParameters,
            /// Registration-specific settings.
            pub requirements: $crate::field::security::pintan::generator::Requirements,
        }

        impl ::serde::Serialize for $params {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                $crate::field::security::pintan::generator::parameters::serialize(
                    &self.job,
                    &self.requirements,
                    $crate::field::security::pintan::generator::Version::$v,
                    serializer,
                )
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $params {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let (job, requirements) =
                    $crate::field::security::pintan::generator::parameters::deserialize(
                        $crate::field::security::pintan::generator::Version::$v,
                        deserializer,
                    )?;
                Ok(Self { job, requirements })
            }
        }

        impl $crate::segments::SegmentPayload for $params {
            const TYPE: &'static str = "HITAUS";
            const VERSION: u16 = $crate::field::security::pintan::generator::Version::$v as u16;
        }
    };
}

catalog_parameter_types! {
    Hiadrs1, "HIADRS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiaoms2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2ParameterAuslandsueberweisungOhneMeldeteil::put", deserialize_with = "schema_layouts::RowHiaoms2ParameterAuslandsueberweisungOhneMeldeteil::required")] parameter_auslandsueberweisung_ohne_meldeteil: schema_layouts::ParameterAuslandsueberweisungOhneMeldeteilV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiape1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dokumentid: Option<String>,
);

catalog_parameter_types! {
    Hiapes1, "HIAPES", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiapn1,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::required")] bestaetigungstext: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] bestaetigungscode: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auftragsreferenz: Option<String>,
);

catalog_parameter_types! {
    Hiapns1, "HIAPNS", 1, {bestaetigungstext_strukturiert, willenserklaerung_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiaubs6,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::put", deserialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::required")] parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiaubs7,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::put", deserialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::required")] parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiaubs8,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::put", deserialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::required")] parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiaubs9,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::put", deserialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::required")] parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiazk2,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenart::put", deserialize_with = "schema_layouts::RowHiazk2Kartenart::required")] kartenart: u64,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] kartenbezeichnung: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::put", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required")] kartennummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kartenfolgenummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] name_karteninhaber: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_ab: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] gueltig_bis: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] kartenlimit: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Bemerkungen::maybe", deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::optional")] bemerkungen: Option<String>,
);

catalog_parameter_types! {
    Hiazks2, "HIAZKS", 2, {};
}

/// Bank acknowledgement of a native signature (`HIAZS:1`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hiazs1;

impl crate::segments::SegmentPayload for Hiazs1 {
    const TYPE: &'static str = "HIAZS";
    const VERSION: u16 = 1;
}

/// Alternative security procedures offered for particular orders (`HIAZSS:1`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hiazss1 {
    /// Bank limits for the parameterized transaction.
    pub header: crate::field::job::JobParameters,
    /// One compound transaction/version record per DE.
    pub transactions: Vec<String>,
}

/// One file reported in response to an `HKBAZ` request.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hibaz1 {
    /// Account containing the file.
    pub account: crate::field::business::sal::Account,
    /// Bank-assigned order identification.
    pub order_id: String,
    /// Payment file details.
    pub file: crate::field::business::baz::FileInfo,
    /// Existing signatures in wire order.
    pub present: [Option<crate::field::business::baz::Present>; 2],
    /// Outstanding signatures in wire order.
    pub missing: [Option<crate::field::business::baz::Missing>; 3],
}

impl crate::segments::SegmentPayload for Hibaz1 {
    const TYPE: &'static str = "HIBAZ";
    const VERSION: u16 = 1;
}

catalog_parameter_types! {
    Hibazs1, "HIBAZS", 1, {alle_konten_erlaubt, eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibbs1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    auftrag_loeschbar: Option<bool>,
    auftrag_aenderbar: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibbs2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs2Sepaccode::maybe", deserialize_with = "schema_layouts::RowHibbs2Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    auftrag_aenderbar: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::optional")] status_sepaauftrag: Option<String>,
);

catalog_parameter_types! {
    Hibbss1, "HIBBSS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibbss2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibbss2ParameterBestandTerminierterSepafirmeneinzellastschriften::put", deserialize_with = "schema_layouts::RowHibbss2ParameterBestandTerminierterSepafirmeneinzellastschriften::required")] parameter_bestand_terminierter_sepafirmeneinzellastschriften: schema_layouts::ParameterBestandTerminierterSepafirmeneinzellastschriftenV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibmb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] einreichungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] ausfuehrungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put", deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required")] anzahl_der_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] summe_der_betraege: crate::field::Amount,
);

catalog_parameter_types! {
    Hibmbs1, "HIBMBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

business_transactions_hi! {
    Hibme1(OrderReceipt) = ("HIBME", 1);
}

business_transactions_hi! {
    Hibme2(OrderReceipt) = ("HIBME", 2);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibmes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibmes1ParameterTerminierteSepafirmensammellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHibmes1ParameterTerminierteSepafirmensammellastschriftEinreichen::required")] parameter_terminierte_sepafirmensammellastschrift_einreichen: schema_layouts::ParameterTerminierteSepafirmensammellastschriftEinreichenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibmes2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibmes2ParameterTerminierteSepafirmensammellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHibmes2ParameterTerminierteSepafirmensammellastschriftEinreichen::required")] parameter_terminierte_sepafirmensammellastschrift_einreichen: schema_layouts::ParameterTerminierteSepafirmensammellastschriftEinreichenV2,
);

catalog_parameter_types! {
    Hibmls1, "HIBMLS", 1, {};
}

/// General bank parameters (`HIBPA:3`).
#[derive(Clone, Debug, Eq, PartialEq, ::serde::Deserialize)]
#[serde(try_from = "crate::field::administration::parameters::body::BankParameters")]
pub struct Hibpa3 {
    /// Revision of the bank parameter data.
    pub bpd_version: u16,
    /// Institution to which the parameters apply.
    pub bank: crate::field::BankId,
    /// Institution's display name.
    pub name: String,
    /// Maximum distinct business transaction types per message (zero: unlimited).
    pub max_transactions: u16,
    /// crate::field::administration::profiles::Supported language codes in transmission order.
    pub languages: Vec<u16>,
    /// crate::field::administration::profiles::Supported protocol versions in transmission order.
    pub versions: Vec<u16>,
    /// Maximum message size in kilobytes.
    pub max_message_size: Option<u16>,
    /// Earliest keep-alive in seconds.
    pub min_timeout: Option<u16>,
    /// Expected dialog timeout in seconds.
    pub max_timeout: Option<u16>,
}

impl crate::field::administration::NumberedPayload for Hibpa3 {}

impl crate::segments::SegmentPayload for Hibpa3 {
    const TYPE: &'static str = "HIBPA";
    const VERSION: u16 = 3;
}

business_transactions_hi! {
    Hibsa1(ChangedOrder) = ("HIBSA", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibsas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibsas1ParameterTerminierteSepafirmeneinzellastschriftAendern::put", deserialize_with = "schema_layouts::RowHibsas1ParameterTerminierteSepafirmeneinzellastschriftAendern::required")] parameter_terminierte_sepafirmeneinzellastschrift_aendern: schema_layouts::ParameterTerminierteSepafirmeneinzellastschriftAendernV1,
);

business_transactions_hi! {
    Hibse1(OrderReceipt) = ("HIBSE", 1);
}

business_transactions_hi! {
    Hibse2(OrderReceipt) = ("HIBSE", 2);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibses1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibses1ParameterTerminierteSepafirmeneinzellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHibses1ParameterTerminierteSepafirmeneinzellastschriftEinreichen::required")] parameter_terminierte_sepafirmeneinzellastschrift_einreichen: schema_layouts::ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibses2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibses2ParameterTerminierteSepafirmeneinzellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHibses2ParameterTerminierteSepafirmeneinzellastschriftEinreichen::required")] parameter_terminierte_sepafirmeneinzellastschrift_einreichen: schema_layouts::ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibsls1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibsls1ParameterLoeschungTerminierterSepafirmeneinzellastschriften::put", deserialize_with = "schema_layouts::RowHibsls1ParameterLoeschungTerminierterSepafirmeneinzellastschriften::required")] parameter_loeschung_terminierter_sepafirmeneinzellastschriften: schema_layouts::ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1,
);

catalog_parameter_types! {
    Hibvas1, "HIBVAS", 1, {offline_autorisierungslimit_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibvb1,
    #[serde(serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe", deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional")] redirect_url: Option<String>,
);

catalog_parameter_types! {
    Hibvbs1, "HIBVBS", 1, {};
}

catalog_parameter_types! {
    Hibvds1, "HIBVDS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibves1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibves1ParameterEpaymentvertragEntsperrenStatusAendern::put", deserialize_with = "schema_layouts::RowHibves1ParameterEpaymentvertragEntsperrenStatusAendern::required")] parameter_epaymentvertrag_entsperren_status_aendern: schema_layouts::ParameterEpaymentvertragEntsperrenStatusAendernV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibvp1,
    #[serde(serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe", deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional")] redirect_url: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibvps1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibvps1ParameterEpaymentvertragAenderungPasswort::put", deserialize_with = "schema_layouts::RowHibvps1ParameterEpaymentvertragAenderungPasswort::required")] parameter_epaymentvertrag_aenderung_passwort: schema_layouts::ParameterEpaymentvertragAenderungPasswortV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibvr1,
    #[serde(serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe", deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional")] redirect_url: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::optional")] bestaetigungstext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] bestaetigungscode: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auftragsreferenz: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibvrs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibvrs1ParameterEpaymentvertragRegistrierung::put", deserialize_with = "schema_layouts::RowHibvrs1ParameterEpaymentvertragRegistrierung::required")] parameter_epaymentvertrag_registrierung: schema_layouts::ParameterEpaymentvertragRegistrierungV1,
);

record!(Hibvs1,
    liste_epaymentreferenzkonten: Option<schema_layouts::ListeEpaymentreferenzkontenV1>,
    auswahlliste_moeglicher_epaymentreferenzkonten: Option<schema_layouts::AuswahllisteMoeglicherEpaymentreferenzkontenV1>,
    epaymentbenutzername: Option<String>,
    anrede: Option<String>,
    titel: Option<String>,
    vorname: Option<String>,
    name: Option<String>,
    geburtsdatum: Option<jiff::civil::Date>,
    lieferadresse: Option<schema_layouts::LieferadresseV1>,
    liste_emailadressen: Option<schema_layouts::ListeEmailadressenV1>,
    liste_telefonnummern: Option<schema_layouts::ListeTelefonnummernV1>,
    epaymentvertrag_registrieren: Option<bool>,
    epaymentvertrag_aendern: Option<bool>,
    epaymentvertrag_sperren: Option<bool>,
    epaymentvertrag_entsperren: Option<bool>,
    epaymentvertrag_deregistrieren: Option<bool>,
    epaymentstatus: Option<String>,
    sperre_bezahlfunktion: Option<bool>,
    epayment_zwei_faktor_authentifizierung_immer_nutzen: Option<bool>,
    zeitpunkt_der_anlage: Option<jiff::civil::Date>,
    datum_der_schliessung: Option<jiff::civil::Date>,
    offline_autorisierungslimit: Option<crate::field::Decimal>,
    epaymentpasswort: Option<String>,
    tanmediumliste: Vec<schema_layouts::TanmediumlisteV4>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hibvss1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHibvss1ParameterAbfrageEpaymentstatus::put", deserialize_with = "schema_layouts::RowHibvss1ParameterAbfrageEpaymentstatus::required")] parameter_abfrage_epaymentstatus: schema_layouts::ParameterAbfrageEpaymentstatusV1,
);

catalog_layouts! {
    reference = true;
    Hican1, "HICAN", 1, catalog_turnover::CamtReport;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicans7,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicans7ParameterKontoumsaetzeNeuCamt::put", deserialize_with = "schema_layouts::RowHicans7ParameterKontoumsaetzeNeuCamt::required")] parameter_kontoumsaetze_neu_camt: schema_layouts::ParameterKontoumsaetzeNeuCamtV1,
);

catalog_layouts! {
    reference = true;
    Hicaz1, "HICAZ", 1, catalog_turnover::CamtReport;
}

catalog_layouts! {
    reference = true;
    Hicazs1, "HICAZS", 1, catalog_turnover::CamtParameters;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiccms1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiccms1ParameterSepasammelueberweisung::put", deserialize_with = "schema_layouts::RowHiccms1ParameterSepasammelueberweisung::required")] parameter_sepasammelueberweisung: schema_layouts::ParameterSepasammelueberweisungV1,
);

catalog_parameter_types! {
    Hiccss1, "HICCSS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicda1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required")] dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
    #[serde(serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe", deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional")] aussetzung: Option<schema_layouts::AussetzungV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicdas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicdas1ParameterSepadauerauftragsaenderungsvormerkungen::put", deserialize_with = "schema_layouts::RowHicdas1ParameterSepadauerauftragsaenderungsvormerkungen::required")] parameter_sepadauerauftragsaenderungsvormerkungen: schema_layouts::ParameterSepadauerauftragsaenderungsvormerkungenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicdb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::put", deserialize_with = "schema_layouts::RowHicda1Dauerauftragdetails::required")] dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
    #[serde(serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe", deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional")] aussetzung: Option<schema_layouts::AussetzungV3>,
    auftrag_aenderbar: Option<bool>,
    auftrag_aussetzbar: Option<bool>,
    auftrag_loeschbar: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicdbs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicdbs1ParameterSepadauerauftragsbestand::put", deserialize_with = "schema_layouts::RowHicdbs1ParameterSepadauerauftragsbestand::required")] parameter_sepadauerauftragsbestand: schema_layouts::ParameterSepadauerauftragsbestandV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicde1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicdes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicdes1ParameterSepadauerauftragEinrichten::put", deserialize_with = "schema_layouts::RowHicdes1ParameterSepadauerauftragEinrichten::required")] parameter_sepadauerauftrag_einrichten: schema_layouts::ParameterSepadauerauftragEinrichtenV1,
);

catalog_layouts! {
    reference = true;
    Hicdls1, "HICDLS", 1, catalog_retention::Parameters<catalog_retention::SepaDeletion>;
}

business_transactions_hi! {
    Hicdn1(ChangedOrder) = ("HICDN", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicdns1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicdns1ParameterSepadauerauftragAendern::put", deserialize_with = "schema_layouts::RowHicdns1ParameterSepadauerauftragAendern::required")] parameter_sepadauerauftrag_aendern: schema_layouts::ParameterSepadauerauftragAendernV1,
);

business_transactions_hi! {
    Hicdu1(ChangedOrder) = ("HICDU", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicdus1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicdus1ParameterSepadauerauftragAussetzen::put", deserialize_with = "schema_layouts::RowHicdus1ParameterSepadauerauftragAussetzen::required")] parameter_sepadauerauftrag_aussetzen: schema_layouts::ParameterSepadauerauftragAussetzenV1,
);

/// Certificate-control parameters from the bank parameter data.
#[derive(Clone, Debug)]
pub struct Hicers1 {
    /// Common parameter limits.
    pub header: crate::field::job::JobParameters,
    /// Overrides the business operation's security class.
    pub priority: bool,
    /// Requires client-side validation and use of bank certificates.
    pub processing_required: bool,
    /// Restricts certificate types, in D, S, V order.
    pub kinds: Option<[bool; 3]>,
    /// Restricts the policy to these procedures; empty means unrestricted.
    pub procedures: Vec<crate::field::security::hbci::policy::Procedure>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicmb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] einreichungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] ausfuehrungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put", deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required")] anzahl_der_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] summe_der_betraege: crate::field::Amount,
);

catalog_parameter_types! {
    Hicmbs1, "HICMBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

business_transactions_hi! {
    Hicme1(OrderReceipt) = ("HICME", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicmes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicmes1ParameterTerminierteSepasammelueberweisungEinreichen::put", deserialize_with = "schema_layouts::RowHicmes1ParameterTerminierteSepasammelueberweisungEinreichen::required")] parameter_terminierte_sepasammelueberweisung_einreichen: schema_layouts::ParameterTerminierteSepasammelueberweisungEinreichenV1,
);

catalog_parameter_types! {
    Hicmls1, "HICMLS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicmus1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicmus1ParameterSammeleilzahlung::put", deserialize_with = "schema_layouts::RowHicmus1ParameterSammeleilzahlung::required")] parameter_sammeleilzahlung: schema_layouts::ParameterSammeleilzahlungV1,
);

business_transactions_hi! {
    Hicsa1(ChangedOrder) = ("HICSA", 1);
}

catalog_layouts! {
    reference = true;
    Hicsas1, "HICSAS", 1, catalog_retention::Parameters<catalog_retention::LeadTime>;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicsb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    auftrag_loeschbar: Option<bool>,
    auftrag_aenderbar: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicsb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs2Sepaccode::maybe", deserialize_with = "schema_layouts::RowHibbs2Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    auftrag_aenderbar: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::optional")] status_sepaauftrag: Option<String>,
);

catalog_parameter_types! {
    Hicsbs1, "HICSBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicsbs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicsbs2ParameterBestandTerminierterSepaueberweisungen::put", deserialize_with = "schema_layouts::RowHicsbs2ParameterBestandTerminierterSepaueberweisungen::required")] parameter_bestand_terminierter_sepaueberweisungen: schema_layouts::ParameterBestandTerminierterSepaueberweisungenV2,
);

business_transactions_hi! {
    Hicse1(OrderReceipt) = ("HICSE", 1);
}

catalog_layouts! {
    reference = true;
    Hicses1, "HICSES", 1, catalog_retention::Parameters<catalog_retention::LeadTime>;
}

catalog_parameter_types! {
    Hicsls1, "HICSLS", 1, {senden_der_auftragsdaten_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicsus1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicsus1ParameterEilzahlung::put", deserialize_with = "schema_layouts::RowHicsus1ParameterEilzahlung::required")] parameter_eilzahlung: schema_layouts::ParameterEilzahlungV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hictas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHictas1ParameterAusloesenVonCtransaktionen::put", deserialize_with = "schema_layouts::RowHictas1ParameterAusloesenVonCtransaktionen::required")] parameter_ausloesen_von_ctransaktionen: schema_layouts::ParameterAusloesenVonCtransaktionenV1,
);

record!(Hictd1,
    kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    sepa_descriptor: String,
    sepa_pain_message: Vec<u8>,
    auftragsidentifikation: String,
    informationen_zur_referenz: Vec<schema_layouts::InformationenZurReferenzV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hictds1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHictds1ParameterAuftragsdetailsFuerCtransaktionen::put", deserialize_with = "schema_layouts::RowHictds1ParameterAuftragsdetailsFuerCtransaktionen::required")] parameter_auftragsdetails_fuer_ctransaktionen: schema_layouts::ParameterAuftragsdetailsFuerCtransaktionenV1,
);

record!(Hicub1,
    kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    angaben_zu_empfaengerkonten: Vec<schema_layouts::AngabenZuEmpfaengerkontenV1>,
);

catalog_parameter_types! {
    Hicubs1, "HICUBS", 1, {eingabe_anzahl_eintraege_erlaubt};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicums1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHicums1ParameterSepaueberweisungAufEinEmpfaengerkonto::put", deserialize_with = "schema_layouts::RowHicums1ParameterSepaueberweisungAufEinEmpfaengerkonto::required")] parameter_sepaueberweisung_auf_ein_empfaengerkonto: schema_layouts::ParameterSepaueberweisungAufEinEmpfaengerkontoV1,
);

catalog_parameter_types! {
    Hicvas1, "HICVAS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hicvb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message_skeleton: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
);

catalog_parameter_types! {
    Hicvbs1, "HICVBS", 1, {eingabe_anzahl_eintraege_erlaubt};
}

business_transactions_hi! {
    Hicve1(OrderReceipt) = ("HICVE", 1);
}

catalog_parameter_types! {
    Hicves1, "HICVES", 1, {};
}

catalog_parameter_types! {
    Hicvls1, "HICVLS", 1, {senden_der_auftragsdaten_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidbs1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    auftrag_loeschbar: Option<bool>,
    auftrag_aenderbar: Option<bool>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidbs2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs2Sepaccode::maybe", deserialize_with = "schema_layouts::RowHibbs2Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    auftrag_aenderbar: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::optional")] status_sepaauftrag: Option<String>,
);

catalog_parameter_types! {
    Hidbss1, "HIDBSS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidbss2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidbss2ParameterBestandTerminierterSepaeinzellastschriften::put", deserialize_with = "schema_layouts::RowHidbss2ParameterBestandTerminierterSepaeinzellastschriften::required")] parameter_bestand_terminierter_sepaeinzellastschriften: schema_layouts::ParameterBestandTerminierterSepaeinzellastschriftenV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidda1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put", deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required")] sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
    #[serde(serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe", deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional")] aussetzung: Option<schema_layouts::AussetzungV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiddas1ParameterSepadauereinzellastschriftaenderungsvormerkungen::put", deserialize_with = "schema_layouts::RowHiddas1ParameterSepadauereinzellastschriftaenderungsvormerkungen::required")] parameter_sepadauereinzellastschriftaenderungsvormerkungen: schema_layouts::ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::put", deserialize_with = "schema_layouts::RowHidda1Sepadauereinzellastschriftdetails::required")] sepadauereinzellastschriftdetails: schema_layouts::SepadauereinzellastschriftdetailsV1,
    #[serde(serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe", deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional")] aussetzung: Option<schema_layouts::AussetzungV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddbs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiddbs1ParameterSepadauereinzellastschriftbestand::put", deserialize_with = "schema_layouts::RowHiddbs1ParameterSepadauereinzellastschriftbestand::required")] parameter_sepadauereinzellastschriftbestand: schema_layouts::ParameterSepadauereinzellastschriftbestandAbrufenV1,
);

business_transactions_hi! {
    Hidde1(OrderReceipt) = ("HIDDE", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiddes1ParameterSepadauereinzellastschriftEinrichten::put", deserialize_with = "schema_layouts::RowHiddes1ParameterSepadauereinzellastschriftEinrichten::required")] parameter_sepadauereinzellastschrift_einrichten: schema_layouts::ParameterSepadauereinzellastschriftEinrichtenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddls1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiddls1ParameterSepadauereinzellastschriftLoeschen::put", deserialize_with = "schema_layouts::RowHiddls1ParameterSepadauereinzellastschriftLoeschen::required")] parameter_sepadauereinzellastschrift_loeschen: schema_layouts::ParameterSepadauereinzellastschriftLoeschenV1,
);

business_transactions_hi! {
    Hiddn1(ChangedOrder) = ("HIDDN", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddns1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiddns1ParameterSepadauereinzellastschriftAendern::put", deserialize_with = "schema_layouts::RowHiddns1ParameterSepadauereinzellastschriftAendern::required")] parameter_sepadauereinzellastschrift_aendern: schema_layouts::ParameterSepadauereinzellastschriftAendernV1,
);

business_transactions_hi! {
    Hiddu1(ChangedOrder) = ("HIDDU", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiddus1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiddus1ParameterSepadauereinzellastschriftAussetzen::put", deserialize_with = "schema_layouts::RowHiddus1ParameterSepadauereinzellastschriftAussetzen::required")] parameter_sepadauereinzellastschrift_aussetzen: schema_layouts::ParameterSepadauereinzellastschriftAussetzenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidmb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] einreichungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::put", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::required")] ausfuehrungsdatum: jiff::civil::Date,
    #[serde(serialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::put", deserialize_with = "schema_layouts::RowHibmb1AnzahlDerAuftraege::required")] anzahl_der_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::put", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::required")] summe_der_betraege: crate::field::Amount,
);

catalog_parameter_types! {
    Hidmbs1, "HIDMBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

business_transactions_hi! {
    Hidmc1(OrderReceipt) = ("HIDMC", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidmcs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidmcs1ParameterTerminierteSepacor1sammellastschrift::put", deserialize_with = "schema_layouts::RowHidmcs1ParameterTerminierteSepacor1sammellastschrift::required")] parameter_terminierte_sepacor1sammellastschrift: schema_layouts::ParameterTerminierteSepacor1sammellastschriftV1,
);

business_transactions_hi! {
    Hidme1(OrderReceipt) = ("HIDME", 1);
}

business_transactions_hi! {
    Hidme2(OrderReceipt) = ("HIDME", 2);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidmes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidmes1ParameterTerminierteSepasammellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHidmes1ParameterTerminierteSepasammellastschriftEinreichen::required")] parameter_terminierte_sepasammellastschrift_einreichen: schema_layouts::ParameterTerminierteSepasammellastschriftEinreichenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidmes2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidmes2ParameterTerminierteSepasammellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHidmes2ParameterTerminierteSepasammellastschriftEinreichen::required")] parameter_terminierte_sepasammellastschrift_einreichen: schema_layouts::ParameterTerminierteSepasammellastschriftEinreichenV2,
);

catalog_parameter_types! {
    Hidmls1, "HIDMLS", 1, {};
}

business_transactions_hi! {
    Hidsa1(ChangedOrder) = ("HIDSA", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidsas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidsas1ParameterTerminierteSepaeinzellastschriftAendern::put", deserialize_with = "schema_layouts::RowHidsas1ParameterTerminierteSepaeinzellastschriftAendern::required")] parameter_terminierte_sepaeinzellastschrift_aendern: schema_layouts::ParameterTerminierteSepaeinzellastschriftAendernV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidsb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international_kunde: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::put", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::required")] buchungszeitpunkt: schema_layouts::ZeitstempelV1,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Betrag::put", deserialize_with = "schema_layouts::RowHidsb1Betrag::required")] betrag: schema_layouts::PositiverBetragV1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international_zahlungsempfaenger: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] name_zahlungsempfaenger: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] code_zur_identifizierung_des_geschaefts: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] endezuendeidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] mandatsreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] glaeubigerid: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::maybe", deserialize_with = "schema_layouts::RowHidsb1VerwendungszweckSepa::optional")] verwendungszweck_sepa: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] valuta: Option<jiff::civil::Date>,
    widerrufen: bool,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] datum_widerrufen: Option<jiff::civil::Date>,
);

catalog_layouts! {
    reference = true;
    Hidsbs1, "HIDSBS", 1, catalog_retention::Parameters<catalog_retention::DisputableDebits>;
}

business_transactions_hi! {
    Hidsc1(OrderReceipt) = ("HIDSC", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidscs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidscs1ParameterTerminierteSepacor1einzellastschrift::put", deserialize_with = "schema_layouts::RowHidscs1ParameterTerminierteSepacor1einzellastschrift::required")] parameter_terminierte_sepacor1einzellastschrift: schema_layouts::ParameterTerminierterSepacor1einzellastschriftV1,
);

business_transactions_hi! {
    Hidse1(OrderReceipt) = ("HIDSE", 1);
}

business_transactions_hi! {
    Hidse2(OrderReceipt) = ("HIDSE", 2);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidses1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidses1ParameterTerminierteSepaeinzellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHidses1ParameterTerminierteSepaeinzellastschriftEinreichen::required")] parameter_terminierte_sepaeinzellastschrift_einreichen: schema_layouts::ParameterTerminierteSepaeinzellastschriftEinreichenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidses2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidses2ParameterTerminierteSepaeinzellastschriftEinreichen::put", deserialize_with = "schema_layouts::RowHidses2ParameterTerminierteSepaeinzellastschriftEinreichen::required")] parameter_terminierte_sepaeinzellastschrift_einreichen: schema_layouts::ParameterTerminierterSepaeinzellastschriftEinreichenV2,
);

catalog_parameter_types! {
    Hidsls1, "HIDSLS", 1, {senden_der_auftragsdaten_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidsws1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidsws1ParameterSepalastschriftwiderspruch::put", deserialize_with = "schema_layouts::RowHidsws1ParameterSepalastschriftwiderspruch::required")] parameter_sepalastschriftwiderspruch: schema_layouts::ParameterSepalastschriftwiderspruchV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidvk2,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put", deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required")] fremdwaehrung: crate::field::CurrencyCode,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] waehrungsbezeichnung: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Standardeinheit::put", deserialize_with = "schema_layouts::RowHidvk2Standardeinheit::required")] standardeinheit: u64,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::put", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::required")] kursnotierungsart: String,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] geldkurs: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::put", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::required")] briefkurs: schema_layouts::BoersenkursV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hidvks2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHidvks2ParameterDevisenkurse::put", deserialize_with = "schema_layouts::RowHidvks2ParameterDevisenkurse::required")] parameter_devisenkurse: schema_layouts::ParameterDevisenkurseV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hieca1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] camtdescriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put", deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required")] berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zum_rechnungsabschluss: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zu_kundenbedingungen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] werbetext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_konto: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHieca1BicKonto::maybe", deserialize_with = "schema_layouts::RowHieca1BicKonto::optional")] bic_konto: Option<crate::field::Bic>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_1: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_2: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] namenszusatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiecas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiecas1ParameterKontoauszugCamt::put", deserialize_with = "schema_layouts::RowHiecas1ParameterKontoauszugCamt::required")] parameter_kontoauszug_camt: schema_layouts::ParameterKontoauszugCamtV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hieka3,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required")] kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    #[serde(serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put", deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required")] berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zum_rechnungsabschluss: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zu_kundenbedingungen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] werbetext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_konto: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHieca1BicKonto::maybe", deserialize_with = "schema_layouts::RowHieca1BicKonto::optional")] bic_konto: Option<crate::field::Bic>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_1: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_2: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] namenszusatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hieka4,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required")] kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    #[serde(serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put", deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required")] berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zum_rechnungsabschluss: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zu_kundenbedingungen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] werbetext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_konto: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHieca1BicKonto::maybe", deserialize_with = "schema_layouts::RowHieca1BicKonto::optional")] bic_konto: Option<crate::field::Bic>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_1: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_2: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] namenszusatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hieka5,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required")] kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    #[serde(serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put", deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required")] berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zum_rechnungsabschluss: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zu_kundenbedingungen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] werbetext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_konto: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHieca1BicKonto::maybe", deserialize_with = "schema_layouts::RowHieca1BicKonto::optional")] bic_konto: Option<crate::field::Bic>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_1: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_2: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] namenszusatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hieka6,
    #[serde(serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put", deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required")] kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    #[serde(serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put", deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required")] berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zum_rechnungsabschluss: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] informationen_zu_kundenbedingungen: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe", deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional")] werbetext: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_konto: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHieca1BicKonto::maybe", deserialize_with = "schema_layouts::RowHieca1BicKonto::optional")] bic_konto: Option<crate::field::Bic>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_1: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_2: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] namenszusatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dokumentenid: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekas3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put", deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required")] parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekas4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put", deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required")] parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekas5,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put", deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required")] parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekas6,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put", deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required")] parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekb1,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::required")] bestaetigungstext: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] bestaetigungscode: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auftragsreferenz: Option<String>,
);

catalog_parameter_types! {
    Hiekbs1, "HIEKBS", 1, {bestaetigungstext_strukturiert, willenserklaerung_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekp1,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiekp2,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] gebuchte_umsaetze: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put", deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required")] berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] kontoauszugsjahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe", deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional")] iban_konto: Option<crate::field::Iban>,
    #[serde(serialize_with = "schema_layouts::RowHieca1BicKonto::maybe", deserialize_with = "schema_layouts::RowHieca1BicKonto::optional")] bic_konto: Option<crate::field::Bic>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_1: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] auszugsname_2: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] namenszusatz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dateiname: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

catalog_parameter_types! {
    Hiekps1, "HIEKPS", 1, {kontoauszugsnummer_erlaubt, quittierung_benoetigt, eingabe_anzahl_eintraege_erlaubt};
}

catalog_parameter_types! {
    Hiekps2, "HIEKPS", 2, {kontoauszugsnummer_erlaubt, quittierung_benoetigt, eingabe_anzahl_eintraege_erlaubt, base64_kodiert};
}

/// Parameters for the euro express transfer order.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hieues2 {
    /// Per-job bank parameters.
    pub job: crate::field::job::JobParameters,
    /// One block per advertised DTAZV edition, in wire order.
    pub handbooks: Vec<crate::field::business::eue::Handbook>,
}

impl crate::segments::SegmentPayload for Hieues2 {
    const TYPE: &'static str = "HIEUES";
    const VERSION: u16 = 2;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifda3,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::put", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required")] dokumentid: String,
    #[serde(serialize_with = "schema_layouts::RowHifda3Formatinformation::put", deserialize_with = "schema_layouts::RowHifda3Formatinformation::required")] formatinformation: schema_layouts::FormatinformationV2,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dokument: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifdas3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifdas3ParameterDokumentAnfordern::put", deserialize_with = "schema_layouts::RowHifdas3ParameterDokumentAnfordern::required")] parameter_dokument_anfordern: schema_layouts::ParameterDokumentAnfordernV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifdb3,
    #[serde(serialize_with = "schema_layouts::RowHifda3Formatinformation::put", deserialize_with = "schema_layouts::RowHifda3Formatinformation::required")] formatinformation: schema_layouts::FormatinformationV2,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dokument: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
);

catalog_parameter_types! {
    Hifdbs3, "HIFDBS", 3, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifdl3,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::put", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required")] dokumentid: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] betreff: String,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::put", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required")] dokumentenart: String,
    #[serde(serialize_with = "schema_layouts::RowHifda3Formatinformation::maybe", deserialize_with = "schema_layouts::RowHifda3Formatinformation::optional")] formatinformation: Option<schema_layouts::FormatinformationV2>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] bereitstellungsdatum: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHifdl3Dokumentgroesse::maybe", deserialize_with = "schema_layouts::RowHifdl3Dokumentgroesse::optional")] dokumentgroesse: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHifdl3Zusatzinformationen::maybe", deserialize_with = "schema_layouts::RowHifdl3Zusatzinformationen::optional")] zusatzinformationen: Option<String>,
);

catalog_layouts! {
    reference = true;
    Hifdls3, "HIFDLS", 3, catalog_retention::Parameters<catalog_retention::DocumentList>;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifds3,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] dokumentid: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifdss3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifdss3ParameterDokumentSenden::put", deserialize_with = "schema_layouts::RowHifdss3ParameterDokumentSenden::required")] parameter_dokument_senden: schema_layouts::ParameterDokumentSendenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifga4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] anlagekonto: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] anlagekonto_alt: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz_alt: Option<String>,
);

catalog_parameter_types! {
    Hifgas4, "HIFGAS", 4, {belastungskonto_aenderbar, wiederanlagekennzeichen_aenderbar, kontoauszugskennzeichen_aenderbar, ausbuchungskonto_aenderbar, zinsgutschriftkonto_aenderbar};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifgb4,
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
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] zinsertrag_voraussichtlich: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::put", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::required")] festgeldstatus: String,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Prolongation::maybe", deserialize_with = "schema_layouts::RowHifgb4Prolongation::optional")] prolongation: Option<schema_layouts::ProlongationV2>,
);

catalog_parameter_types! {
    Hifgbs4, "HIFGBS", 4, {};
}

record!(Hifgk3,
    version_der_konditionen: schema_layouts::VersionDerKonditionenV1,
    festgeldkondition: Vec<schema_layouts::FestgeldkonditionV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifgks3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifgks3ParameterFestgeldkonditionen::put", deserialize_with = "schema_layouts::RowHifgks3ParameterFestgeldkonditionen::required")] parameter_festgeldkonditionen: schema_layouts::ParameterFestgeldkonditionenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifgn4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] anlagekonto: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifgns4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifgns4ParameterFestgeldneuanlage::put", deserialize_with = "schema_layouts::RowHifgns4ParameterFestgeldneuanlage::required")] parameter_festgeldneuanlage: schema_layouts::ParameterFestgeldneuanlageV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifgp4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] anlagekonto: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional")] anlagekonto_alt: Option<crate::field::NationalAccount>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] kontraktreferenz_alt: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::maybe", deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::optional")] festgeldkondition: Option<schema_layouts::FestgeldkonditionV3>,
);

catalog_parameter_types! {
    Hifgps4, "HIFGPS", 4, {};
}

catalog_parameter_types! {
    Hifgws4, "HIFGWS", 4, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifpb1,
    #[serde(serialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::put", deserialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::required")] produktname_registriert: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] name_des_herstellers: String,
    #[serde(serialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::put", deserialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::required")] fintsproduktregistrierungsnummer: String,
    #[serde(serialize_with = "schema_layouts::RowHifpb1Fintsproduktkategorie::put", deserialize_with = "schema_layouts::RowHifpb1Fintsproduktkategorie::required")] fintsproduktkategorie: String,
    #[serde(serialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::maybe", deserialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::optional")] transaktionsinformationen: Option<schema_layouts::TransaktionsinformationenV1>,
);

record!(Hifpb2,
    produktname: String,
    produktversion: String,
    name_des_herstellers: String,
    fintsproduktregistrierung_vorhanden: bool,
    fintsproduktregistrierungsnummer: Option<String>,
    transaktionsinformationen_fintskundenprodukt: Vec<schema_layouts::TransaktionsinformationenFintskundenproduktV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifpbs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifpbs1ParameterRegistrierteFintskundenprodukteAnzeigen::put", deserialize_with = "schema_layouts::RowHifpbs1ParameterRegistrierteFintskundenprodukteAnzeigen::required")] parameter_registrierte_fintskundenprodukte_anzeigen: schema_layouts::ParameterRegistrierteFintskundenprodukteAnzeigenV1,
);

catalog_parameter_types! {
    Hifpbs2, "HIFPBS", 2, {eigene_kontoverbindung_erforderlich, eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

record!(Hifpo2,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    ausfuehrungsanzeige: Option<Vec<u8>>,
    wertpapierabrechnung: Option<Vec<u8>>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(Hifpo3,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    ausfuehrungsanzeige: Option<Vec<u8>>,
    wertpapierabrechnung: Option<Vec<u8>>,
    exante_offenlegung_pdf: Option<Vec<u8>>,
    zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifpos2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifpos2ParameterFestpreisorder::put", deserialize_with = "schema_layouts::RowHifpos2ParameterFestpreisorder::required")] parameter_festpreisorder: schema_layouts::ParameterFestpreisorderV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifpos3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifpos3ParameterFestpreisorder::put", deserialize_with = "schema_layouts::RowHifpos3ParameterFestpreisorder::required")] parameter_festpreisorder: schema_layouts::ParameterFestpreisorderV3,
);

catalog_parameter_types! {
    Hifpws4, "HIFPWS", 4, {};
}

record!(Hifra1,
    auftragsidentifikation: Option<String>,
    freistellungsbetrag: Option<crate::field::Amount>,
    kontoverbindung: Vec<crate::field::NationalAccount>,
);

catalog_parameter_types! {
    Hifras1, "HIFRAS", 1, {};
}

record!(Hifrd2,
    kreditinstitutskennung: Option<crate::field::BankId>,
    gueltig_ab: jiff::civil::Date,
    gueltig_bis: jiff::civil::Date,
    freistellungsbetrag: crate::field::Amount,
    restfreistellungsbetrag: Option<crate::field::Amount>,
    einreichungsdatum: Option<jiff::civil::Date>,
    kontoverbindung: Vec<crate::field::NationalAccount>,
);

record!(Hifrd3,
    kreditinstitutskennung: Option<crate::field::BankId>,
    gueltig_ab: jiff::civil::Date,
    gueltig_bis: Option<jiff::civil::Date>,
    freistellungsbetrag: crate::field::Amount,
    familienstand_freistellungsauftrag: Option<String>,
    restfreistellungsbetrag: Option<crate::field::Amount>,
    inanspruchnahme: Option<crate::field::Amount>,
    einreichungsdatum: Option<jiff::civil::Date>,
    auftragsidentifikation: Option<String>,
    kontoverbindung: Vec<crate::field::NationalAccount>,
);

record!(Hifrd4,
    kreditinstitutskennung: Option<crate::field::BankId>,
    institutskennzeichen: Option<u64>,
    kennzeichen_fsa_nv: String,
    gueltig_ab: jiff::civil::Date,
    gueltig_bis: Option<jiff::civil::Date>,
    freistellungsbetrag: Option<crate::field::Amount>,
    familienstand_freistellungsauftrag: Option<String>,
    restfreistellungsbetrag: Option<crate::field::Amount>,
    inanspruchnahme: Option<crate::field::Amount>,
    ordnungsnummer_finanzamt: Option<String>,
    einreichungsdatum: Option<jiff::civil::Date>,
    auftragsidentifikation: Option<String>,
    kontoverbindung: Vec<crate::field::NationalAccount>,
);

catalog_parameter_types! {
    Hifrds2, "HIFRDS", 2, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifrds3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifrds3ParameterFreistellungsdaten::put", deserialize_with = "schema_layouts::RowHifrds3ParameterFreistellungsdaten::required")] parameter_freistellungsdaten: schema_layouts::ParameterFreistellungsdatenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hifrds4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHifrds4ParameterFreistellungsdaten::put", deserialize_with = "schema_layouts::RowHifrds4ParameterFreistellungsdaten::required")] parameter_freistellungsdaten: schema_layouts::ParameterFreistellungsdatenV2,
);

catalog_parameter_types! {
    Hifrls1, "HIFRLS", 1, {};
}

catalog_parameter_types! {
    Hifrns1, "HIFRNS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Higams4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHigams4ParameterGastmeldung::put", deserialize_with = "schema_layouts::RowHigams4ParameterGastmeldung::required")] parameter_gastmeldung: schema_layouts::ParameterGastmeldungV1,
);

/// Describes the reader identified by the referenced request.
#[derive(Debug, ::serde::Deserialize, ::serde::Serialize)]
pub struct Hihsi1 {
    /// Identifies an HHD; must be absent for a Secoder request.
    #[serde(with = "crate::field::security::media::reader::Bounded::<30>")]
    pub reader_id: Option<sec::Secret<String>>,
    /// Names the device manufacturer.
    #[serde(with = "crate::field::security::media::reader::Bounded::<64>")]
    pub manufacturer: Option<sec::Secret<String>>,
    /// Classifies the device.
    #[serde(with = "crate::field::security::media::reader::Bounded::<64>")]
    pub device_class: Option<sec::Secret<String>>,
    /// Names the device model.
    #[serde(with = "crate::field::security::media::reader::Bounded::<64>")]
    pub model: Option<sec::Secret<String>>,
    /// Identifies the firmware version.
    #[serde(with = "crate::field::security::media::reader::Bounded::<64>")]
    pub firmware: Option<sec::Secret<String>>,
}

/// Specifies the bank's reader reporting requirements.
#[derive(Debug)]
pub struct Hihsis1 {
    /// Specifies common order limits.
    pub header: crate::field::job::JobParameters,
    /// Requires an ID for an HHD request.
    pub reader_id_required: bool,
    /// Requires the confirmation field in a request.
    pub confirmation_required: bool,
}

media_layout_serde!(Hihsis1);

record!(Hiinf4,
    freitextinformationen: Vec<schema_layouts::FreitextinformationenV1>,
);

catalog_parameter_types! {
    Hiinfs4, "HIINFS", 4, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipe1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipe2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipes1ParameterTerminierteSepainstantPaymentSammelzahlung::put", deserialize_with = "schema_layouts::RowHiipes1ParameterTerminierteSepainstantPaymentSammelzahlung::required")] parameter_terminierte_sepainstant_payment_sammelzahlung: schema_layouts::ParameterTerminierteSepainstantPaymentSammelzahlungV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipes2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipes2ParameterTerminierteSepainstantPaymentSammelzahlung::put", deserialize_with = "schema_layouts::RowHiipes2ParameterTerminierteSepainstantPaymentSammelzahlung::required")] parameter_terminierte_sepainstant_payment_sammelzahlung: schema_layouts::ParameterTerminierteSepainstantPaymentSammelzahlungV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipm1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipm2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipms1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipms1ParameterSepainstantPaymentSammelzahlung::put", deserialize_with = "schema_layouts::RowHiipms1ParameterSepainstantPaymentSammelzahlung::required")] parameter_sepainstant_payment_sammelzahlung: schema_layouts::ParameterSepainstantPaymentSammelzahlungV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipms2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipms2ParameterSepainstantPaymentSammelzahlung::put", deserialize_with = "schema_layouts::RowHiipms2ParameterSepainstantPaymentSammelzahlung::required")] parameter_sepainstant_payment_sammelzahlung: schema_layouts::ParameterSepainstantPaymentSammelzahlungV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiips1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiips1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiips1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    #[serde(serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional")] status_sepaauftrag: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipss1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipss1ParameterSepainstantPaymentStatus::put", deserialize_with = "schema_layouts::RowHiipss1ParameterSepainstantPaymentStatus::required")] parameter_sepainstant_payment_status: schema_layouts::ParameterSepainstantPaymentStatusV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipz1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiips1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiips1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    #[serde(serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional")] status_sepaauftrag: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipz2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    #[serde(serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe", deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional")] status_sepaauftrag: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipzs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipzs1ParameterSepainstantPaymentZahlung::put", deserialize_with = "schema_layouts::RowHiipzs1ParameterSepainstantPaymentZahlung::required")] parameter_sepainstant_payment_zahlung: schema_layouts::ParameterSepainstantPaymentZahlungV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiipzs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiipzs2ParameterSepainstantPaymentZahlung::put", deserialize_with = "schema_layouts::RowHiipzs2ParameterSepainstantPaymentZahlung::required")] parameter_sepainstant_payment_zahlung: schema_layouts::ParameterSepainstantPaymentZahlungV2,
);

/// Delivers the institute key.
#[derive(Clone, Debug)]
pub struct Hiisa3 {
    /// Key targeted by the operation.
    pub name: crate::field::security::hbci::KeyName,
    /// Request correlation.
    pub reply: crate::field::security::hbci::Reply,
    /// RSA public key.
    pub key: crate::field::security::hbci::PublicKey,
    /// Optional certificate for the named key.
    pub certificate: Option<crate::field::security::hbci::Certificate>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiiss1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] payment_status_report_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] payment_status_report: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] sepa_descriptor: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] sepa_pain_message: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] auftragsidentifikation: String,
    #[serde(serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe", deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional")] sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiisss1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiisss1ParameterSepainstantPaymentSammelzahlungStatus::put", deserialize_with = "schema_layouts::RowHiisss1ParameterSepainstantPaymentSammelzahlungStatus::required")] parameter_sepainstant_payment_sammelzahlung_status: schema_layouts::ParameterSepainstantPaymentSammelzahlungStatusV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikaa1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] dokumentid: String,
    #[serde(serialize_with = "schema_layouts::RowHikaa1Formattyp::put", deserialize_with = "schema_layouts::RowHikaa1Formattyp::required")] formattyp: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dokument: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dateiname: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] eka_kontoverbindung: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikaa2,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] dokumentid: String,
    #[serde(serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::put", deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::required")] formattyp: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] dokument: Vec<u8>,
    konversationsmodus: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHikaa2Konversation::maybe", deserialize_with = "schema_layouts::RowHikaa2Konversation::optional")] konversation: Option<schema_layouts::KonversationV1>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dateiname: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] eka_kontoverbindung: Option<schema_layouts::KontoverbindungInternationalV1>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] quittungscode: Option<Vec<u8>>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikaas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHikaas1ParameterPostfachnachrichtAbrufen::put", deserialize_with = "schema_layouts::RowHikaas1ParameterPostfachnachrichtAbrufen::required")] parameter_postfachnachricht_abrufen: schema_layouts::ParameterPostfachnachrichtAbrufenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikaas2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHikaas2ParameterPostfachnachrichtAbrufen::put", deserialize_with = "schema_layouts::RowHikaas2ParameterPostfachnachrichtAbrufen::required")] parameter_postfachnachricht_abrufen: schema_layouts::ParameterPostfachnachrichtAbrufenV2,
);

business_statement_documents!(Hikan6, "HIKAN", 6);

business_statement_documents!(Hikan7, "HIKAN", 7);

business_turnover_parameters!(Hikans6, "HIKANS", 6);

business_turnover_parameters!(Hikans7, "HIKANS", 7);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikass2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHikass2ParameterKartensperre::put", deserialize_with = "schema_layouts::RowHikass2ParameterKartensperre::required")] parameter_kartensperre: schema_layouts::ParameterKartensperreV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikau1,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::put", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::required")] kontoauszugsnummer: u64,
    #[serde(serialize_with = "schema_layouts::RowHikau1Quittierung::put", deserialize_with = "schema_layouts::RowHikau1Quittierung::required")] quittierung: crate::field::schema::codes::ReceiptStatus,
    abholung_moeglich_j_n: bool,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] jahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] datum_der_erstellung: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::maybe", deserialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::optional")] uhrzeit_der_erstellung: Option<jiff::civil::Time>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] erstellart: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikau2,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::put", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::required")] kontoauszugsnummer: u64,
    #[serde(serialize_with = "schema_layouts::RowHikau1Quittierung::put", deserialize_with = "schema_layouts::RowHikau1Quittierung::required")] quittierung: crate::field::schema::codes::ReceiptStatus,
    abholung_moeglich_j_n: bool,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] jahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] datum_der_erstellung: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::maybe", deserialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::optional")] uhrzeit_der_erstellung: Option<jiff::civil::Time>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] erstellart: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikau3,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional")] kontoauszugsnummer: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHikau1Quittierung::put", deserialize_with = "schema_layouts::RowHikau1Quittierung::required")] quittierung: crate::field::schema::codes::ReceiptStatus,
    abholung_moeglich_j_n: bool,
    #[serde(serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe", deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional")] jahr: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] datum_der_erstellung: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::maybe", deserialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::optional")] uhrzeit_der_erstellung: Option<jiff::civil::Time>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional")] erstellart: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] dokumentenid: Option<String>,
);

catalog_parameter_types! {
    Hikaus1, "HIKAUS", 1, {};
}

catalog_parameter_types! {
    Hikaus2, "HIKAUS", 2, {};
}

catalog_parameter_types! {
    Hikaus3, "HIKAUS", 3, {};
}

business_statement_documents!(Hikaz5, "HIKAZ", 5);

business_statement_documents!(Hikaz6, "HIKAZ", 6);

business_statement_documents!(Hikaz7, "HIKAZ", 7);

/// HBCI 2.2 IV.6 and VII.2.1.1 specify no security class before the options.
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hikazs5 {
    /// Maximum number of period requests per message.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub max_orders: u64,
    /// Minimum number of signatures per request.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub min_signatures: u64,
    /// History window and supported request options.
    pub options: crate::field::business::settings::TurnoverOptions,
}

impl crate::segments::SegmentPayload for Hikazs5 {
    const TYPE: &'static str = "HIKAZS";
    const VERSION: u16 = 5;
}

business_turnover_parameters!(Hikazs6, "HIKAZS", 6);

business_turnover_parameters!(Hikazs7, "HIKAZS", 7);

record!(Hikdd1,
    kundenstammdatenart: Option<String>,
    personendaten: Option<schema_layouts::PersonendatenV2>,
    adressdaten: Vec<schema_layouts::AdressdatenV1>,
);

catalog_parameter_types! {
    Hikdds1, "HIKDDS", 1, {};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hikdms5,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHikdms5ParameterKundenmeldung::put", deserialize_with = "schema_layouts::RowHikdms5ParameterKundenmeldung::required")] parameter_kundenmeldung: schema_layouts::ParameterKundenmeldungV1,
);

record!(Hikia4,
    informationen: Vec<schema_layouts::InformationenV3>,
);

catalog_parameter_types! {
    Hikias4, "HIKIAS", 4, {};
}

record!(Hikif2,
    kontoverbindung: crate::field::NationalAccount,
    kontoart: u64,
    name_kontoinhaber_1: String,
    name_kontoinhaber_2: Option<String>,
    kontoproduktbezeichnung: Option<String>,
    kontowaehrung: Option<crate::field::CurrencyCode>,
    eroeffnungsdatum: Option<jiff::civil::Date>,
    sollzins: Option<crate::field::Decimal>,
    habenzins: Option<crate::field::Decimal>,
    ueberziehungszins: Option<crate::field::Decimal>,
    kreditlinie: Option<crate::field::Amount>,
    referenzkonto: Option<crate::field::NationalAccount>,
    briefanschrift: Option<schema_layouts::AdresseV2>,
    versandart_kontoauszug: Option<String>,
    turnus_kontoauszug: Option<String>,
    weitere_informationen: Option<String>,
    verfuegungsberechtigte: Vec<schema_layouts::VerfuegungsberechtigteV2>,
);

record!(Hikif3,
    kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    kontoart: u64,
    name_kontoinhaber_1: String,
    name_kontoinhaber_2: Option<String>,
    kontoproduktbezeichnung: Option<String>,
    kontowaehrung: Option<crate::field::CurrencyCode>,
    eroeffnungsdatum: Option<jiff::civil::Date>,
    sollzins: Option<crate::field::Decimal>,
    habenzins: Option<crate::field::Decimal>,
    ueberziehungszins: Option<crate::field::Decimal>,
    kreditlinie: Option<crate::field::Amount>,
    referenzkonto: Option<crate::field::NationalAccount>,
    briefanschrift: Option<schema_layouts::AdresseV2>,
    versandart_kontoauszug: Option<String>,
    turnus_kontoauszug: Option<String>,
    weitere_informationen: Option<String>,
    verfuegungsberechtigte: Vec<schema_layouts::VerfuegungsberechtigteV2>,
);

business_kif_report!(Hikif4, 4, ScalarRates, ());

business_kif_report!(Hikif5, 5, MixedRates, ());

business_kif_report!(Hikif6, 6, RateSchedules, ());

business_kif_report!(
    Hikif7,
    7,
    RateSchedules,
    crate::field::business::kif::details::Withdrawal,
    fees
);

catalog_parameter_types! {
    Hikifs2, "HIKIFS", 2, {};
}

catalog_parameter_types! {
    Hikifs3, "HIKIFS", 3, {};
}

catalog_parameter_types! {
    Hikifs4, "HIKIFS", 4, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

catalog_parameter_types! {
    Hikifs5, "HIKIFS", 5, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

catalog_parameter_types! {
    Hikifs6, "HIKIFS", 6, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

catalog_parameter_types! {
    Hikifs7, "HIKIFS", 7, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

/// Bank announcement (`HIKIM:2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hikim2 {
    /// Message subject.
    pub subject: String,
    /// Message body, preserving whitespace.
    pub text: String,
}

impl crate::field::administration::NumberedPayload for Hikim2 {}

impl crate::segments::SegmentPayload for Hikim2 {
    const TYPE: &'static str = "HIKIM";
    const VERSION: u16 = 2;

    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_none()
    }
}

/// Bank access details (`HIKOM:4`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hikom4 {
    /// Institution serving the listed addresses.
    pub bank: crate::field::BankId,
    /// Bank's standard language (1..=3).
    pub language: u16,
    /// Offered communication services, in transmitted order.
    pub access: Vec<crate::field::administration::misc::Access>,
}

impl crate::field::administration::NumberedPayload for Hikom4 {}

impl crate::segments::SegmentPayload for Hikom4 {
    const TYPE: &'static str = "HIKOM";
    const VERSION: u16 = 4;
}

/// Communication request parameters (`HIKOMS:4`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hikoms4 {
    /// Common job parameters.
    pub job: crate::field::job::JobParameters,
}

impl crate::field::administration::NumberedPayload for Hikoms4 {}

impl crate::segments::SegmentPayload for Hikoms4 {
    const TYPE: &'static str = "HIKOMS";
    const VERSION: u16 = 4;
}

/// Compression methods advertised by `HIKPV:1`.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::de::WithHeader<crate::serde::value::Body>")]
pub struct Hikpv1 {
    /// Customer segment to which this response applies.
    pub reference: u16,
    /// crate::field::administration::profiles::Supported functions and versions.
    pub methods: Vec<
        crate::field::administration::profiles::Supported<
            crate::field::administration::profiles::CompressionMethod,
        >,
    >,
}

impl crate::segments::SegmentPayload for Hikpv1 {
    const TYPE: &'static str = "HIKPV";
    const VERSION: u16 = 1;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }
}

legacy_mobile_parameters!(Himtas1, "HIMTAS", 1, debit_account_required: "Whether an SMS debit account is required.");

legacy_mobile_parameters!(Himtas2, "HIMTAS", 2, debit_account_required: "Whether an SMS debit account is required.", consent_supported: "Whether contact consent is supported.");

mobile_parameters!(Himtas3, "HIMTAS", 3, requirements);

legacy_mobile_parameters!(Himtfs1, "HIMTFS", 1);

legacy_mobile_parameters!(Himtfs2, "HIMTFS", 2);

mobile_parameters!(Himtfs3, "HIMTFS", 3);

legacy_mobile_parameters!(Himtrs1, "HIMTRS", 1, debit_account_required: "Whether an SMS debit account is required.");

legacy_mobile_parameters!(Himtrs2, "HIMTRS", 2, debit_account_required: "Whether an SMS debit account is required.", consent_supported: "Whether contact consent is supported.");

mobile_parameters!(Himtrs3, "HIMTRS", 3, requirements);

record!(Hinea2,
    wertpapierreferenz: Option<schema_layouts::WertpapierreferenzV2>,
    wertpapierbezeichnung: Option<String>,
    emissionsstatus: Option<String>,
    zeichnung_moeglich: bool,
    emissionswaehrung: Option<crate::field::CurrencyCode>,
    zeichnungsverfahren: Option<String>,
    incentivemerkmal_zulaessig: bool,
    zeichnungserlaeuterung: Option<String>,
    branche: Option<String>,
    risikoklasse_des_wertpapiers: Option<String>,
    emissionspreis: Option<crate::field::Amount>,
    emissionspreis_erlaeuterung: Option<String>,
    wertpapierart_text: Option<String>,
    zeichnungsfrist_von: Option<schema_layouts::ZeitstempelV1>,
    zeichnungsfrist_bis: Option<schema_layouts::ZeitstempelV1>,
    zeichnungsfrist_erlaeuterung: Option<String>,
    earlyorderfrist_bis: Option<schema_layouts::ZeitstempelV1>,
    earlyorderfrist_bis_erlaeuterung: Option<String>,
    erster_handelstag: Option<jiff::civil::Date>,
    erster_handelstag_erlaeuterung: Option<String>,
    emissionsvolumen: Option<String>,
    greenshoe: Option<String>,
    einheit_der_effektennotiz: Option<String>,
    preisspanne_von: Option<crate::field::Amount>,
    preisspanne_bis: Option<crate::field::Amount>,
    preisspanne_erlaeuterung: Option<String>,
    mindestzeichnung_stueck: Option<crate::field::Decimal>,
    mindestzeichnung_betrag: Option<crate::field::Amount>,
    zulaessige_limitschritte: Option<crate::field::Decimal>,
    konsortialfuehrer: Option<String>,
    angaben_zur_wertstellung: Option<String>,
    weitere_zeichnungsinformationen: Option<String>,
    besondere_hinweise: Option<String>,
    weblink: Option<String>,
    boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hineas2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHineas2ParameterListeNeuemissionen::put", deserialize_with = "schema_layouts::RowHineas2ParameterListeNeuemissionen::required")] parameter_liste_neuemissionen: schema_layouts::ParameterListeNeuemissionenV1,
);

record!(Hinez2,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(Hinez3,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    exante_offenlegung_pdf: Option<Vec<u8>>,
    zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hinezs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHinezs2ParameterNeuemissionZeichnen::put", deserialize_with = "schema_layouts::RowHinezs2ParameterNeuemissionZeichnen::required")] parameter_neuemission_zeichnen: schema_layouts::ParameterNeuemissionZeichnenV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hinezs3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHinezs3ParameterNeuemissionZeichnen::put", deserialize_with = "schema_layouts::RowHinezs3ParameterNeuemissionZeichnen::required")] parameter_neuemission_zeichnen: schema_layouts::ParameterNeuemissionZeichnenV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hioan2,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] wertpapierorder: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::maybe", deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::optional")] wertpapierorderstatus: Option<String>,
    ordersplitt: bool,
    order_aenderbar: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hioan3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] wertpapierorder: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::maybe", deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::optional")] wertpapierorderstatus: Option<String>,
    ordersplitt: bool,
    order_aenderbar: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hioan4,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] wertpapierorder: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::maybe", deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::optional")] wertpapierorderstatus: Option<String>,
    ordersplitt: bool,
    order_aenderbar: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
);

catalog_layouts! {
    reference = true;
    Hioans2, "HIOANS", 2, catalog_retention::Parameters<catalog_retention::Inquiry>;
}

catalog_layouts! {
    reference = true;
    Hioans3, "HIOANS", 3, catalog_retention::Parameters<catalog_retention::Inquiry>;
}

catalog_layouts! {
    reference = true;
    Hioans4, "HIOANS", 4, catalog_retention::Parameters<catalog_retention::Inquiry>;
}

pin_parameters!(Hipaes1, "HIPAES", "Advertises limits for changing the PIN.");

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipba1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] postfachid: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] postfachinhabername: String,
    #[serde(serialize_with = "schema_layouts::RowHipba1Postfachberechtigung::maybe", deserialize_with = "schema_layouts::RowHipba1Postfachberechtigung::optional")] postfachberechtigung: Option<String>,
);

catalog_parameter_types! {
    Hipbas1, "HIPBAS", 1, {};
}

catalog_parameter_types! {
    Hipcrs1, "HIPCRS", 1, {};
}

catalog_parameter_types! {
    Hipcrs2, "HIPCRS", 2, {};
}

/// Bank-supplied length hints, field labels and order rules, not credentials.
#[derive(Clone, Debug, Eq, PartialEq, ::serde::Deserialize)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hipins1 {
    /// Generic business parameter prefix.
    pub header: crate::field::job::JobParameters,
    /// Minimum PIN length if advertised.
    pub min_pin: Option<u16>,
    /// Maximum PIN length if advertised.
    pub max_pin: Option<u16>,
    /// Maximum TAN length if advertised.
    pub max_tan: Option<u16>,
    /// Bank's label for the user identifier.
    pub user_label: Option<String>,
    /// Bank's label for the customer identifier.
    pub customer_label: Option<String>,
    /// Ordered business transaction declarations.
    pub orders: Vec<crate::field::security::pins::OrderRule>,
}

impl crate::segments::SegmentPayload for Hipins1 {
    const TYPE: &'static str = "HIPINS";
    const VERSION: u16 = 1;
}

catalog_parameter_types! {
    Hipkas1, "HIPKAS", 1, {eigene_kontoverbindung_erforderlich, deaktivieren_tppschnittstelle_konfigurierbar, anzahl_tage_ohne_sca_konfigurierbar, anzahl_unbedienter_abrufe_pro_tag_konfigurierbar, whitelist_verwenden_konfigurierbar, zahlung_an_sich_selbst_konfigurierbar, maximaler_kleinbetrag_konfigurierbar, summe_kleinbetragszahlungen_in_folge_konfigurierbar, anzahl_kleinbetragszahlungen_in_folge_konfigurierbar, tra_verwenden_konfigurierbar, maximaler_betrag_gemaess_tra_konfigurierbar};
}

catalog_parameter_types! {
    Hipkas2, "HIPKAS", 2, {eigene_kontoverbindung_erforderlich, scaausnahmen_verwenden_fuer_kontozugriff_erlaubt, anzahl_tage_ohne_sca_konfigurierbar, status_whitelist_zahlungsempfaengerkonten_konfigurierbar, zahlung_an_sich_selbst_konfigurierbar, scaausnahmen_verwenden_fuer_kleinbetragszahlungen_erlaubt, maximaler_kleinbetrag_konfigurierbar, summe_kleinbetragszahlungen_in_folge_konfigurierbar, anzahl_kleinbetragszahlungen_in_folge_konfigurierbar};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipkb1,
    zugang_ueber_drittdienstleister_moeglich: Option<bool>,
    scaausnahmen_verwenden: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::optional")] anzahl_tage_ohne_sca: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlUnbedienterAbrufeProTag::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlUnbedienterAbrufeProTag::optional")] anzahl_unbedienter_abrufe_pro_tag: Option<u64>,
    whitelist_verwenden: Option<bool>,
    zahlung_an_sich_selbst: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::maybe", deserialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::optional")] maximaler_kleinbetrag: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::optional")] summe_kleinbetragszahlungen_in_folge: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::optional")] anzahl_kleinbetragszahlungen_in_folge: Option<u64>,
    tra_verwenden: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1MaximalerBetragGemaessTra::maybe", deserialize_with = "schema_layouts::RowHipkb1MaximalerBetragGemaessTra::optional")] maximaler_betrag_gemaess_tra: Option<u64>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipkb2,
    scaausnahmen_verwenden_fuer_kontozugriff: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlTageOhneSca::optional")] anzahl_tage_ohne_sca: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb2StatusWhitelistZahlungsempfaengerkonten::maybe", deserialize_with = "schema_layouts::RowHipkb2StatusWhitelistZahlungsempfaengerkonten::optional")] status_whitelist_zahlungsempfaengerkonten: Option<String>,
    zahlung_an_sich_selbst: Option<bool>,
    scaausnahmen_verwenden_fuer_kleinbetragszahlungen: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::maybe", deserialize_with = "schema_layouts::RowHipkb1MaximalerKleinbetrag::optional")] maximaler_kleinbetrag: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1SummeKleinbetragszahlungenInFolge::optional")] summe_kleinbetragszahlungen_in_folge: Option<u64>,
    #[serde(serialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::maybe", deserialize_with = "schema_layouts::RowHipkb1AnzahlKleinbetragszahlungenInFolge::optional")] anzahl_kleinbetragszahlungen_in_folge: Option<u64>,
);

catalog_parameter_types! {
    Hipkbs1, "HIPKBS", 1, {eigene_kontoverbindung_erforderlich};
}

catalog_parameter_types! {
    Hipkbs2, "HIPKBS", 2, {eigene_kontoverbindung_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipks1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] dokumentid: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] kundenberater: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] telefon: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] telefaxnummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] emailadresse: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHipks1Sachgebietsbezeichnung::maybe", deserialize_with = "schema_layouts::RowHipks1Sachgebietsbezeichnung::optional")] sachgebietsbezeichnung: Option<String>,
);

/// Bank parameters for sending a mailbox message.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::field::business::pks::payload::Layout")]
pub struct Hipkss1 {
    /// Per-job bank parameters.
    pub job: crate::field::job::JobParameters,
    /// Whether a contact method may be specified.
    pub permits_contact_method: bool,
    /// Whether formatting controls may be used in the conversation text.
    pub structured_text: bool,
    /// Contact methods advertised by the bank.
    pub contact_methods: Vec<crate::field::business::pks::Choice>,
    /// Whether a subject area may be specified.
    pub permits_subject_area: bool,
    /// Subject areas advertised by the bank.
    pub subject_areas: Vec<crate::field::business::pks::Choice>,
}

impl crate::segments::SegmentPayload for Hipkss1 {
    const TYPE: &'static str = "HIPKSS";
    const VERSION: u16 = 1;
}

record!(Hipna1,
    nachrichtentypinformation: Vec<schema_layouts::NachrichtentypinformationV1>,
);

catalog_parameter_types! {
    Hipnas1, "HIPNAS", 1, {eingabe_anzahl_eintraege_erlaubt};
}

catalog_parameter_types! {
    Hipnls1, "HIPNLS", 1, {loeschung_ungelesener_nachrichten_erlaubt};
}

record!(Hipof1,
    dokumentid: String,
    nachrichtentyp: Option<String>,
    betrefftext: String,
    bereitstellungsdatum: jiff::civil::Date,
    nachricht_abgerufen: bool,
    nachricht_abgerufen_am: Option<jiff::civil::Date>,
    quittierung: crate::field::schema::codes::ReceiptStatus,
    quittierung_bis: Option<jiff::civil::Date>,
    quittierung_am: Option<jiff::civil::Date>,
    eka_kontoverbindung: Option<schema_layouts::KontoverbindungInternationalV1>,
    aufbewahrungszeitraum: Option<jiff::civil::Date>,
    formatinformation: Vec<schema_layouts::FormatinformationV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipofs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipofs1ParameterPostfachNachrichtenlisteAnfordern::put", deserialize_with = "schema_layouts::RowHipofs1ParameterPostfachNachrichtenlisteAnfordern::required")] parameter_postfach_nachrichtenliste_anfordern: schema_layouts::ParameterPostfachnachrichtenlisteAnfordernV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipofs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipofs2ParameterPostfachNachrichtenlisteAnfordern::put", deserialize_with = "schema_layouts::RowHipofs2ParameterPostfachNachrichtenlisteAnfordern::required")] parameter_postfach_nachrichtenliste_anfordern: schema_layouts::ParameterPostfachnachrichtenlisteAnfordernV2,
);

record!(Hippb1,
    kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    mobilfunknummer: String,
    ladebetrag_prepaid: crate::field::Amount,
    auftragsidentifikation: String,
    dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
    auftrag_loeschbar: Option<bool>,
    providermerkmale: Vec<schema_layouts::ProvidermerkmaleV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hippbs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHippbs1ParameterBestandDauerauftraegePrepaidkarteLaden::put", deserialize_with = "schema_layouts::RowHippbs1ParameterBestandDauerauftraegePrepaidkarteLaden::required")] parameter_bestand_dauerauftraege_prepaidkarte_laden: schema_layouts::ParameterBestandDauerauftraegePrepaidkarteLadenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hippds1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::put", deserialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::required")] parameter_prepaidkarte_laden: schema_layouts::ParameterPrepaidkarteLadenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hippds2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::put", deserialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::required")] parameter_prepaidkarte_laden: schema_layouts::ParameterPrepaidkarteLadenV1,
);

business_transactions_hi! {
    Hippe1(OrderReceipt) = ("HIPPE", 1);
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hippes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHippes1ParameterDauerauftragPrepaidkarteLadenEinrichten::put", deserialize_with = "schema_layouts::RowHippes1ParameterDauerauftragPrepaidkarteLadenEinrichten::required")] parameter_dauerauftrag_prepaidkarte_laden_einrichten: schema_layouts::ParameterDauerauftragPrepaidkarteLadenEinrichtenV1,
);

catalog_layouts! {
    reference = true;
    Hippls1, "HIPPLS", 1, catalog_retention::Parameters<catalog_retention::PrepaidDeletion>;
}

/// Reports one registered product in a listing.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hiprb1 {
    /// Product information from the registry.
    pub product: crate::field::extensions::push::Product,
}

/// Advertises listing constraints, including whether page size can be chosen.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(
    into = "crate::field::extensions::fields::Bpd<bool>",
    try_from = "crate::field::extensions::fields::Bpd<bool>"
)]
pub struct Hiprbs1 {
    /// Common bank job constraints.
    pub job: crate::field::job::JobParameters,
    /// Whether the client may specify the maximum entries per page.
    pub allow_max_entries: bool,
}

extension_push_common_bpd!(
    Hiprls1,
    "Advertises support for removing a push registration."
);

/// Reports a single status of a message or order.
#[derive(Clone, Debug, Eq, PartialEq, ::serde::Deserialize)]
#[serde(try_from = "crate::field::administration::status::body::Report")]
pub struct Hipro4 {
    /// Original customer message, not the current status request.
    pub original: crate::field::administration::envelope::MessageReference,
    /// Original order segment, absent for whole-message status.
    pub order: Option<u16>,
    /// Bank-local date.
    pub date: jiff::civil::Date,
    /// Bank-local time with second resolution.
    pub time: jiff::civil::Time,
    /// Feedback including any data element reference and parameters.
    pub feedback: crate::field::administration::feedback::FeedbackEntry,
}

impl crate::field::administration::NumberedPayload for Hipro4 {}

impl crate::segments::SegmentPayload for Hipro4 {
    const TYPE: &'static str = "HIPRO";
    const VERSION: u16 = 4;
}

/// Describes the bank's status request limits.
#[derive(Clone, Debug, Eq, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hipros4 {
    /// Job limits advertised for status requests.
    pub parameters: crate::field::job::JobParameters,
}

impl crate::field::administration::NumberedPayload for Hipros4 {}

impl crate::segments::SegmentPayload for Hipros4 {
    const TYPE: &'static str = "HIPROS";
    const VERSION: u16 = 4;
}

pin_parameters!(
    Hipsas1,
    "HIPSAS",
    "Advertises limits for unblocking the PIN."
);

pin_parameters!(Hipsps1, "HIPSPS", "Advertises limits for blocking the PIN.");

/// Reports the resulting registration after an update.
#[derive(Clone, Debug)]
pub enum Hipua1 {
    /// The installation has no remaining registrations and no token.
    Deregistered,
    /// Updated token and the nonempty set of registered services.
    Registered(Hipur1),
}

extension_push_common_bpd!(
    Hipuas1,
    "Advertises support for updating a push registration."
);

/// Reports a successful registration with its bearer credential.
#[derive(Clone, Debug)]
pub struct Hipur1 {
    /// Password for the registered push connection.
    pub token: ::sec::Secret<String>,
    /// Token expiry, absent for an unlimited lifetime.
    pub expiry: Option<crate::field::extensions::Expiry>,
    /// Registered service codes.
    pub services: Vec<String>,
}

/// Advertises push connection details and registrable services.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::field::extensions::fields::Bpd<crate::serde::value::Group>")]
pub struct Hipurs1 {
    /// Common bank job constraints.
    pub job: crate::field::job::JobParameters,
    /// Service endpoint including the scheme.
    pub websocket_url: String,
    /// Delay in seconds before fallback polling is permitted.
    pub polling_delay: u8,
    /// Whether credentials include the FinTS user ID.
    pub use_user_id: bool,
    /// Service codes offered for explicit registration.
    pub services: Vec<String>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipvb1,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required")] tpp_name: String,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] eidasregistrierung: String,
    #[serde(serialize_with = "schema_layouts::RowHipvb1Tpprolle::put", deserialize_with = "schema_layouts::RowHipvb1Tpprolle::required")] tpprolle: crate::field::schema::codes::ThirdPartyRole,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] technische_kennung: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::maybe", deserialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::optional")] transaktionsinformationen: Option<schema_layouts::TransaktionsinformationenV1>,
    aispabonnement_vorhanden: Option<bool>,
    #[serde(serialize_with = "schema_layouts::RowHipvb1Aispabonnement::maybe", deserialize_with = "schema_layouts::RowHipvb1Aispabonnement::optional")] aispabonnement: Option<schema_layouts::AispabonnementV1>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] piispkartennummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] piispkartenproduktbezeichnung: Option<String>,
);

record!(Hipvb2,
    tpp_name: String,
    eidasregistrierung: String,
    tpprolle: crate::field::schema::codes::ThirdPartyRole,
    technische_kennung: Option<String>,
    informationen_pisp: Option<schema_layouts::InformationenPispV1>,
    informationen_piisp: Option<schema_layouts::InformationenPiispV1>,
    information_aisp: Vec<schema_layouts::InformationAispV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipvbs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipvbs1ParameterRegistrierteDrittdienstleisterAnzeigen::put", deserialize_with = "schema_layouts::RowHipvbs1ParameterRegistrierteDrittdienstleisterAnzeigen::required")] parameter_registrierte_drittdienstleister_anzeigen: schema_layouts::ParameterRegistrierteDrittdienstleisterAnzeigenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipvbs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipvbs2ParameterRegistrierteDrittdienstleisterAnzeigen::put", deserialize_with = "schema_layouts::RowHipvbs2ParameterRegistrierteDrittdienstleisterAnzeigen::required")] parameter_registrierte_drittdienstleister_anzeigen: schema_layouts::ParameterRegistrierteDrittdienstleisterAnzeigenV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipvls1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipvls1ParameterEintragEinesRegistriertenDienstleistersWiderrufen::put", deserialize_with = "schema_layouts::RowHipvls1ParameterEintragEinesRegistriertenDienstleistersWiderrufen::required")] parameter_eintrag_eines_registrierten_dienstleisters_widerrufen: schema_layouts::ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1,
);

catalog_parameter_types! {
    Hipvls2, "HIPVLS", 2, {eigene_kontoverbindung_erforderlich, senden_der_tpp_informationen_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipwas1ParameterEintragInEinerPsd2WhitelistAendern::maybe", deserialize_with = "schema_layouts::RowHipwas1ParameterEintragInEinerPsd2WhitelistAendern::optional")] parameter_eintrag_in_einer_psd2_whitelist_aendern: Option<schema_layouts::ParameterEintragInEinerPsd2WhitelistAendernV1>,
);

catalog_parameter_types! {
    Hipwas2, "HIPWAS", 2, {eigene_kontoverbindung_erforderlich, aendern_name_whitelist_eintrag_erlaubt, aendern_sepaname_beguenstigter_erlaubt, aendern_kontoverbindung_international_beguenstigter_erlaubt};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwb1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] technische_kennung: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] name_whitelisteintrag: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::maybe", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::optional")] sepaname_beguenstigter: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional")] kontoverbindung_international_beguenstigter: Option<schema_layouts::KontoverbindungInternationalV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwb2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] technische_kennung: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] name_whitelisteintrag: String,
    #[serde(serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put", deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required")] sepaname_beguenstigter: String,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international_beguenstigter: schema_layouts::KontoverbindungInternationalV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwbs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::put", deserialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::required")] parameter_eintraege_einer_whitelist_abrufen: schema_layouts::ParameterEintraegeEinerPsd2WhitelistAbrufenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwbs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::put", deserialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::required")] parameter_eintraege_einer_whitelist_abrufen: schema_layouts::ParameterEintraegeEinerPsd2WhitelistAbrufenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwe1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] technische_kennung: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwe2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] technische_kennung: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwes1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipwes1ParameterEintragInEinerPsd2WhitelistAnlegen::maybe", deserialize_with = "schema_layouts::RowHipwes1ParameterEintragInEinerPsd2WhitelistAnlegen::optional")] parameter_eintrag_in_einer_psd2_whitelist_anlegen: Option<schema_layouts::ParameterEintragInEinerPsd2WhitelistAnlegenV1>,
);

catalog_parameter_types! {
    Hipwes2, "HIPWES", 2, {eigene_kontoverbindung_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hipwls1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHipwls1ParameterEintragAusEinerPsd2WhitelistLoeschen::put", deserialize_with = "schema_layouts::RowHipwls1ParameterEintragAusEinerPsd2WhitelistLoeschen::required")] parameter_eintrag_aus_einer_psd2_whitelist_loeschen: schema_layouts::ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
);

catalog_parameter_types! {
    Hiqtgs1, "HIQTGS", 1, {};
}

/// A message-wide feedback response.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hirmg2 {
    /// Ordered feedback groups (one through 99).
    pub entries: Vec<crate::field::administration::feedback::FeedbackEntry>,
}

impl crate::segments::SegmentPayload for Hirmg2 {
    const TYPE: &'static str = "HIRMG";
    const VERSION: u16 = 2;

    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_none()
    }
}

/// Feedback bound to one segment of the customer message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hirms2 {
    /// Segment number in the customer message.
    pub reference: u16,
    /// Ordered feedback groups (one through 99).
    pub entries: Vec<crate::field::administration::feedback::FeedbackEntry>,
}

impl crate::segments::SegmentPayload for Hirms2 {
    const TYPE: &'static str = "HIRMS";
    const VERSION: u16 = 2;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }
}

/// Reports balances for a single account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hisal6 {
    /// Reported account.
    pub account: crate::field::NationalAccount,
    /// Amounts, product and reporting timestamps.
    pub report: crate::field::business::sal::Report,
}

impl crate::segments::SegmentPayload for Hisal6 {
    const TYPE: &'static str = "HISAL";
    const VERSION: u16 = 6;
}

/// Reports balances for a single account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hisal7 {
    /// Reported account.
    pub account: crate::field::business::sal::Account,
    /// Amounts, product and reporting timestamps.
    pub report: crate::field::business::sal::Report,
}

impl crate::segments::SegmentPayload for Hisal7 {
    const TYPE: &'static str = "HISAL";
    const VERSION: u16 = 7;
}

/// Reports balances for a single account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hisal8 {
    /// Reported account.
    pub account: crate::field::business::sal::Account,
    /// Amounts, product and reporting timestamps.
    pub report: crate::field::business::sal::Report,
    /// Amount subject to attachment at month change.
    pub attachable: Option<crate::field::Amount>,
}

impl crate::segments::SegmentPayload for Hisal8 {
    const TYPE: &'static str = "HISAL";
    const VERSION: u16 = 8;
}

/// Describes the bank's balance enquiry parameters.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hisals6 {
    /// Per-job bank parameters.
    pub job: crate::field::job::JobParameters,
}

impl crate::segments::SegmentPayload for Hisals6 {
    const TYPE: &'static str = "HISALS";
    const VERSION: u16 = 6;
}

/// Describes the bank's balance enquiry parameters.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hisals7 {
    /// Per-job bank parameters.
    pub job: crate::field::job::JobParameters,
}

impl crate::segments::SegmentPayload for Hisals7 {
    const TYPE: &'static str = "HISALS";
    const VERSION: u16 = 7;
}

/// Describes the bank's balance enquiry parameters.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(
    into = "crate::field::business::sal::payload::Parameters",
    try_from = "crate::field::business::sal::payload::Parameters"
)]
pub struct Hisals8 {
    /// Per-job bank parameters.
    pub job: crate::field::job::JobParameters,
    /// Whether an entry count may be specified.
    pub entry_count_allowed: bool,
}

impl crate::segments::SegmentPayload for Hisals8 {
    const TYPE: &'static str = "HISALS";
    const VERSION: u16 = 8;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hisccs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHisccs1ParameterSepaCardClearingNachrichtEinreichen::put", deserialize_with = "schema_layouts::RowHisccs1ParameterSepaCardClearingNachrichtEinreichen::required")] parameter_sepa_card_clearing_nachricht_einreichen: schema_layouts::ParameterSepaCardClearingNachrichtEinreichenV1,
);

/// Security methods advertised by `HISHV:3`.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::de::WithHeader<crate::serde::value::Body>")]
pub struct Hishv3 {
    /// Customer segment to which this response applies.
    pub reference: u16,
    /// Whether mixing security methods is permitted.
    pub mixing_allowed: bool,
    /// crate::field::administration::profiles::Supported methods and versions.
    pub methods: Vec<
        crate::field::administration::profiles::Supported<
            crate::field::administration::profiles::SecurityMethod,
        >,
    >,
}

impl crate::segments::SegmentPayload for Hishv3 {
    const TYPE: &'static str = "HISHV";
    const VERSION: u16 = 3;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }
}

record!(Hispa1,
    sepakontoverbindung: Vec<schema_layouts::KontoverbindungZvInternationalV1>,
);

record!(Hispa2,
    sepakontoverbindung: Vec<schema_layouts::KontoverbindungZvInternationalV1>,
);

record!(Hispa3,
    sepakontoverbindung: Vec<schema_layouts::KontoverbindungZvInternationalV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hispas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHispas1ParameterSepakontoverbindungAnfordern::put", deserialize_with = "schema_layouts::RowHispas1ParameterSepakontoverbindungAnfordern::required")] parameter_sepakontoverbindung_anfordern: schema_layouts::ParameterSepakontoverbindungAnfordernV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hispas2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHispas2ParameterSepakontoverbindungAnfordern::put", deserialize_with = "schema_layouts::RowHispas2ParameterSepakontoverbindungAnfordern::required")] parameter_sepakontoverbindung_anfordern: schema_layouts::ParameterSepakontoverbindungAnfordernV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hispas3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHispas3ParameterSepakontoverbindungAnfordern::put", deserialize_with = "schema_layouts::RowHispas3ParameterSepakontoverbindungAnfordern::required")] parameter_sepakontoverbindung_anfordern: schema_layouts::ParameterSepakontoverbindungAnfordernV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hisrbs2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHisrbs2ParameterSortenundReisescheckbestellung::put", deserialize_with = "schema_layouts::RowHisrbs2ParameterSortenundReisescheckbestellung::required")] parameter_sortenund_reisescheckbestellung: schema_layouts::ParameterSortenUndReisescheckbestellungV1,
);

record!(Hisrk2,
    produktart_sorten_reiseschecks: String,
    fremdwaehrung: crate::field::CurrencyCode,
    waehrungsbezeichnung: Option<String>,
    standardeinheit: u64,
    kursnotierungsart: String,
    geldkurs: Option<schema_layouts::BoersenkursV1>,
    briefkurs: schema_layouts::BoersenkursV1,
    erlaubte_stueckelungsart: Option<String>,
    kleinster_betrag: Option<crate::field::Amount>,
    kleinster_schritt: Option<crate::field::Amount>,
    art_des_einfuhrlimits: Option<String>,
    einfuhrlimit: Option<crate::field::Amount>,
    art_des_ausfuhrlimits: Option<String>,
    ausfuhrlimit: Option<crate::field::Amount>,
    seltene_waehrung: Option<bool>,
    nennwerte: Option<schema_layouts::NennwerteV1>,
    stueckelungsmoeglichkeiten: Option<schema_layouts::StueckelungsmoeglichkeitenV1>,
    bestellkonditionen: Vec<schema_layouts::BestellkonditionenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hisrks2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHisrks2ParameterSortenundReisescheckkonditionen::put", deserialize_with = "schema_layouts::RowHisrks2ParameterSortenundReisescheckkonditionen::required")] parameter_sortenund_reisescheckkonditionen: schema_layouts::ParameterSortenUndReisescheckkonditionenV2,
);

/// Confirms signing key revocation.
#[derive(Clone, Debug)]
pub struct Hissp3 {
    /// Key targeted by the operation.
    pub name: crate::field::security::hbci::KeyName,
    /// Request correlation.
    pub reply: crate::field::security::hbci::Reply,
    /// Reason code.
    pub reason: u16,
    /// Effective revocation timestamp.
    pub effective: crate::field::security::hbci::RevocationTime,
    /// Optional certificate for the named key.
    pub certificate: Option<crate::field::security::hbci::Certificate>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hissr1,
    #[serde(serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put", deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required")] kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::put", deserialize_with = "schema_layouts::RowHiape1Dokumentid::required")] sepa_descriptor: String,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] sepa_pain_message: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hissrs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHissrs1ParameterSepastatusreport::put", deserialize_with = "schema_layouts::RowHissrs1ParameterSepastatusreport::required")] parameter_sepastatusreport: schema_layouts::ParameterSepastatusreportV1,
);

/// Correlates synchronized data with the requesting `HKSYN` (Formals C.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hisyn4 {
    /// Bank segment sequence number.
    pub segment_number: u16,
    /// Segment number of the customer synchronization request.
    pub reference: u16,
    /// Synchronization result.
    pub data: crate::field::administration::envelope::SyncData,
}

impl crate::segments::SegmentPayload for Hisyn4 {
    const TYPE: &'static str = "HISYN";
    const VERSION: u16 = 4;

    fn matches_header(&self, number: u16, reference: Option<u16>) -> bool {
        self.segment_number == number && Some(self.reference) == reference
    }
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiszt1,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::put", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::required")] serverzeit: schema_layouts::ZeitstempelV1,
    #[serde(serialize_with = "schema_layouts::RowHiszt1Zeitzone::put", deserialize_with = "schema_layouts::RowHiszt1Zeitzone::required")] zeitzone: String,
);

catalog_parameter_types! {
    Hiszts1, "HISZTS", 1, {};
}

media_inventory_reply!(Hitab1, 1);

media_inventory_reply!(Hitab2, 2);

media_inventory_reply!(Hitab3, 3);

media_inventory_reply!(Hitab4, 4);

media_inventory_reply!(Hitab5, 5);

media_inventory_parameters!(Hitabs1, 1);

media_inventory_parameters!(Hitabs2, 2);

media_inventory_parameters!(Hitabs3, 3);

media_inventory_parameters!(Hitabs4, 4);

media_inventory_parameters!(Hitabs5, 5);

legacy_tan_layout! {
    Hitan1, "HITAN", 1, 7,
    |r| legacy_tan_response!(r)
        && (r.additional_info.is_none() || r.process == 1);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<sec::Secret<String>>, 256;
    /// Challenge expiry in bank-local time.
    4 expires: Option<jiff::civil::DateTime>, 0;
    /// Designated TAN list.
    5 list_number: Option<sec::Secret<String>>, 20;
    /// Additional method-specific TAN information.
    6 additional_info: Option<sec::Secret<String>>, 99;
}

legacy_tan_layout! {
    Hitan2, "HITAN", 2, 7,
    |r| legacy_tan_response!(r)
        && (r.ben.is_none() || r.process == 2);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<sec::Secret<String>>, 999;
    /// Challenge expiry in bank-local time.
    4 expires: Option<jiff::civil::DateTime>, 0;
    /// Designated TAN list.
    5 list_number: Option<sec::Secret<String>>, 20;
    /// Bank confirmation code.
    6 ben: Option<sec::Secret<String>>, 99;
}

legacy_tan_layout! {
    Hitan3, "HITAN", 3, 8,
    |r| legacy_tan_response!(r)
        && (r.ben.is_none() || r.process == 2);
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<sec::Secret<String>>, 999;
    /// Challenge expiry in bank-local time.
    4 expires: Option<jiff::civil::DateTime>, 0;
    /// Designated TAN list.
    5 list_number: Option<sec::Secret<String>>, 20;
    /// Bank confirmation code.
    6 ben: Option<sec::Secret<String>>, 99;
    /// Designated TAN medium.
    7 medium: Option<sec::Secret<String>>, 32;
}

legacy_tan_layout! {
    Hitan4, "HITAN", 4, 9,
    |r| legacy_tan_response!(r)
        && (r.ben.is_none() || r.process == 2)
        && (r.hhd_uc.is_none() || r.challenge.is_some());
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<sec::Secret<String>>, 2048;
    /// Opaque challenge for a coupled reader.
    4 hhd_uc: Option<sec::Secret<Vec<u8>>>, crate::wire::MAX_BINARY_LENGTH;
    /// Challenge expiry in bank-local time.
    5 expires: Option<jiff::civil::DateTime>, 0;
    /// Designated TAN list.
    6 list_number: Option<sec::Secret<String>>, 20;
    /// Bank confirmation code.
    7 ben: Option<sec::Secret<String>>, 99;
    /// Designated TAN medium.
    8 medium: Option<sec::Secret<String>>, 32;
}

legacy_tan_layout! {
    Hitan5, "HITAN", 5, 9,
    |r| legacy_tan_response!(r)
        && (r.ben.is_none() || r.process == 2)
        && (r.hhd_uc.is_none() || r.challenge.is_some());
    /// Hash of the authorized order.
    1 order_hash: Option<sec::Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<sec::Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<sec::Secret<String>>, 2048;
    /// Opaque challenge for a coupled reader.
    4 hhd_uc: Option<sec::Secret<Vec<u8>>>, crate::wire::MAX_BINARY_LENGTH;
    /// Challenge expiry in bank-local time.
    5 expires: Option<jiff::civil::DateTime>, 0;
    /// Designated TAN list.
    6 list_number: Option<sec::Secret<String>>, 20;
    /// Bank confirmation code.
    7 ben: Option<sec::Secret<String>>, 99;
    /// Designated TAN medium.
    8 medium: Option<sec::Secret<String>>, 32;
}

tan_payload_hi!(
    Hitan6,
    "HITAN",
    6,
    crate::field::security::tan::ChallengeDetails,
    7
);

tan_payload_hi!(
    Hitan7,
    "HITAN",
    7,
    crate::field::security::tan::ChallengeDetails,
    7
);

legacy_params_payload!(
    Hitans1,
    1,
    Method1,
    |m, o| crate::field::security::legacy_params::valid(&m.id, o, !m.deferred)
        && (!m.deferred || m.lists.multiple_tans),
    signature
);

legacy_params_payload!(Hitans2, 2, Method2, |m, o| {
    crate::field::security::legacy_params::valid(&m.id, o, m.policy.dialog == 4)
});

legacy_params_payload!(Hitans3, 3, Method3, |m, o| {
    crate::field::security::legacy_params::valid(&m.base.id, o, m.base.policy.dialog == 4)
});

legacy_params_payload!(Hitans4, 4, Method4, |m, o| {
    crate::field::security::legacy_params::valid(&m.id, o, m.policy.dialog == 4)
});

legacy_params_payload!(Hitans5, 5, Method5, |m, o| {
    crate::field::security::legacy_params::valid(&m.id, o, m.policy.dialog == 4)
});

tan_advertisement!(Hitans6, 6);

tan_advertisement!(Hitans7, 7);

tan_registration_params!(Hitaus1, V1);

tan_registration_params!(Hitaus2, V2);

tan_registration_params!(Hitaus3, V3);

/// Reports consumption for one TAN list in the original layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hitaz1 {
    /// List metadata and individual TANs.
    pub report: crate::field::security::pintan::usage::Report,
}

/// Reports consumption for one TAN list with optional account details.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hitaz2 {
    /// List metadata and individual TANs.
    pub report: crate::field::security::pintan::usage::Report,
}

/// Advertises limits for TAN usage orders in the original layout.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hitazs1 {
    /// Common parameter fields.
    pub header: crate::field::job::JobParameters,
}

/// Advertises limits for TAN usage orders with optional date bounds.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hitazs2 {
    /// Common parameter fields.
    pub header: crate::field::job::JobParameters,
}

legacy_mobile_parameters!(Hitmls1, "HITMLS", 1);

mobile_parameters!(Hitmls2, "HITMLS", 2);

catalog_parameter_types! {
    Hitmvs3, "HITMVS", 3, {};
}

/// Specifies the data required by this bank for synchronization.
#[derive(Clone, Debug)]
pub struct Hitsys1 {
    /// Limits and signature requirements for the order.
    pub header: crate::field::job::JobParameters,
    /// Whether the order must include a card identifier.
    pub require_card_number: bool,
    /// Whether the order must include the card sequence identifier.
    pub require_card_sequence: bool,
}

/// General user parameters (`HIUPA:4`).
#[derive(Clone, Eq, PartialEq, ::serde::Deserialize)]
#[serde(try_from = "crate::field::administration::parameters::body::UserParameters")]
pub struct Hiupa4 {
    /// User to whom the parameters apply.
    pub user_id: String,
    /// Revision of the user parameter data.
    pub upd_version: u16,
    /// Authorization semantics of the transaction list.
    pub unlisted: crate::field::administration::parameters::UnlistedTransactions,
    /// Display name supplied by the bank.
    pub name: Option<String>,
    /// Bilateral extension text.
    pub extension: Option<String>,
}

redacted_debug!(Hiupa4, upd_version, unlisted);

impl crate::field::administration::NumberedPayload for Hiupa4 {}

impl crate::segments::SegmentPayload for Hiupa4 {
    const TYPE: &'static str = "HIUPA";
    const VERSION: u16 = 4;
}

/// Account-specific user parameters (`HIUPD:6`).
#[derive(Clone, Eq, PartialEq, ::serde::Deserialize)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hiupd6 {
    /// National account identification, absent for non-account transactions.
    pub account: Option<crate::field::NationalAccount>,
    /// International account number.
    pub iban: Option<crate::field::Iban>,
    /// Customer identifier.
    pub customer_id: String,
    /// Bank's account classification.
    pub account_type: Option<u16>,
    /// Account currency.
    pub currency: Option<crate::field::CurrencyCode>,
    /// Primary holder name.
    pub holder: String,
    /// Additional holder name.
    pub holder2: Option<String>,
    /// Account product description.
    pub product: Option<String>,
    /// Account-wide limit, exclusive of transaction limits.
    pub limit: Option<crate::field::administration::parameters::Limit>,
    /// Authorized business transactions in transmission order.
    pub permissions: Vec<crate::field::administration::parameters::Permission>,
    /// Account extension text (Formals E.3.1).
    pub extension: Option<String>,
}

redacted_debug!(Hiupd6, account_type, currency);

impl crate::field::administration::NumberedPayload for Hiupd6 {}

impl crate::segments::SegmentPayload for Hiupd6 {
    const TYPE: &'static str = "HIUPD";
    const VERSION: u16 = 6;
}

catalog_parameter_types! {
    Hiutas1, "HIUTAS", 1, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiutas2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiutas2ParameterUebersichtInstitutsverwalteterAuftraegeAnfordern::put", deserialize_with = "schema_layouts::RowHiutas2ParameterUebersichtInstitutsverwalteterAuftraegeAnfordern::required")] parameter_uebersicht_institutsverwalteter_auftraege_anfordern: schema_layouts::ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hivdbs3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHivdbs3ParameterVordruckbestellung::put", deserialize_with = "schema_layouts::RowHivdbs3ParameterVordruckbestellung::required")] parameter_vordruckbestellung: schema_layouts::ParameterVordruckbestellungV1,
);

/// Display metadata and transaction-specific bindings (`HIVISS:1`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hiviss1 {
    /// Bank limits for the parameterized transaction.
    pub header: crate::field::job::JobParameters,
    /// Ordered display datasets; two datasets may share an index.
    pub display_table: String,
    /// Ordered visualization instructions, one compound DE per transaction.
    pub rules: Vec<String>,
}

/// Pending transactions only, in MT 942 format.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hivmk1 {
    /// Bank-supplied statement bytes.
    #[serde(
        serialize_with = "crate::field::business::binary::serialize_document",
        deserialize_with = "crate::field::business::binary::deserialize_document"
    )]
    pub pending: Vec<u8>,
}

impl crate::segments::SegmentPayload for Hivmk1 {
    const TYPE: &'static str = "HIVMK";
    const VERSION: u16 = 1;
}

catalog_parameter_types! {
    Hivmks1, "HIVMKS", 1, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

/// Acknowledges an opt-out request.
#[derive(Clone, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hivoo1 {
    /// Identifier bound to the original payment order.
    #[serde(with = "crate::field::extensions::binary")]
    pub vop_id: Vec<u8>,
    /// Bank disclosure for the user authorizing the opt-out.
    #[serde(with = "crate::field::extensions::fields::OptionalText::<65535>")]
    pub disclosure: Option<String>,
}

redacted_debug!(Hivoo1);

/// Advertises the payment orders eligible for opt-out (`HIVOOS`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::field::extensions::vop::parameters::ParameterBody")]
pub struct Hivoos1 {
    /// Common bank job parameters.
    pub job: crate::field::job::JobParameters,
    /// Whether the opt-out disclosure may contain formatting markup.
    pub structured_disclosure: bool,
    /// Segment identifiers for eligible batch orders.
    pub payment_orders: Vec<String>,
}

/// Advertises support for confirming the verification result (`HIVPAS`).
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hivpas1 {
    /// Common bank job parameters; no job-specific group follows.
    pub job: crate::field::job::JobParameters,
}

/// Bank response to a verification request or continuation poll.
#[derive(Clone, Default, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::field::extensions::vop::result::ResponseSlots")]
pub struct Hivpp1 {
    /// Identifier released on completion, for use in subsequent authorization.
    /// Report completeness across deliveries is a dialog-level condition.
    pub vop_id: Option<Vec<u8>>,
    /// Optional validity limit for the identifier.
    pub expiry: Option<crate::field::extensions::Expiry>,
    /// Opaque identifier to return in the next poll.
    pub polling_id: Option<Vec<u8>>,
    /// Verification data, when available.
    pub result: Option<crate::field::extensions::vop::result::VerificationResult>,
    /// Disclosure to display before authorization despite a discrepancy.
    pub disclosure: Option<String>,
    /// Delay in seconds before requesting the next delivery.
    pub wait_seconds: Option<u8>,
}

redacted_debug!(Hivpp1, expiry, wait_seconds);

/// Advertises verification requirements and supported report formats (`HIVPPS`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::field::extensions::vop::parameters::ParameterBody")]
pub struct Hivpps1 {
    /// Common bank job parameters.
    pub job: crate::field::job::JobParameters,
    /// Maximum transactions per opt-in batch, or zero for unlimited.
    pub max_transactions: u32,
    /// Whether the disclosure may contain formatting markup.
    pub structured_disclosure: bool,
    /// Delivery mode for payment status reports.
    pub delivery: crate::field::extensions::vop::parameters::ReportDelivery,
    /// Whether batches containing just one transaction are permitted.
    pub single_order_batches: bool,
    /// Whether the customer may request a specific number of entries.
    pub allow_entry_count: bool,
    /// Semicolon-separated report schema URNs in one alphanumeric field.
    pub report_formats: String,
    /// Segment identifiers for orders requiring verification.
    pub payment_orders: Vec<String>,
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwdu5,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] umsatzauskunft: Vec<u8>,
);

catalog_layouts! {
    reference = true;
    Hiwdus5, "HIWDUS", 5, catalog_retention::Parameters<catalog_retention::RetentionDays>;
}

catalog_parameter_types! {
    Hiweks1, "HIWEKS", 1, {bestaetigungstext_strukturiert};
}

record!(Hiwfo2,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(Hiwfo3,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    exante_offenlegung_pdf: Option<Vec<u8>>,
    zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwfos2,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwfos2ParameterFondsorder::put", deserialize_with = "schema_layouts::RowHiwfos2ParameterFondsorder::required")] parameter_fondsorder: schema_layouts::ParameterFondsorderV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwfos3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwfos3ParameterFondsorder::put", deserialize_with = "schema_layouts::RowHiwfos3ParameterFondsorder::required")] parameter_fondsorder: schema_layouts::ParameterFondsorderV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwfp3,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartennummer::put", deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required")] festpreisangebotsnummer: String,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] wertpapierbezeichnung: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe", deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional")] wertpapiergruppe_text: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] nominalzinssatz: Option<crate::field::Decimal>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] nennwert: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Zinstermin::maybe", deserialize_with = "schema_layouts::RowHiwfp3Zinstermin::optional")] zinstermin: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe", deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional")] mindestabnahmebetrag: Option<crate::field::Amount>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::maybe", deserialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::optional")] einheit_der_effektennotiz: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] kurs: Option<crate::field::Decimal>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe", deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional")] ende_der_laufzeit: Option<jiff::civil::Date>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] einloesungskurs: Option<crate::field::Decimal>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] rendite: Option<crate::field::Decimal>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::maybe", deserialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::optional")] kontingentinformation: Option<String>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwfps3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwfps3ParameterFestpreisangebote::put", deserialize_with = "schema_layouts::RowHiwfps3ParameterFestpreisangebote::required")] parameter_festpreisangebote: schema_layouts::ParameterFestpreisangeboteV3,
);

record!(Hiwoa3,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    auftragsidentifikation_alt: Option<String>,
    ordernummer: Option<String>,
    ordernummer_alt: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(Hiwoa4,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    auftragsidentifikation_alt: Option<String>,
    ordernummer: Option<String>,
    ordernummer_alt: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwoas3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwoas3ParameterWertpapierorderaenderung::put", deserialize_with = "schema_layouts::RowHiwoas3ParameterWertpapierorderaenderung::required")] parameter_wertpapierorderaenderung: schema_layouts::ParameterWertpapierorderaenderungV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwoas4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwoas4ParameterWertpapierorderaenderung::put", deserialize_with = "schema_layouts::RowHiwoas4ParameterWertpapierorderaenderung::required")] parameter_wertpapierorderaenderung: schema_layouts::ParameterWertpapierorderaenderungV4,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwoh3,
    #[serde(serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::put", deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::required")] wertpapierorderstatus: String,
    ordersplitt: bool,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] wertpapierorder: Vec<u8>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
);

catalog_layouts! {
    reference = true;
    Hiwohs3, "HIWOHS", 3, catalog_retention::Parameters<catalog_retention::OrderHistory>;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpd6,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required")] depotaufstellung: Vec<u8>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpds6,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwpds6ParameterDepotaufstellung::put", deserialize_with = "schema_layouts::RowHiwpds6ParameterDepotaufstellung::required")] parameter_depotaufstellung: schema_layouts::ParameterDepotaufstellungV2,
);

record!(Hiwph3,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwphs3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwphs3ParameterWichtigeInformationen::put", deserialize_with = "schema_layouts::RowHiwphs3ParameterWichtigeInformationen::required")] parameter_wichtige_informationen: schema_layouts::ParameterWichtigeInformationenV2,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpi3,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] wertpapierbezeichnung: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiazk2Bemerkungen::maybe", deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::optional")] wertpapierinformation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::maybe", deserialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::optional")] grafikformat: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] grafik: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe", deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional")] weblink: Option<String>,
);

catalog_parameter_types! {
    Hiwpis3, "HIWPIS", 3, {depot_erforderlich};
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpk3,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put", deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required")] wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required")] wertpapierbezeichnung: String,
    #[serde(serialize_with = "schema_layouts::RowHiwpk3Boersenplatz::put", deserialize_with = "schema_layouts::RowHiwpk3Boersenplatz::required")] boersenplatz: String,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::put", deserialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::required")] einheit_der_effektennotiz: String,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe", deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional")] zeitbezug: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe", deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional")] wertpapierumsatz: Option<crate::field::Decimal>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] kassakurs: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] vorboerse: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] eroeffnungskurs: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] letzter_kurs: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] nachboerse: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] vortageskurs: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] jahreshoechststand: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] jahrestiefststand: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] ausgabepreis: Option<schema_layouts::BoersenkursV1>,
    #[serde(serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe", deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional")] ruecknahmepreis: Option<schema_layouts::BoersenkursV1>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpks3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwpks3ParameterWertpapierkurse::put", deserialize_with = "schema_layouts::RowHiwpks3ParameterWertpapierkurse::required")] parameter_wertpapierkurse: schema_layouts::ParameterWertpapierkurseV2,
);

record!(Hiwpo3,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    ausfuehrungsanzeige: Option<Vec<u8>>,
    wertpapierabrechnung: Option<Vec<u8>>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(Hiwpo4,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    ausfuehrungsanzeige: Option<Vec<u8>>,
    wertpapierabrechnung: Option<Vec<u8>>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(Hiwpo5,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    ordernummer_splitting: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    ausfuehrungsanzeige: Option<Vec<u8>>,
    wertpapierabrechnung: Option<Vec<u8>>,
    exante_offenlegung_pdf: Option<Vec<u8>>,
    zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpos3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::put", deserialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::required")] parameter_wertpapierorder: schema_layouts::ParameterWertpapierorderV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpos4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::put", deserialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::required")] parameter_wertpapierorder: schema_layouts::ParameterWertpapierorderV3,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwpos5,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwpos5ParameterWertpapierorder::put", deserialize_with = "schema_layouts::RowHiwpos5ParameterWertpapierorder::required")] parameter_wertpapierorder: schema_layouts::ParameterWertpapierorderV4,
);

record!(Hiwpr3,
    wertpapierbezeichnung: String,
    stammdaten_lieferbar: bool,
    kursdaten_lieferbar: bool,
    wertpapierinformationen_lieferbar: bool,
    wertpapierreferenz: Vec<schema_layouts::WertpapierreferenzV2>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwprs3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwprs3ParameterWertpapierreferenznummern::put", deserialize_with = "schema_layouts::RowHiwprs3ParameterWertpapierreferenznummern::required")] parameter_wertpapierreferenznummern: schema_layouts::ParameterWertpapierreferenznummernV2,
);

record!(Hiwps3,
    erneutes_senden_erforderlich: bool,
    auftragsidentifikation: Option<String>,
    ordernummer: Option<String>,
    wertpapierorderstatus: Option<String>,
    auftragsbezogene_informationen: Option<String>,
    wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
);

catalog_parameter_types! {
    Hiwpss3, "HIWPSS", 3, {depot_erforderlich, wichtige_informationen_verpflichtend};
}

record!(Hiwsd3,
    wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    wertpapierbezeichnung: String,
    einheit_der_effektennotiz: String,
    wertpapierkategorie: String,
    wertpapierart: Option<u64>,
    wertpapiergruppe: Option<String>,
    wertpapierart_text: Option<String>,
    depotwaehrung: Option<crate::field::CurrencyCode>,
    abrechnungswaehrung: Option<crate::field::CurrencyCode>,
    ordern_moeglich: Option<String>,
    risikoklasse_des_wertpapiers: Option<String>,
    emittent: Option<u64>,
    weitere_informationen: Option<String>,
    stammdaten_aktien: Option<schema_layouts::StammdatenAktienV2>,
    stammdaten_renten: Option<schema_layouts::StammdatenRentenV2>,
    stammdaten_fonds: Option<schema_layouts::StammdatenFondsV1>,
    stammdaten_optionsscheine: Option<schema_layouts::StammdatenOptionsscheineV1>,
    boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
);

record!(Hiwsd4,
    wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    wertpapierbezeichnung: String,
    einheit_der_effektennotiz: String,
    wertpapierkategorie: String,
    wertpapierart: Option<u64>,
    wertpapiergruppe: Option<String>,
    wertpapierart_text: Option<String>,
    kennzeichen_komplexes_finanzinstrument: Option<String>,
    bestexecutionboersenplatz: Option<String>,
    depot: Option<crate::field::NationalAccount>,
    kennzeichen_executiononlydepot: Option<bool>,
    direkthandeldepot: Option<bool>,
    depotwaehrung: Option<crate::field::CurrencyCode>,
    abrechnungswaehrung: Option<crate::field::CurrencyCode>,
    ordern_moeglich: Option<String>,
    risikoklasse_des_wertpapiers: Option<String>,
    emittent: Option<u64>,
    weitere_informationen: Option<String>,
    stammdaten_aktien: Option<schema_layouts::StammdatenAktienV2>,
    stammdaten_renten: Option<schema_layouts::StammdatenRentenV2>,
    stammdaten_fonds: Option<schema_layouts::StammdatenFondsV2>,
    stammdaten_optionsscheine: Option<schema_layouts::StammdatenOptionsscheineV1>,
    boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
);

record!(Hiwsd5,
    wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    wertpapierbezeichnung: String,
    einheit_der_effektennotiz: String,
    wertpapierkategorie: String,
    wertpapierart: Option<u64>,
    wertpapiergruppe: Option<String>,
    wertpapierart_text: Option<String>,
    kennzeichen_komplexes_finanzinstrument: Option<String>,
    bestexecutionboersenplatz: Option<String>,
    depot: Option<crate::field::NationalAccount>,
    kennzeichen_executiononlydepot: Option<bool>,
    direkthandeldepot: Option<bool>,
    depotwaehrung: Option<crate::field::CurrencyCode>,
    abrechnungswaehrung: Option<crate::field::CurrencyCode>,
    ordern_moeglich: Option<String>,
    risikoklasse_des_wertpapiers: Option<String>,
    emittent: Option<u64>,
    weitere_informationen: Option<String>,
    stammdaten_aktien: Option<schema_layouts::StammdatenAktienV2>,
    stammdaten_renten: Option<schema_layouts::StammdatenRentenV2>,
    stammdaten_fonds: Option<schema_layouts::StammdatenFondsV2>,
    stammdaten_optionsscheine: Option<schema_layouts::StammdatenOptionsscheineV1>,
    kennzeichen_priiprelevantes_wertpapier: bool,
    priipsidentifikation: Option<String>,
    link_kid_wai: Option<String>,
    versionsnummer_link_kid_wai: Option<String>,
    hinweistext_link_kid_wai: Option<String>,
    boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwsds3,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::put", deserialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::required")] parameter_wertpapierstammdaten: schema_layouts::ParameterWertpapierstammdatenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwsds4,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::put", deserialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::required")] parameter_wertpapierstammdaten: schema_layouts::ParameterWertpapierstammdatenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwsds5,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::put", deserialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::required")] parameter_wertpapierstammdaten: schema_layouts::ParameterWertpapierstammdatenV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hiwso3,
    #[serde(serialize_with = "schema_layouts::RowHifga4Anlagekonto::put", deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required")] depot: crate::field::NationalAccount,
    #[serde(serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::put", deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::required")] wertpapierorderstatus: String,
    ordersplitt: bool,
    order_aenderbar: bool,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] auftragsidentifikation: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe", deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional")] ordernummer: Option<String>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] vormerkungszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe", deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional")] gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] ausfuehrungsanzeige: Option<Vec<u8>>,
    #[serde(serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe", deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional")] wertpapierabrechnung: Option<Vec<u8>>,
);

catalog_layouts! {
    reference = true;
    Hiwsos3, "HIWSOS", 3, catalog_retention::Parameters<catalog_retention::Inquiry>;
}

catalog_layouts! {
    reference = true;
    Hiwsos4, "HIWSOS", 4, catalog_retention::Parameters<catalog_retention::StatusInquiry>;
}

catalog_layouts! {
    reference = true;
    Hiwsos5, "HIWSOS", 5, catalog_retention::Parameters<catalog_retention::StatusInquiry>;
}

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hizdas1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHizdas1ParameterAendernAusfuehrungsdatumZahlungsverkehrsdatei::put", deserialize_with = "schema_layouts::RowHizdas1ParameterAendernAusfuehrungsdatumZahlungsverkehrsdatei::required")] parameter_aendern_ausfuehrungsdatum_zahlungsverkehrsdatei: schema_layouts::ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1,
);

record!(#[derive(::serde::Deserialize, ::serde::Serialize)] Hizdfs1,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put", deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required")] maximale_anzahl_auftraege: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put", deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required")] anzahl_signaturen_mindestens: u64,
    #[serde(serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put", deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required")] sicherheitsklasse: crate::field::job::SecurityClass,
    #[serde(serialize_with = "schema_layouts::RowHizdfs1ParameterZahlungsverkehrsdateiFreigeben::put", deserialize_with = "schema_layouts::RowHizdfs1ParameterZahlungsverkehrsdateiFreigeben::required")] parameter_zahlungsverkehrsdatei_freigeben: schema_layouts::ParameterZahlungsverkehrsdateiFreigebenV1,
);

catalog_parameter_types! {
    Hizdls1, "HIZDLS", 1, {};
}
