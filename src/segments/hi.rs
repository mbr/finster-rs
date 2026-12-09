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

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = "HITANS";
            const VERSION: u16 = $version;
        }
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

/// Decoded `Hiaoms2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiaoms2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_auslandsueberweisung_ohne_meldeteil`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2ParameterAuslandsueberweisungOhneMeldeteil::put",
        deserialize_with = "schema_layouts::RowHiaoms2ParameterAuslandsueberweisungOhneMeldeteil::required"
    )]
    pub parameter_auslandsueberweisung_ohne_meldeteil:
        schema_layouts::ParameterAuslandsueberweisungOhneMeldeteilV2,
}

/// Decoded `Hiape1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiape1 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dokumentid: Option<String>,
}

catalog_parameter_types! {
    Hiapes1, "HIAPES", 1, {};
}

/// Decoded `Hiapn1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiapn1 {
    /// Table field `bestaetigungstext`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::required"
    )]
    pub bestaetigungstext: String,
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

catalog_parameter_types! {
    Hiapns1, "HIAPNS", 1, {bestaetigungstext_strukturiert, willenserklaerung_erforderlich};
}

/// Decoded `Hiaubs6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiaubs6 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_auslandsueberweisung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::put",
        deserialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::required"
    )]
    pub parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV1,
}

/// Decoded `Hiaubs7` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiaubs7 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_auslandsueberweisung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::put",
        deserialize_with = "schema_layouts::RowHiaubs6ParameterAuslandsueberweisung::required"
    )]
    pub parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV1,
}

/// Decoded `Hiaubs8` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiaubs8 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_auslandsueberweisung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::put",
        deserialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::required"
    )]
    pub parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV2,
}

/// Decoded `Hiaubs9` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiaubs9 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_auslandsueberweisung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::put",
        deserialize_with = "schema_layouts::RowHiaubs8ParameterAuslandsueberweisung::required"
    )]
    pub parameter_auslandsueberweisung: schema_layouts::ParameterAuslandsueberweisungV2,
}

/// Decoded `Hiazk2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiazk2 {
    /// Table field `kartenart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenart::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartenart::required"
    )]
    pub kartenart: u64,
    /// Table field `kartenbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub kartenbezeichnung: String,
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
    /// Table field `kartenlimit`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub kartenlimit: Option<crate::field::Amount>,
    /// Table field `bemerkungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Bemerkungen::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::optional"
    )]
    pub bemerkungen: Option<String>,
}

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

/// Decoded `Hibbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibbs1 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `auftrag_loeschbar`.
    pub auftrag_loeschbar: Option<bool>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
}

/// Decoded `Hibbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibbs2 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs2Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHibbs2Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
    /// Table field `status_sepaauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::optional"
    )]
    pub status_sepaauftrag: Option<String>,
}

catalog_parameter_types! {
    Hibbss1, "HIBBSS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

/// Decoded `Hibbss2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibbss2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_bestand_terminierter_sepafirmeneinzellastschriften`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbss2ParameterBestandTerminierterSepafirmeneinzellastschriften::put",
        deserialize_with = "schema_layouts::RowHibbss2ParameterBestandTerminierterSepafirmeneinzellastschriften::required"
    )]
    pub parameter_bestand_terminierter_sepafirmeneinzellastschriften:
        schema_layouts::ParameterBestandTerminierterSepafirmeneinzellastschriftenV2,
}

/// Decoded `Hibmb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibmb1 {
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

catalog_parameter_types! {
    Hibmbs1, "HIBMBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

business_transactions_hi! {
    Hibme1(OrderReceipt) = ("HIBME", 1);
}

business_transactions_hi! {
    Hibme2(OrderReceipt) = ("HIBME", 2);
}

/// Decoded `Hibmes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibmes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepafirmensammellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHibmes1ParameterTerminierteSepafirmensammellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHibmes1ParameterTerminierteSepafirmensammellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepafirmensammellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepafirmensammellastschriftEinreichenV1,
}

/// Decoded `Hibmes2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibmes2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepafirmensammellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHibmes2ParameterTerminierteSepafirmensammellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHibmes2ParameterTerminierteSepafirmensammellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepafirmensammellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepafirmensammellastschriftEinreichenV2,
}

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

/// Decoded `Hibsas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibsas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepafirmeneinzellastschrift_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHibsas1ParameterTerminierteSepafirmeneinzellastschriftAendern::put",
        deserialize_with = "schema_layouts::RowHibsas1ParameterTerminierteSepafirmeneinzellastschriftAendern::required"
    )]
    pub parameter_terminierte_sepafirmeneinzellastschrift_aendern:
        schema_layouts::ParameterTerminierteSepafirmeneinzellastschriftAendernV1,
}

business_transactions_hi! {
    Hibse1(OrderReceipt) = ("HIBSE", 1);
}

business_transactions_hi! {
    Hibse2(OrderReceipt) = ("HIBSE", 2);
}

/// Decoded `Hibses1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibses1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepafirmeneinzellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHibses1ParameterTerminierteSepafirmeneinzellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHibses1ParameterTerminierteSepafirmeneinzellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepafirmeneinzellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1,
}

/// Decoded `Hibses2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibses2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepafirmeneinzellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHibses2ParameterTerminierteSepafirmeneinzellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHibses2ParameterTerminierteSepafirmeneinzellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepafirmeneinzellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2,
}

/// Decoded `Hibsls1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibsls1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_loeschung_terminierter_sepafirmeneinzellastschriften`.
    #[serde(
        serialize_with = "schema_layouts::RowHibsls1ParameterLoeschungTerminierterSepafirmeneinzellastschriften::put",
        deserialize_with = "schema_layouts::RowHibsls1ParameterLoeschungTerminierterSepafirmeneinzellastschriften::required"
    )]
    pub parameter_loeschung_terminierter_sepafirmeneinzellastschriften:
        schema_layouts::ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1,
}

catalog_parameter_types! {
    Hibvas1, "HIBVAS", 1, {offline_autorisierungslimit_erforderlich};
}

/// Decoded `Hibvb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibvb1 {
    /// Table field `redirect_url`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe",
        deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional"
    )]
    pub redirect_url: Option<String>,
}

catalog_parameter_types! {
    Hibvbs1, "HIBVBS", 1, {};
}

catalog_parameter_types! {
    Hibvds1, "HIBVDS", 1, {};
}

/// Decoded `Hibves1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibves1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_epaymentvertrag_entsperren_status_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHibves1ParameterEpaymentvertragEntsperrenStatusAendern::put",
        deserialize_with = "schema_layouts::RowHibves1ParameterEpaymentvertragEntsperrenStatusAendern::required"
    )]
    pub parameter_epaymentvertrag_entsperren_status_aendern:
        schema_layouts::ParameterEpaymentvertragEntsperrenStatusAendernV1,
}

/// Decoded `Hibvp1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibvp1 {
    /// Table field `redirect_url`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe",
        deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional"
    )]
    pub redirect_url: Option<String>,
}

/// Decoded `Hibvps1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibvps1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_epaymentvertrag_aenderung_passwort`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvps1ParameterEpaymentvertragAenderungPasswort::put",
        deserialize_with = "schema_layouts::RowHibvps1ParameterEpaymentvertragAenderungPasswort::required"
    )]
    pub parameter_epaymentvertrag_aenderung_passwort:
        schema_layouts::ParameterEpaymentvertragAenderungPasswortV1,
}

/// Decoded `Hibvr1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibvr1 {
    /// Table field `redirect_url`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvb1RedirectUrl::maybe",
        deserialize_with = "schema_layouts::RowHibvb1RedirectUrl::optional"
    )]
    pub redirect_url: Option<String>,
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

/// Decoded `Hibvrs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibvrs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_epaymentvertrag_registrierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvrs1ParameterEpaymentvertragRegistrierung::put",
        deserialize_with = "schema_layouts::RowHibvrs1ParameterEpaymentvertragRegistrierung::required"
    )]
    pub parameter_epaymentvertrag_registrierung:
        schema_layouts::ParameterEpaymentvertragRegistrierungV1,
}

/// Decoded `Hibvs1` table.
pub struct Hibvs1 {
    /// Table field `liste_epaymentreferenzkonten`.
    pub liste_epaymentreferenzkonten: Option<schema_layouts::ListeEpaymentreferenzkontenV1>,
    /// Table field `auswahlliste_moeglicher_epaymentreferenzkonten`.
    pub auswahlliste_moeglicher_epaymentreferenzkonten:
        Option<schema_layouts::AuswahllisteMoeglicherEpaymentreferenzkontenV1>,
    /// Table field `epaymentbenutzername`.
    pub epaymentbenutzername: Option<String>,
    /// Table field `anrede`.
    pub anrede: Option<String>,
    /// Table field `titel`.
    pub titel: Option<String>,
    /// Table field `vorname`.
    pub vorname: Option<String>,
    /// Table field `name`.
    pub name: Option<String>,
    /// Table field `geburtsdatum`.
    pub geburtsdatum: Option<jiff::civil::Date>,
    /// Table field `lieferadresse`.
    pub lieferadresse: Option<schema_layouts::LieferadresseV1>,
    /// Table field `liste_emailadressen`.
    pub liste_emailadressen: Option<schema_layouts::ListeEmailadressenV1>,
    /// Table field `liste_telefonnummern`.
    pub liste_telefonnummern: Option<schema_layouts::ListeTelefonnummernV1>,
    /// Table field `epaymentvertrag_registrieren`.
    pub epaymentvertrag_registrieren: Option<bool>,
    /// Table field `epaymentvertrag_aendern`.
    pub epaymentvertrag_aendern: Option<bool>,
    /// Table field `epaymentvertrag_sperren`.
    pub epaymentvertrag_sperren: Option<bool>,
    /// Table field `epaymentvertrag_entsperren`.
    pub epaymentvertrag_entsperren: Option<bool>,
    /// Table field `epaymentvertrag_deregistrieren`.
    pub epaymentvertrag_deregistrieren: Option<bool>,
    /// Table field `epaymentstatus`.
    pub epaymentstatus: Option<String>,
    /// Table field `sperre_bezahlfunktion`.
    pub sperre_bezahlfunktion: Option<bool>,
    /// Table field `epayment_zwei_faktor_authentifizierung_immer_nutzen`.
    pub epayment_zwei_faktor_authentifizierung_immer_nutzen: Option<bool>,
    /// Table field `zeitpunkt_der_anlage`.
    pub zeitpunkt_der_anlage: Option<jiff::civil::Date>,
    /// Table field `datum_der_schliessung`.
    pub datum_der_schliessung: Option<jiff::civil::Date>,
    /// Table field `offline_autorisierungslimit`.
    pub offline_autorisierungslimit: Option<crate::field::Decimal>,
    /// Table field `epaymentpasswort`.
    pub epaymentpasswort: Option<String>,
    /// Table field `tanmediumliste`.
    pub tanmediumliste: Vec<schema_layouts::TanmediumlisteV4>,
}

/// Decoded `Hibvss1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hibvss1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_abfrage_epaymentstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHibvss1ParameterAbfrageEpaymentstatus::put",
        deserialize_with = "schema_layouts::RowHibvss1ParameterAbfrageEpaymentstatus::required"
    )]
    pub parameter_abfrage_epaymentstatus: schema_layouts::ParameterAbfrageEpaymentstatusV1,
}

catalog_layouts! {
    reference = true;
    Hican1, "HICAN", 1, catalog_turnover::CamtReport;
}

/// Decoded `Hicans7` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicans7 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kontoumsaetze_neu_camt`.
    #[serde(
        serialize_with = "schema_layouts::RowHicans7ParameterKontoumsaetzeNeuCamt::put",
        deserialize_with = "schema_layouts::RowHicans7ParameterKontoumsaetzeNeuCamt::required"
    )]
    pub parameter_kontoumsaetze_neu_camt: schema_layouts::ParameterKontoumsaetzeNeuCamtV1,
}

catalog_layouts! {
    reference = true;
    Hicaz1, "HICAZ", 1, catalog_turnover::CamtReport;
}

catalog_layouts! {
    reference = true;
    Hicazs1, "HICAZS", 1, catalog_turnover::CamtParameters;
}

/// Decoded `Hiccms1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiccms1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepasammelueberweisung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiccms1ParameterSepasammelueberweisung::put",
        deserialize_with = "schema_layouts::RowHiccms1ParameterSepasammelueberweisung::required"
    )]
    pub parameter_sepasammelueberweisung: schema_layouts::ParameterSepasammelueberweisungV1,
}

catalog_parameter_types! {
    Hiccss1, "HICCSS", 1, {};
}

/// Decoded `Hicda1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicda1 {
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
        serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe",
        deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional"
    )]
    pub aussetzung: Option<schema_layouts::AussetzungV3>,
}

/// Decoded `Hicdas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicdas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauerauftragsaenderungsvormerkungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHicdas1ParameterSepadauerauftragsaenderungsvormerkungen::put",
        deserialize_with = "schema_layouts::RowHicdas1ParameterSepadauerauftragsaenderungsvormerkungen::required"
    )]
    pub parameter_sepadauerauftragsaenderungsvormerkungen:
        schema_layouts::ParameterSepadauerauftragsaenderungsvormerkungenV1,
}

/// Decoded `Hicdb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicdb1 {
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
        serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe",
        deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional"
    )]
    pub aussetzung: Option<schema_layouts::AussetzungV3>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
    /// Table field `auftrag_aussetzbar`.
    pub auftrag_aussetzbar: Option<bool>,
    /// Table field `auftrag_loeschbar`.
    pub auftrag_loeschbar: Option<bool>,
}

/// Decoded `Hicdbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicdbs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauerauftragsbestand`.
    #[serde(
        serialize_with = "schema_layouts::RowHicdbs1ParameterSepadauerauftragsbestand::put",
        deserialize_with = "schema_layouts::RowHicdbs1ParameterSepadauerauftragsbestand::required"
    )]
    pub parameter_sepadauerauftragsbestand: schema_layouts::ParameterSepadauerauftragsbestandV1,
}

/// Decoded `Hicde1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicde1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
}

/// Decoded `Hicdes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicdes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauerauftrag_einrichten`.
    #[serde(
        serialize_with = "schema_layouts::RowHicdes1ParameterSepadauerauftragEinrichten::put",
        deserialize_with = "schema_layouts::RowHicdes1ParameterSepadauerauftragEinrichten::required"
    )]
    pub parameter_sepadauerauftrag_einrichten:
        schema_layouts::ParameterSepadauerauftragEinrichtenV1,
}

catalog_layouts! {
    reference = true;
    Hicdls1, "HICDLS", 1, catalog_retention::Parameters<catalog_retention::SepaDeletion>;
}

business_transactions_hi! {
    Hicdn1(ChangedOrder) = ("HICDN", 1);
}

/// Decoded `Hicdns1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicdns1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauerauftrag_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHicdns1ParameterSepadauerauftragAendern::put",
        deserialize_with = "schema_layouts::RowHicdns1ParameterSepadauerauftragAendern::required"
    )]
    pub parameter_sepadauerauftrag_aendern: schema_layouts::ParameterSepadauerauftragAendernV1,
}

business_transactions_hi! {
    Hicdu1(ChangedOrder) = ("HICDU", 1);
}

/// Decoded `Hicdus1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicdus1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauerauftrag_aussetzen`.
    #[serde(
        serialize_with = "schema_layouts::RowHicdus1ParameterSepadauerauftragAussetzen::put",
        deserialize_with = "schema_layouts::RowHicdus1ParameterSepadauerauftragAussetzen::required"
    )]
    pub parameter_sepadauerauftrag_aussetzen: schema_layouts::ParameterSepadauerauftragAussetzenV1,
}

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

/// Decoded `Hicmb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicmb1 {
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

catalog_parameter_types! {
    Hicmbs1, "HICMBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

business_transactions_hi! {
    Hicme1(OrderReceipt) = ("HICME", 1);
}

/// Decoded `Hicmes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicmes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepasammelueberweisung_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHicmes1ParameterTerminierteSepasammelueberweisungEinreichen::put",
        deserialize_with = "schema_layouts::RowHicmes1ParameterTerminierteSepasammelueberweisungEinreichen::required"
    )]
    pub parameter_terminierte_sepasammelueberweisung_einreichen:
        schema_layouts::ParameterTerminierteSepasammelueberweisungEinreichenV1,
}

catalog_parameter_types! {
    Hicmls1, "HICMLS", 1, {};
}

/// Decoded `Hicmus1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicmus1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sammeleilzahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHicmus1ParameterSammeleilzahlung::put",
        deserialize_with = "schema_layouts::RowHicmus1ParameterSammeleilzahlung::required"
    )]
    pub parameter_sammeleilzahlung: schema_layouts::ParameterSammeleilzahlungV1,
}

business_transactions_hi! {
    Hicsa1(ChangedOrder) = ("HICSA", 1);
}

catalog_layouts! {
    reference = true;
    Hicsas1, "HICSAS", 1, catalog_retention::Parameters<catalog_retention::LeadTime>;
}

/// Decoded `Hicsb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicsb1 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `auftrag_loeschbar`.
    pub auftrag_loeschbar: Option<bool>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
}

/// Decoded `Hicsb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicsb2 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs2Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHibbs2Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
    /// Table field `status_sepaauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::optional"
    )]
    pub status_sepaauftrag: Option<String>,
}

catalog_parameter_types! {
    Hicsbs1, "HICSBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

/// Decoded `Hicsbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicsbs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_bestand_terminierter_sepaueberweisungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHicsbs2ParameterBestandTerminierterSepaueberweisungen::put",
        deserialize_with = "schema_layouts::RowHicsbs2ParameterBestandTerminierterSepaueberweisungen::required"
    )]
    pub parameter_bestand_terminierter_sepaueberweisungen:
        schema_layouts::ParameterBestandTerminierterSepaueberweisungenV2,
}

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

/// Decoded `Hicsus1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicsus1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eilzahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHicsus1ParameterEilzahlung::put",
        deserialize_with = "schema_layouts::RowHicsus1ParameterEilzahlung::required"
    )]
    pub parameter_eilzahlung: schema_layouts::ParameterEilzahlungV1,
}

/// Decoded `Hictas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hictas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_ausloesen_von_ctransaktionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHictas1ParameterAusloesenVonCtransaktionen::put",
        deserialize_with = "schema_layouts::RowHictas1ParameterAusloesenVonCtransaktionen::required"
    )]
    pub parameter_ausloesen_von_ctransaktionen:
        schema_layouts::ParameterAusloesenVonCtransaktionenV1,
}

/// Decoded `Hictd1` table.
pub struct Hictd1 {
    /// Table field `kontoverbindung_international`.
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `sepa_descriptor`.
    pub sepa_descriptor: String,
    /// Table field `sepa_pain_message`.
    pub sepa_pain_message: Vec<u8>,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: String,
    /// Table field `informationen_zur_referenz`.
    pub informationen_zur_referenz: Vec<schema_layouts::InformationenZurReferenzV1>,
}

/// Decoded `Hictds1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hictds1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_auftragsdetails_fuer_ctransaktionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHictds1ParameterAuftragsdetailsFuerCtransaktionen::put",
        deserialize_with = "schema_layouts::RowHictds1ParameterAuftragsdetailsFuerCtransaktionen::required"
    )]
    pub parameter_auftragsdetails_fuer_ctransaktionen:
        schema_layouts::ParameterAuftragsdetailsFuerCtransaktionenV1,
}

/// Decoded `Hicub1` table.
pub struct Hicub1 {
    /// Table field `kontoverbindung_international`.
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `angaben_zu_empfaengerkonten`.
    pub angaben_zu_empfaengerkonten: Vec<schema_layouts::AngabenZuEmpfaengerkontenV1>,
}

catalog_parameter_types! {
    Hicubs1, "HICUBS", 1, {eingabe_anzahl_eintraege_erlaubt};
}

/// Decoded `Hicums1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicums1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepaueberweisung_auf_ein_empfaengerkonto`.
    #[serde(
        serialize_with = "schema_layouts::RowHicums1ParameterSepaueberweisungAufEinEmpfaengerkonto::put",
        deserialize_with = "schema_layouts::RowHicums1ParameterSepaueberweisungAufEinEmpfaengerkonto::required"
    )]
    pub parameter_sepaueberweisung_auf_ein_empfaengerkonto:
        schema_layouts::ParameterSepaueberweisungAufEinEmpfaengerkontoV1,
}

catalog_parameter_types! {
    Hicvas1, "HICVAS", 1, {};
}

/// Decoded `Hicvb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hicvb1 {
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

/// Decoded `Hidbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidbs1 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `auftrag_loeschbar`.
    pub auftrag_loeschbar: Option<bool>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
}

/// Decoded `Hidbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidbs2 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs2Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHibbs2Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    /// Table field `auftrag_aenderbar`.
    pub auftrag_aenderbar: Option<bool>,
    /// Table field `status_sepaauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHibbs2StatusSepaauftrag::optional"
    )]
    pub status_sepaauftrag: Option<String>,
}

catalog_parameter_types! {
    Hidbss1, "HIDBSS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

/// Decoded `Hidbss2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidbss2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_bestand_terminierter_sepaeinzellastschriften`.
    #[serde(
        serialize_with = "schema_layouts::RowHidbss2ParameterBestandTerminierterSepaeinzellastschriften::put",
        deserialize_with = "schema_layouts::RowHidbss2ParameterBestandTerminierterSepaeinzellastschriften::required"
    )]
    pub parameter_bestand_terminierter_sepaeinzellastschriften:
        schema_layouts::ParameterBestandTerminierterSepaeinzellastschriftenV2,
}

/// Decoded `Hidda1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidda1 {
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
        serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe",
        deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional"
    )]
    pub aussetzung: Option<schema_layouts::AussetzungV3>,
}

/// Decoded `Hiddas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauereinzellastschriftaenderungsvormerkungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHiddas1ParameterSepadauereinzellastschriftaenderungsvormerkungen::put",
        deserialize_with = "schema_layouts::RowHiddas1ParameterSepadauereinzellastschriftaenderungsvormerkungen::required"
    )]
    pub parameter_sepadauereinzellastschriftaenderungsvormerkungen:
        schema_layouts::ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1,
}

/// Decoded `Hiddb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddb1 {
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
        serialize_with = "schema_layouts::RowHicda1Aussetzung::maybe",
        deserialize_with = "schema_layouts::RowHicda1Aussetzung::optional"
    )]
    pub aussetzung: Option<schema_layouts::AussetzungV3>,
}

/// Decoded `Hiddbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddbs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauereinzellastschriftbestand`.
    #[serde(
        serialize_with = "schema_layouts::RowHiddbs1ParameterSepadauereinzellastschriftbestand::put",
        deserialize_with = "schema_layouts::RowHiddbs1ParameterSepadauereinzellastschriftbestand::required"
    )]
    pub parameter_sepadauereinzellastschriftbestand:
        schema_layouts::ParameterSepadauereinzellastschriftbestandAbrufenV1,
}

business_transactions_hi! {
    Hidde1(OrderReceipt) = ("HIDDE", 1);
}

/// Decoded `Hiddes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauereinzellastschrift_einrichten`.
    #[serde(
        serialize_with = "schema_layouts::RowHiddes1ParameterSepadauereinzellastschriftEinrichten::put",
        deserialize_with = "schema_layouts::RowHiddes1ParameterSepadauereinzellastschriftEinrichten::required"
    )]
    pub parameter_sepadauereinzellastschrift_einrichten:
        schema_layouts::ParameterSepadauereinzellastschriftEinrichtenV1,
}

/// Decoded `Hiddls1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddls1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauereinzellastschrift_loeschen`.
    #[serde(
        serialize_with = "schema_layouts::RowHiddls1ParameterSepadauereinzellastschriftLoeschen::put",
        deserialize_with = "schema_layouts::RowHiddls1ParameterSepadauereinzellastschriftLoeschen::required"
    )]
    pub parameter_sepadauereinzellastschrift_loeschen:
        schema_layouts::ParameterSepadauereinzellastschriftLoeschenV1,
}

business_transactions_hi! {
    Hiddn1(ChangedOrder) = ("HIDDN", 1);
}

/// Decoded `Hiddns1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddns1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauereinzellastschrift_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHiddns1ParameterSepadauereinzellastschriftAendern::put",
        deserialize_with = "schema_layouts::RowHiddns1ParameterSepadauereinzellastschriftAendern::required"
    )]
    pub parameter_sepadauereinzellastschrift_aendern:
        schema_layouts::ParameterSepadauereinzellastschriftAendernV1,
}

business_transactions_hi! {
    Hiddu1(ChangedOrder) = ("HIDDU", 1);
}

/// Decoded `Hiddus1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiddus1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepadauereinzellastschrift_aussetzen`.
    #[serde(
        serialize_with = "schema_layouts::RowHiddus1ParameterSepadauereinzellastschriftAussetzen::put",
        deserialize_with = "schema_layouts::RowHiddus1ParameterSepadauereinzellastschriftAussetzen::required"
    )]
    pub parameter_sepadauereinzellastschrift_aussetzen:
        schema_layouts::ParameterSepadauereinzellastschriftAussetzenV1,
}

/// Decoded `Hidmb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidmb1 {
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

catalog_parameter_types! {
    Hidmbs1, "HIDMBS", 1, {eingabe_anzahl_eintraege_erlaubt, zeitraum_moeglich};
}

business_transactions_hi! {
    Hidmc1(OrderReceipt) = ("HIDMC", 1);
}

/// Decoded `Hidmcs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidmcs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepacor1sammellastschrift`.
    #[serde(
        serialize_with = "schema_layouts::RowHidmcs1ParameterTerminierteSepacor1sammellastschrift::put",
        deserialize_with = "schema_layouts::RowHidmcs1ParameterTerminierteSepacor1sammellastschrift::required"
    )]
    pub parameter_terminierte_sepacor1sammellastschrift:
        schema_layouts::ParameterTerminierteSepacor1sammellastschriftV1,
}

business_transactions_hi! {
    Hidme1(OrderReceipt) = ("HIDME", 1);
}

business_transactions_hi! {
    Hidme2(OrderReceipt) = ("HIDME", 2);
}

/// Decoded `Hidmes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidmes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepasammellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidmes1ParameterTerminierteSepasammellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHidmes1ParameterTerminierteSepasammellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepasammellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepasammellastschriftEinreichenV1,
}

/// Decoded `Hidmes2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidmes2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepasammellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidmes2ParameterTerminierteSepasammellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHidmes2ParameterTerminierteSepasammellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepasammellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepasammellastschriftEinreichenV2,
}

catalog_parameter_types! {
    Hidmls1, "HIDMLS", 1, {};
}

business_transactions_hi! {
    Hidsa1(ChangedOrder) = ("HIDSA", 1);
}

/// Decoded `Hidsas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidsas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepaeinzellastschrift_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsas1ParameterTerminierteSepaeinzellastschriftAendern::put",
        deserialize_with = "schema_layouts::RowHidsas1ParameterTerminierteSepaeinzellastschriftAendern::required"
    )]
    pub parameter_terminierte_sepaeinzellastschrift_aendern:
        schema_layouts::ParameterTerminierteSepaeinzellastschriftAendernV1,
}

/// Decoded `Hidsb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidsb1 {
    /// Table field `kontoverbindung_international_kunde`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international_kunde: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `buchungszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::put",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::required"
    )]
    pub buchungszeitpunkt: schema_layouts::ZeitstempelV1,
    /// Table field `betrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Betrag::put",
        deserialize_with = "schema_layouts::RowHidsb1Betrag::required"
    )]
    pub betrag: schema_layouts::PositiverBetragV1,
    /// Table field `kontoverbindung_international_zahlungsempfaenger`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international_zahlungsempfaenger:
        schema_layouts::KontoverbindungInternationalV1,
    /// Table field `name_zahlungsempfaenger`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub name_zahlungsempfaenger: String,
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
    /// Table field `valuta`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub valuta: Option<jiff::civil::Date>,
    /// Table field `widerrufen`.
    pub widerrufen: bool,
    /// Table field `datum_widerrufen`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub datum_widerrufen: Option<jiff::civil::Date>,
}

catalog_layouts! {
    reference = true;
    Hidsbs1, "HIDSBS", 1, catalog_retention::Parameters<catalog_retention::DisputableDebits>;
}

business_transactions_hi! {
    Hidsc1(OrderReceipt) = ("HIDSC", 1);
}

/// Decoded `Hidscs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidscs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepacor1einzellastschrift`.
    #[serde(
        serialize_with = "schema_layouts::RowHidscs1ParameterTerminierteSepacor1einzellastschrift::put",
        deserialize_with = "schema_layouts::RowHidscs1ParameterTerminierteSepacor1einzellastschrift::required"
    )]
    pub parameter_terminierte_sepacor1einzellastschrift:
        schema_layouts::ParameterTerminierterSepacor1einzellastschriftV1,
}

business_transactions_hi! {
    Hidse1(OrderReceipt) = ("HIDSE", 1);
}

business_transactions_hi! {
    Hidse2(OrderReceipt) = ("HIDSE", 2);
}

/// Decoded `Hidses1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidses1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepaeinzellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidses1ParameterTerminierteSepaeinzellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHidses1ParameterTerminierteSepaeinzellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepaeinzellastschrift_einreichen:
        schema_layouts::ParameterTerminierteSepaeinzellastschriftEinreichenV1,
}

/// Decoded `Hidses2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidses2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepaeinzellastschrift_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHidses2ParameterTerminierteSepaeinzellastschriftEinreichen::put",
        deserialize_with = "schema_layouts::RowHidses2ParameterTerminierteSepaeinzellastschriftEinreichen::required"
    )]
    pub parameter_terminierte_sepaeinzellastschrift_einreichen:
        schema_layouts::ParameterTerminierterSepaeinzellastschriftEinreichenV2,
}

catalog_parameter_types! {
    Hidsls1, "HIDSLS", 1, {senden_der_auftragsdaten_erforderlich};
}

/// Decoded `Hidsws1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidsws1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepalastschriftwiderspruch`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsws1ParameterSepalastschriftwiderspruch::put",
        deserialize_with = "schema_layouts::RowHidsws1ParameterSepalastschriftwiderspruch::required"
    )]
    pub parameter_sepalastschriftwiderspruch: schema_layouts::ParameterSepalastschriftwiderspruchV1,
}

/// Decoded `Hidvk2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidvk2 {
    /// Table field `fremdwaehrung`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::put",
        deserialize_with = "schema_layouts::RowHidvk2Fremdwaehrung::required"
    )]
    pub fremdwaehrung: crate::field::CurrencyCode,
    /// Table field `waehrungsbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub waehrungsbezeichnung: Option<String>,
    /// Table field `standardeinheit`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Standardeinheit::put",
        deserialize_with = "schema_layouts::RowHidvk2Standardeinheit::required"
    )]
    pub standardeinheit: u64,
    /// Table field `kursnotierungsart`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::put",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::required"
    )]
    pub kursnotierungsart: String,
    /// Table field `geldkurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub geldkurs: Option<schema_layouts::BoersenkursV1>,
    /// Table field `briefkurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::put",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::required"
    )]
    pub briefkurs: schema_layouts::BoersenkursV1,
}

/// Decoded `Hidvks2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hidvks2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_devisenkurse`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvks2ParameterDevisenkurse::put",
        deserialize_with = "schema_layouts::RowHidvks2ParameterDevisenkurse::required"
    )]
    pub parameter_devisenkurse: schema_layouts::ParameterDevisenkurseV1,
}

/// Decoded `Hieca1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hieca1 {
    /// Table field `camtdescriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub camtdescriptor: String,
    /// Table field `berichtszeitraum`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put",
        deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required"
    )]
    pub berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    /// Table field `erstellungsdatum_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `informationen_zum_rechnungsabschluss`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zum_rechnungsabschluss: Option<String>,
    /// Table field `informationen_zu_kundenbedingungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zu_kundenbedingungen: Option<String>,
    /// Table field `werbetext`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub werbetext: Option<String>,
    /// Table field `iban_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_konto: Option<crate::field::Iban>,
    /// Table field `bic_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1BicKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1BicKonto::optional"
    )]
    pub bic_konto: Option<crate::field::Bic>,
    /// Table field `auszugsname_1`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_1: Option<String>,
    /// Table field `auszugsname_2`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_2: Option<String>,
    /// Table field `namenszusatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub namenszusatz: Option<String>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hiecas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiecas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kontoauszug_camt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiecas1ParameterKontoauszugCamt::put",
        deserialize_with = "schema_layouts::RowHiecas1ParameterKontoauszugCamt::required"
    )]
    pub parameter_kontoauszug_camt: schema_layouts::ParameterKontoauszugCamtV1,
}

/// Decoded `Hieka3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hieka3 {
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required"
    )]
    pub kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    /// Table field `berichtszeitraum`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put",
        deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required"
    )]
    pub berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `informationen_zum_rechnungsabschluss`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zum_rechnungsabschluss: Option<String>,
    /// Table field `informationen_zu_kundenbedingungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zu_kundenbedingungen: Option<String>,
    /// Table field `werbetext`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub werbetext: Option<String>,
    /// Table field `iban_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_konto: Option<crate::field::Iban>,
    /// Table field `bic_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1BicKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1BicKonto::optional"
    )]
    pub bic_konto: Option<crate::field::Bic>,
    /// Table field `auszugsname_1`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_1: Option<String>,
    /// Table field `auszugsname_2`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_2: Option<String>,
    /// Table field `namenszusatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub namenszusatz: Option<String>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hieka4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hieka4 {
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required"
    )]
    pub kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    /// Table field `berichtszeitraum`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put",
        deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required"
    )]
    pub berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `informationen_zum_rechnungsabschluss`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zum_rechnungsabschluss: Option<String>,
    /// Table field `informationen_zu_kundenbedingungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zu_kundenbedingungen: Option<String>,
    /// Table field `werbetext`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub werbetext: Option<String>,
    /// Table field `iban_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_konto: Option<crate::field::Iban>,
    /// Table field `bic_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1BicKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1BicKonto::optional"
    )]
    pub bic_konto: Option<crate::field::Bic>,
    /// Table field `auszugsname_1`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_1: Option<String>,
    /// Table field `auszugsname_2`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_2: Option<String>,
    /// Table field `namenszusatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub namenszusatz: Option<String>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hieka5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hieka5 {
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required"
    )]
    pub kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    /// Table field `berichtszeitraum`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put",
        deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required"
    )]
    pub berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    /// Table field `erstellungsdatum_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `informationen_zum_rechnungsabschluss`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zum_rechnungsabschluss: Option<String>,
    /// Table field `informationen_zu_kundenbedingungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zu_kundenbedingungen: Option<String>,
    /// Table field `werbetext`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub werbetext: Option<String>,
    /// Table field `iban_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_konto: Option<crate::field::Iban>,
    /// Table field `bic_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1BicKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1BicKonto::optional"
    )]
    pub bic_konto: Option<crate::field::Bic>,
    /// Table field `auszugsname_1`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_1: Option<String>,
    /// Table field `auszugsname_2`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_2: Option<String>,
    /// Table field `namenszusatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub namenszusatz: Option<String>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hieka6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hieka6 {
    /// Table field `kontoauszugsformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::put",
        deserialize_with = "schema_layouts::RowHieka3Kontoauszugsformat::required"
    )]
    pub kontoauszugsformat: crate::field::schema::codes::StatementFormat,
    /// Table field `berichtszeitraum`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put",
        deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required"
    )]
    pub berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    /// Table field `erstellungsdatum_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `informationen_zum_rechnungsabschluss`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zum_rechnungsabschluss: Option<String>,
    /// Table field `informationen_zu_kundenbedingungen`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub informationen_zu_kundenbedingungen: Option<String>,
    /// Table field `werbetext`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::maybe",
        deserialize_with = "schema_layouts::RowHieca1InformationenZumRechnungsabschluss::optional"
    )]
    pub werbetext: Option<String>,
    /// Table field `iban_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_konto: Option<crate::field::Iban>,
    /// Table field `bic_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1BicKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1BicKonto::optional"
    )]
    pub bic_konto: Option<crate::field::Bic>,
    /// Table field `auszugsname_1`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_1: Option<String>,
    /// Table field `auszugsname_2`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_2: Option<String>,
    /// Table field `namenszusatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub namenszusatz: Option<String>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
    /// Table field `dokumentenid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dokumentenid: Option<String>,
}

/// Decoded `Hiekas3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekas3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put",
        deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required"
    )]
    pub parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
}

/// Decoded `Hiekas4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekas4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put",
        deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required"
    )]
    pub parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
}

/// Decoded `Hiekas5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekas5 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put",
        deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required"
    )]
    pub parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
}

/// Decoded `Hiekas6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekas6 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::put",
        deserialize_with = "schema_layouts::RowHiekas3ParameterKontoauszug::required"
    )]
    pub parameter_kontoauszug: schema_layouts::ParameterKontoauszugV2,
}

/// Decoded `Hiekb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekb1 {
    /// Table field `bestaetigungstext`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungstext::required"
    )]
    pub bestaetigungstext: String,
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

catalog_parameter_types! {
    Hiekbs1, "HIEKBS", 1, {bestaetigungstext_strukturiert, willenserklaerung_erforderlich};
}

/// Decoded `Hiekp1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekp1 {
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hiekp2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiekp2 {
    /// Table field `gebuchte_umsaetze`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub gebuchte_umsaetze: Vec<u8>,
    /// Table field `berichtszeitraum`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Berichtszeitraum::put",
        deserialize_with = "schema_layouts::RowHieca1Berichtszeitraum::required"
    )]
    pub berichtszeitraum: schema_layouts::BerichtszeitraumV2,
    /// Table field `erstellungsdatum_kontoauszug`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub erstellungsdatum_kontoauszug: Option<jiff::civil::Date>,
    /// Table field `kontoauszugsjahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub kontoauszugsjahr: Option<u64>,
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `iban_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1IbanKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1IbanKonto::optional"
    )]
    pub iban_konto: Option<crate::field::Iban>,
    /// Table field `bic_konto`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1BicKonto::maybe",
        deserialize_with = "schema_layouts::RowHieca1BicKonto::optional"
    )]
    pub bic_konto: Option<crate::field::Bic>,
    /// Table field `auszugsname_1`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_1: Option<String>,
    /// Table field `auszugsname_2`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub auszugsname_2: Option<String>,
    /// Table field `namenszusatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub namenszusatz: Option<String>,
    /// Table field `dateiname`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dateiname: Option<String>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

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

/// Decoded `Hifda3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifda3 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required"
    )]
    pub dokumentid: String,
    /// Table field `formatinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifda3Formatinformation::put",
        deserialize_with = "schema_layouts::RowHifda3Formatinformation::required"
    )]
    pub formatinformation: schema_layouts::FormatinformationV2,
    /// Table field `bezugszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `dokument`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dokument: Vec<u8>,
}

/// Decoded `Hifdas3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifdas3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_dokument_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHifdas3ParameterDokumentAnfordern::put",
        deserialize_with = "schema_layouts::RowHifdas3ParameterDokumentAnfordern::required"
    )]
    pub parameter_dokument_anfordern: schema_layouts::ParameterDokumentAnfordernV1,
}

/// Decoded `Hifdb3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifdb3 {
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

catalog_parameter_types! {
    Hifdbs3, "HIFDBS", 3, {};
}

/// Decoded `Hifdl3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifdl3 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required"
    )]
    pub dokumentid: String,
    /// Table field `betreff`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub betreff: String,
    /// Table field `dokumentenart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required"
    )]
    pub dokumentenart: String,
    /// Table field `formatinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifda3Formatinformation::maybe",
        deserialize_with = "schema_layouts::RowHifda3Formatinformation::optional"
    )]
    pub formatinformation: Option<schema_layouts::FormatinformationV2>,
    /// Table field `bezugszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `bereitstellungsdatum`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub bereitstellungsdatum: Option<jiff::civil::Date>,
    /// Table field `dokumentgroesse`.
    #[serde(
        serialize_with = "schema_layouts::RowHifdl3Dokumentgroesse::maybe",
        deserialize_with = "schema_layouts::RowHifdl3Dokumentgroesse::optional"
    )]
    pub dokumentgroesse: Option<u64>,
    /// Table field `zusatzinformationen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifdl3Zusatzinformationen::maybe",
        deserialize_with = "schema_layouts::RowHifdl3Zusatzinformationen::optional"
    )]
    pub zusatzinformationen: Option<String>,
}

catalog_layouts! {
    reference = true;
    Hifdls3, "HIFDLS", 3, catalog_retention::Parameters<catalog_retention::DocumentList>;
}

/// Decoded `Hifds3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifds3 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub dokumentid: Option<String>,
}

/// Decoded `Hifdss3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifdss3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_dokument_senden`.
    #[serde(
        serialize_with = "schema_layouts::RowHifdss3ParameterDokumentSenden::put",
        deserialize_with = "schema_layouts::RowHifdss3ParameterDokumentSenden::required"
    )]
    pub parameter_dokument_senden: schema_layouts::ParameterDokumentSendenV1,
}

/// Decoded `Hifga4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifga4 {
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
    /// Table field `anlagekonto_alt`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub anlagekonto_alt: Option<crate::field::NationalAccount>,
    /// Table field `kontraktreferenz_alt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz_alt: Option<String>,
}

catalog_parameter_types! {
    Hifgas4, "HIFGAS", 4, {belastungskonto_aenderbar, wiederanlagekennzeichen_aenderbar, kontoauszugskennzeichen_aenderbar, ausbuchungskonto_aenderbar, zinsgutschriftkonto_aenderbar};
}

/// Decoded `Hifgb4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifgb4 {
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
    /// Table field `zinsertrag_voraussichtlich`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub zinsertrag_voraussichtlich: Option<crate::field::Amount>,
    /// Table field `festgeldstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::put",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::required"
    )]
    pub festgeldstatus: String,
    /// Table field `prolongation`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Prolongation::maybe",
        deserialize_with = "schema_layouts::RowHifgb4Prolongation::optional"
    )]
    pub prolongation: Option<schema_layouts::ProlongationV2>,
}

catalog_parameter_types! {
    Hifgbs4, "HIFGBS", 4, {};
}

/// Decoded `Hifgk3` table.
pub struct Hifgk3 {
    /// Table field `version_der_konditionen`.
    pub version_der_konditionen: schema_layouts::VersionDerKonditionenV1,
    /// Table field `festgeldkondition`.
    pub festgeldkondition: Vec<schema_layouts::FestgeldkonditionV3>,
}

/// Decoded `Hifgks3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifgks3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_festgeldkonditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgks3ParameterFestgeldkonditionen::put",
        deserialize_with = "schema_layouts::RowHifgks3ParameterFestgeldkonditionen::required"
    )]
    pub parameter_festgeldkonditionen: schema_layouts::ParameterFestgeldkonditionenV1,
}

/// Decoded `Hifgn4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifgn4 {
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
}

/// Decoded `Hifgns4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifgns4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_festgeldneuanlage`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgns4ParameterFestgeldneuanlage::put",
        deserialize_with = "schema_layouts::RowHifgns4ParameterFestgeldneuanlage::required"
    )]
    pub parameter_festgeldneuanlage: schema_layouts::ParameterFestgeldneuanlageV3,
}

/// Decoded `Hifgp4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifgp4 {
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
    /// Table field `anlagekonto_alt`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::maybe",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::optional"
    )]
    pub anlagekonto_alt: Option<crate::field::NationalAccount>,
    /// Table field `kontraktreferenz_alt`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub kontraktreferenz_alt: Option<String>,
    /// Table field `festgeldkondition`.
    #[serde(
        serialize_with = "schema_layouts::RowHifgb4Festgeldkondition::maybe",
        deserialize_with = "schema_layouts::RowHifgb4Festgeldkondition::optional"
    )]
    pub festgeldkondition: Option<schema_layouts::FestgeldkonditionV3>,
}

catalog_parameter_types! {
    Hifgps4, "HIFGPS", 4, {};
}

catalog_parameter_types! {
    Hifgws4, "HIFGWS", 4, {};
}

/// Decoded `Hifpb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifpb1 {
    /// Table field `produktname_registriert`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::put",
        deserialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::required"
    )]
    pub produktname_registriert: String,
    /// Table field `name_des_herstellers`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub name_des_herstellers: String,
    /// Table field `fintsproduktregistrierungsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::put",
        deserialize_with = "schema_layouts::RowHifpb1ProduktnameRegistriert::required"
    )]
    pub fintsproduktregistrierungsnummer: String,
    /// Table field `fintsproduktkategorie`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpb1Fintsproduktkategorie::put",
        deserialize_with = "schema_layouts::RowHifpb1Fintsproduktkategorie::required"
    )]
    pub fintsproduktkategorie: String,
    /// Table field `transaktionsinformationen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::maybe",
        deserialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::optional"
    )]
    pub transaktionsinformationen: Option<schema_layouts::TransaktionsinformationenV1>,
}

/// Decoded `Hifpb2` table.
pub struct Hifpb2 {
    /// Table field `produktname`.
    pub produktname: String,
    /// Table field `produktversion`.
    pub produktversion: String,
    /// Table field `name_des_herstellers`.
    pub name_des_herstellers: String,
    /// Table field `fintsproduktregistrierung_vorhanden`.
    pub fintsproduktregistrierung_vorhanden: bool,
    /// Table field `fintsproduktregistrierungsnummer`.
    pub fintsproduktregistrierungsnummer: Option<String>,
    /// Table field `transaktionsinformationen_fintskundenprodukt`.
    pub transaktionsinformationen_fintskundenprodukt:
        Vec<schema_layouts::TransaktionsinformationenFintskundenproduktV1>,
}

/// Decoded `Hifpbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifpbs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_registrierte_fintskundenprodukte_anzeigen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpbs1ParameterRegistrierteFintskundenprodukteAnzeigen::put",
        deserialize_with = "schema_layouts::RowHifpbs1ParameterRegistrierteFintskundenprodukteAnzeigen::required"
    )]
    pub parameter_registrierte_fintskundenprodukte_anzeigen:
        schema_layouts::ParameterRegistrierteFintskundenprodukteAnzeigenV1,
}

catalog_parameter_types! {
    Hifpbs2, "HIFPBS", 2, {eigene_kontoverbindung_erforderlich, eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

/// Decoded `Hifpo2` table.
pub struct Hifpo2 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `ausfuehrungsanzeige`.
    pub ausfuehrungsanzeige: Option<Vec<u8>>,
    /// Table field `wertpapierabrechnung`.
    pub wertpapierabrechnung: Option<Vec<u8>>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hifpo3` table.
pub struct Hifpo3 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `ausfuehrungsanzeige`.
    pub ausfuehrungsanzeige: Option<Vec<u8>>,
    /// Table field `wertpapierabrechnung`.
    pub wertpapierabrechnung: Option<Vec<u8>>,
    /// Table field `exante_offenlegung_pdf`.
    pub exante_offenlegung_pdf: Option<Vec<u8>>,
    /// Table field `zielmarktdaten`.
    pub zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hifpos2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifpos2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_festpreisorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpos2ParameterFestpreisorder::put",
        deserialize_with = "schema_layouts::RowHifpos2ParameterFestpreisorder::required"
    )]
    pub parameter_festpreisorder: schema_layouts::ParameterFestpreisorderV2,
}

/// Decoded `Hifpos3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifpos3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_festpreisorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpos3ParameterFestpreisorder::put",
        deserialize_with = "schema_layouts::RowHifpos3ParameterFestpreisorder::required"
    )]
    pub parameter_festpreisorder: schema_layouts::ParameterFestpreisorderV3,
}

catalog_parameter_types! {
    Hifpws4, "HIFPWS", 4, {};
}

/// Decoded `Hifra1` table.
pub struct Hifra1 {
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `freistellungsbetrag`.
    pub freistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
}

catalog_parameter_types! {
    Hifras1, "HIFRAS", 1, {};
}

/// Decoded `Hifrd2` table.
pub struct Hifrd2 {
    /// Table field `kreditinstitutskennung`.
    pub kreditinstitutskennung: Option<crate::field::BankId>,
    /// Table field `gueltig_ab`.
    pub gueltig_ab: jiff::civil::Date,
    /// Table field `gueltig_bis`.
    pub gueltig_bis: jiff::civil::Date,
    /// Table field `freistellungsbetrag`.
    pub freistellungsbetrag: crate::field::Amount,
    /// Table field `restfreistellungsbetrag`.
    pub restfreistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `einreichungsdatum`.
    pub einreichungsdatum: Option<jiff::civil::Date>,
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
}

/// Decoded `Hifrd3` table.
pub struct Hifrd3 {
    /// Table field `kreditinstitutskennung`.
    pub kreditinstitutskennung: Option<crate::field::BankId>,
    /// Table field `gueltig_ab`.
    pub gueltig_ab: jiff::civil::Date,
    /// Table field `gueltig_bis`.
    pub gueltig_bis: Option<jiff::civil::Date>,
    /// Table field `freistellungsbetrag`.
    pub freistellungsbetrag: crate::field::Amount,
    /// Table field `familienstand_freistellungsauftrag`.
    pub familienstand_freistellungsauftrag: Option<String>,
    /// Table field `restfreistellungsbetrag`.
    pub restfreistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `inanspruchnahme`.
    pub inanspruchnahme: Option<crate::field::Amount>,
    /// Table field `einreichungsdatum`.
    pub einreichungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
}

/// Decoded `Hifrd4` table.
pub struct Hifrd4 {
    /// Table field `kreditinstitutskennung`.
    pub kreditinstitutskennung: Option<crate::field::BankId>,
    /// Table field `institutskennzeichen`.
    pub institutskennzeichen: Option<u64>,
    /// Table field `kennzeichen_fsa_nv`.
    pub kennzeichen_fsa_nv: String,
    /// Table field `gueltig_ab`.
    pub gueltig_ab: jiff::civil::Date,
    /// Table field `gueltig_bis`.
    pub gueltig_bis: Option<jiff::civil::Date>,
    /// Table field `freistellungsbetrag`.
    pub freistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `familienstand_freistellungsauftrag`.
    pub familienstand_freistellungsauftrag: Option<String>,
    /// Table field `restfreistellungsbetrag`.
    pub restfreistellungsbetrag: Option<crate::field::Amount>,
    /// Table field `inanspruchnahme`.
    pub inanspruchnahme: Option<crate::field::Amount>,
    /// Table field `ordnungsnummer_finanzamt`.
    pub ordnungsnummer_finanzamt: Option<String>,
    /// Table field `einreichungsdatum`.
    pub einreichungsdatum: Option<jiff::civil::Date>,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `kontoverbindung`.
    pub kontoverbindung: Vec<crate::field::NationalAccount>,
}

catalog_parameter_types! {
    Hifrds2, "HIFRDS", 2, {};
}

/// Decoded `Hifrds3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifrds3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_freistellungsdaten`.
    #[serde(
        serialize_with = "schema_layouts::RowHifrds3ParameterFreistellungsdaten::put",
        deserialize_with = "schema_layouts::RowHifrds3ParameterFreistellungsdaten::required"
    )]
    pub parameter_freistellungsdaten: schema_layouts::ParameterFreistellungsdatenV1,
}

/// Decoded `Hifrds4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hifrds4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_freistellungsdaten`.
    #[serde(
        serialize_with = "schema_layouts::RowHifrds4ParameterFreistellungsdaten::put",
        deserialize_with = "schema_layouts::RowHifrds4ParameterFreistellungsdaten::required"
    )]
    pub parameter_freistellungsdaten: schema_layouts::ParameterFreistellungsdatenV2,
}

catalog_parameter_types! {
    Hifrls1, "HIFRLS", 1, {};
}

catalog_parameter_types! {
    Hifrns1, "HIFRNS", 1, {};
}

/// Decoded `Higams4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Higams4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_gastmeldung`.
    #[serde(
        serialize_with = "schema_layouts::RowHigams4ParameterGastmeldung::put",
        deserialize_with = "schema_layouts::RowHigams4ParameterGastmeldung::required"
    )]
    pub parameter_gastmeldung: schema_layouts::ParameterGastmeldungV1,
}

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

/// Decoded `Hiinf4` table.
pub struct Hiinf4 {
    /// Table field `freitextinformationen`.
    pub freitextinformationen: Vec<schema_layouts::FreitextinformationenV1>,
}

catalog_parameter_types! {
    Hiinfs4, "HIINFS", 4, {};
}

/// Decoded `Hiipe1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipe1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
}

/// Decoded `Hiipe2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipe2 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
}

/// Decoded `Hiipes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepainstant_payment_sammelzahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipes1ParameterTerminierteSepainstantPaymentSammelzahlung::put",
        deserialize_with = "schema_layouts::RowHiipes1ParameterTerminierteSepainstantPaymentSammelzahlung::required"
    )]
    pub parameter_terminierte_sepainstant_payment_sammelzahlung:
        schema_layouts::ParameterTerminierteSepainstantPaymentSammelzahlungV1,
}

/// Decoded `Hiipes2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipes2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_terminierte_sepainstant_payment_sammelzahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipes2ParameterTerminierteSepainstantPaymentSammelzahlung::put",
        deserialize_with = "schema_layouts::RowHiipes2ParameterTerminierteSepainstantPaymentSammelzahlung::required"
    )]
    pub parameter_terminierte_sepainstant_payment_sammelzahlung:
        schema_layouts::ParameterTerminierteSepainstantPaymentSammelzahlungV2,
}

/// Decoded `Hiipm1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipm1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
}

/// Decoded `Hiipm2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipm2 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
}

/// Decoded `Hiipms1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipms1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepainstant_payment_sammelzahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipms1ParameterSepainstantPaymentSammelzahlung::put",
        deserialize_with = "schema_layouts::RowHiipms1ParameterSepainstantPaymentSammelzahlung::required"
    )]
    pub parameter_sepainstant_payment_sammelzahlung:
        schema_layouts::ParameterSepainstantPaymentSammelzahlungV1,
}

/// Decoded `Hiipms2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipms2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepainstant_payment_sammelzahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipms2ParameterSepainstantPaymentSammelzahlung::put",
        deserialize_with = "schema_layouts::RowHiipms2ParameterSepainstantPaymentSammelzahlung::required"
    )]
    pub parameter_sepainstant_payment_sammelzahlung:
        schema_layouts::ParameterSepainstantPaymentSammelzahlungV2,
}

/// Decoded `Hiips1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiips1 {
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
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiips1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    /// Table field `status_sepaauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional"
    )]
    pub status_sepaauftrag: Option<String>,
}

/// Decoded `Hiipss1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipss1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepainstant_payment_status`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipss1ParameterSepainstantPaymentStatus::put",
        deserialize_with = "schema_layouts::RowHiipss1ParameterSepainstantPaymentStatus::required"
    )]
    pub parameter_sepainstant_payment_status: schema_layouts::ParameterSepainstantPaymentStatusV1,
}

/// Decoded `Hiipz1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipz1 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiips1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    /// Table field `status_sepaauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional"
    )]
    pub status_sepaauftrag: Option<String>,
}

/// Decoded `Hiipz2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipz2 {
    /// Table field `auftragsidentifikation`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub auftragsidentifikation: String,
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
    /// Table field `status_sepaauftrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::maybe",
        deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::optional"
    )]
    pub status_sepaauftrag: Option<String>,
}

/// Decoded `Hiipzs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipzs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepainstant_payment_zahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipzs1ParameterSepainstantPaymentZahlung::put",
        deserialize_with = "schema_layouts::RowHiipzs1ParameterSepainstantPaymentZahlung::required"
    )]
    pub parameter_sepainstant_payment_zahlung: schema_layouts::ParameterSepainstantPaymentZahlungV1,
}

/// Decoded `Hiipzs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiipzs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepainstant_payment_zahlung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipzs2ParameterSepainstantPaymentZahlung::put",
        deserialize_with = "schema_layouts::RowHiipzs2ParameterSepainstantPaymentZahlung::required"
    )]
    pub parameter_sepainstant_payment_zahlung: schema_layouts::ParameterSepainstantPaymentZahlungV2,
}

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

/// Decoded `Hiiss1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiiss1 {
    /// Table field `kontoverbindung_international`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::put",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::required"
    )]
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `payment_status_report_descriptor`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub payment_status_report_descriptor: Option<String>,
    /// Table field `payment_status_report`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub payment_status_report: Option<Vec<u8>>,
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
    /// Table field `sepaccode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiipe1Sepaccode::maybe",
        deserialize_with = "schema_layouts::RowHiipe1Sepaccode::optional"
    )]
    pub sepaccode: Option<crate::field::schema::codes::SepaCancellation>,
}

/// Decoded `Hiisss1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiisss1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepainstant_payment_sammelzahlung_status`.
    #[serde(
        serialize_with = "schema_layouts::RowHiisss1ParameterSepainstantPaymentSammelzahlungStatus::put",
        deserialize_with = "schema_layouts::RowHiisss1ParameterSepainstantPaymentSammelzahlungStatus::required"
    )]
    pub parameter_sepainstant_payment_sammelzahlung_status:
        schema_layouts::ParameterSepainstantPaymentSammelzahlungStatusV1,
}

/// Decoded `Hikaa1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikaa1 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub dokumentid: String,
    /// Table field `formattyp`.
    #[serde(
        serialize_with = "schema_layouts::RowHikaa1Formattyp::put",
        deserialize_with = "schema_layouts::RowHikaa1Formattyp::required"
    )]
    pub formattyp: String,
    /// Table field `dokument`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dokument: Vec<u8>,
    /// Table field `dateiname`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dateiname: Option<String>,
    /// Table field `bezugszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `eka_kontoverbindung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub eka_kontoverbindung: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hikaa2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikaa2 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub dokumentid: String,
    /// Table field `formattyp`.
    #[serde(
        serialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::put",
        deserialize_with = "schema_layouts::RowHiips1StatusSepaauftrag::required"
    )]
    pub formattyp: String,
    /// Table field `dokument`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub dokument: Vec<u8>,
    /// Table field `konversationsmodus`.
    pub konversationsmodus: Option<bool>,
    /// Table field `konversation`.
    #[serde(
        serialize_with = "schema_layouts::RowHikaa2Konversation::maybe",
        deserialize_with = "schema_layouts::RowHikaa2Konversation::optional"
    )]
    pub konversation: Option<schema_layouts::KonversationV1>,
    /// Table field `dateiname`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dateiname: Option<String>,
    /// Table field `bezugszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub bezugszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `eka_kontoverbindung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::maybe",
        deserialize_with = "schema_layouts::RowHibbs1KontoverbindungInternational::optional"
    )]
    pub eka_kontoverbindung: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `quittungscode`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub quittungscode: Option<Vec<u8>>,
}

/// Decoded `Hikaas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikaas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_postfachnachricht_abrufen`.
    #[serde(
        serialize_with = "schema_layouts::RowHikaas1ParameterPostfachnachrichtAbrufen::put",
        deserialize_with = "schema_layouts::RowHikaas1ParameterPostfachnachrichtAbrufen::required"
    )]
    pub parameter_postfachnachricht_abrufen: schema_layouts::ParameterPostfachnachrichtAbrufenV1,
}

/// Decoded `Hikaas2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikaas2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_postfachnachricht_abrufen`.
    #[serde(
        serialize_with = "schema_layouts::RowHikaas2ParameterPostfachnachrichtAbrufen::put",
        deserialize_with = "schema_layouts::RowHikaas2ParameterPostfachnachrichtAbrufen::required"
    )]
    pub parameter_postfachnachricht_abrufen: schema_layouts::ParameterPostfachnachrichtAbrufenV2,
}

business_statement_documents!(Hikan6, "HIKAN", 6);

business_statement_documents!(Hikan7, "HIKAN", 7);

business_turnover_parameters!(Hikans6, "HIKANS", 6);

business_turnover_parameters!(Hikans7, "HIKANS", 7);

/// Decoded `Hikass2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikass2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kartensperre`.
    #[serde(
        serialize_with = "schema_layouts::RowHikass2ParameterKartensperre::put",
        deserialize_with = "schema_layouts::RowHikass2ParameterKartensperre::required"
    )]
    pub parameter_kartensperre: schema_layouts::ParameterKartensperreV2,
}

/// Decoded `Hikau1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikau1 {
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::put",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::required"
    )]
    pub kontoauszugsnummer: u64,
    /// Table field `quittierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikau1Quittierung::put",
        deserialize_with = "schema_layouts::RowHikau1Quittierung::required"
    )]
    pub quittierung: crate::field::schema::codes::ReceiptStatus,
    /// Table field `abholung_moeglich_j_n`.
    pub abholung_moeglich_j_n: bool,
    /// Table field `jahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub jahr: Option<u64>,
    /// Table field `datum_der_erstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub datum_der_erstellung: Option<jiff::civil::Date>,
    /// Table field `uhrzeit_der_erstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::maybe",
        deserialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::optional"
    )]
    pub uhrzeit_der_erstellung: Option<jiff::civil::Time>,
    /// Table field `erstellart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub erstellart: Option<String>,
}

/// Decoded `Hikau2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikau2 {
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::put",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::required"
    )]
    pub kontoauszugsnummer: u64,
    /// Table field `quittierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikau1Quittierung::put",
        deserialize_with = "schema_layouts::RowHikau1Quittierung::required"
    )]
    pub quittierung: crate::field::schema::codes::ReceiptStatus,
    /// Table field `abholung_moeglich_j_n`.
    pub abholung_moeglich_j_n: bool,
    /// Table field `jahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub jahr: Option<u64>,
    /// Table field `datum_der_erstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub datum_der_erstellung: Option<jiff::civil::Date>,
    /// Table field `uhrzeit_der_erstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::maybe",
        deserialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::optional"
    )]
    pub uhrzeit_der_erstellung: Option<jiff::civil::Time>,
    /// Table field `erstellart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub erstellart: Option<String>,
}

/// Decoded `Hikau3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikau3 {
    /// Table field `kontoauszugsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsnummer::optional"
    )]
    pub kontoauszugsnummer: Option<u64>,
    /// Table field `quittierung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikau1Quittierung::put",
        deserialize_with = "schema_layouts::RowHikau1Quittierung::required"
    )]
    pub quittierung: crate::field::schema::codes::ReceiptStatus,
    /// Table field `abholung_moeglich_j_n`.
    pub abholung_moeglich_j_n: bool,
    /// Table field `jahr`.
    #[serde(
        serialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::maybe",
        deserialize_with = "schema_layouts::RowHieca1Kontoauszugsjahr::optional"
    )]
    pub jahr: Option<u64>,
    /// Table field `datum_der_erstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub datum_der_erstellung: Option<jiff::civil::Date>,
    /// Table field `uhrzeit_der_erstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::maybe",
        deserialize_with = "schema_layouts::RowHikau1UhrzeitDerErstellung::optional"
    )]
    pub uhrzeit_der_erstellung: Option<jiff::civil::Time>,
    /// Table field `erstellart`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::optional"
    )]
    pub erstellart: Option<String>,
    /// Table field `dokumentenid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub dokumentenid: Option<String>,
}

catalog_parameter_types! {
    Hikaus1, "HIKAUS", 1, {};
}

catalog_parameter_types! {
    Hikaus2, "HIKAUS", 2, {};
}

catalog_parameter_types! {
    Hikaus3, "HIKAUS", 3, {};
}

business_statement_documents!(Hikaz6, "HIKAZ", 6);

business_statement_documents!(Hikaz7, "HIKAZ", 7);

business_turnover_parameters!(Hikazs6, "HIKAZS", 6);

business_turnover_parameters!(Hikazs7, "HIKAZS", 7);

/// Decoded `Hikdd1` table.
pub struct Hikdd1 {
    /// Table field `kundenstammdatenart`.
    pub kundenstammdatenart: Option<String>,
    /// Table field `personendaten`.
    pub personendaten: Option<schema_layouts::PersonendatenV2>,
    /// Table field `adressdaten`.
    pub adressdaten: Vec<schema_layouts::AdressdatenV1>,
}

catalog_parameter_types! {
    Hikdds1, "HIKDDS", 1, {};
}

/// Decoded `Hikdms5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hikdms5 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_kundenmeldung`.
    #[serde(
        serialize_with = "schema_layouts::RowHikdms5ParameterKundenmeldung::put",
        deserialize_with = "schema_layouts::RowHikdms5ParameterKundenmeldung::required"
    )]
    pub parameter_kundenmeldung: schema_layouts::ParameterKundenmeldungV1,
}

/// Decoded `Hikia4` table.
pub struct Hikia4 {
    /// Table field `informationen`.
    pub informationen: Vec<schema_layouts::InformationenV3>,
}

catalog_parameter_types! {
    Hikias4, "HIKIAS", 4, {};
}

/// Decoded `Hikif2` table.
pub struct Hikif2 {
    /// Table field `kontoverbindung`.
    pub kontoverbindung: crate::field::NationalAccount,
    /// Table field `kontoart`.
    pub kontoart: u64,
    /// Table field `name_kontoinhaber_1`.
    pub name_kontoinhaber_1: String,
    /// Table field `name_kontoinhaber_2`.
    pub name_kontoinhaber_2: Option<String>,
    /// Table field `kontoproduktbezeichnung`.
    pub kontoproduktbezeichnung: Option<String>,
    /// Table field `kontowaehrung`.
    pub kontowaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `eroeffnungsdatum`.
    pub eroeffnungsdatum: Option<jiff::civil::Date>,
    /// Table field `sollzins`.
    pub sollzins: Option<crate::field::Decimal>,
    /// Table field `habenzins`.
    pub habenzins: Option<crate::field::Decimal>,
    /// Table field `ueberziehungszins`.
    pub ueberziehungszins: Option<crate::field::Decimal>,
    /// Table field `kreditlinie`.
    pub kreditlinie: Option<crate::field::Amount>,
    /// Table field `referenzkonto`.
    pub referenzkonto: Option<crate::field::NationalAccount>,
    /// Table field `briefanschrift`.
    pub briefanschrift: Option<schema_layouts::AdresseV2>,
    /// Table field `versandart_kontoauszug`.
    pub versandart_kontoauszug: Option<String>,
    /// Table field `turnus_kontoauszug`.
    pub turnus_kontoauszug: Option<String>,
    /// Table field `weitere_informationen`.
    pub weitere_informationen: Option<String>,
    /// Table field `verfuegungsberechtigte`.
    pub verfuegungsberechtigte: Vec<schema_layouts::VerfuegungsberechtigteV2>,
}

/// Decoded `Hikif3` table.
pub struct Hikif3 {
    /// Table field `kontoverbindung_international`.
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `kontoart`.
    pub kontoart: u64,
    /// Table field `name_kontoinhaber_1`.
    pub name_kontoinhaber_1: String,
    /// Table field `name_kontoinhaber_2`.
    pub name_kontoinhaber_2: Option<String>,
    /// Table field `kontoproduktbezeichnung`.
    pub kontoproduktbezeichnung: Option<String>,
    /// Table field `kontowaehrung`.
    pub kontowaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `eroeffnungsdatum`.
    pub eroeffnungsdatum: Option<jiff::civil::Date>,
    /// Table field `sollzins`.
    pub sollzins: Option<crate::field::Decimal>,
    /// Table field `habenzins`.
    pub habenzins: Option<crate::field::Decimal>,
    /// Table field `ueberziehungszins`.
    pub ueberziehungszins: Option<crate::field::Decimal>,
    /// Table field `kreditlinie`.
    pub kreditlinie: Option<crate::field::Amount>,
    /// Table field `referenzkonto`.
    pub referenzkonto: Option<crate::field::NationalAccount>,
    /// Table field `briefanschrift`.
    pub briefanschrift: Option<schema_layouts::AdresseV2>,
    /// Table field `versandart_kontoauszug`.
    pub versandart_kontoauszug: Option<String>,
    /// Table field `turnus_kontoauszug`.
    pub turnus_kontoauszug: Option<String>,
    /// Table field `weitere_informationen`.
    pub weitere_informationen: Option<String>,
    /// Table field `verfuegungsberechtigte`.
    pub verfuegungsberechtigte: Vec<schema_layouts::VerfuegungsberechtigteV2>,
}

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

/// Decoded `Hinea2` table.
pub struct Hinea2 {
    /// Table field `wertpapierreferenz`.
    pub wertpapierreferenz: Option<schema_layouts::WertpapierreferenzV2>,
    /// Table field `wertpapierbezeichnung`.
    pub wertpapierbezeichnung: Option<String>,
    /// Table field `emissionsstatus`.
    pub emissionsstatus: Option<String>,
    /// Table field `zeichnung_moeglich`.
    pub zeichnung_moeglich: bool,
    /// Table field `emissionswaehrung`.
    pub emissionswaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `zeichnungsverfahren`.
    pub zeichnungsverfahren: Option<String>,
    /// Table field `incentivemerkmal_zulaessig`.
    pub incentivemerkmal_zulaessig: bool,
    /// Table field `zeichnungserlaeuterung`.
    pub zeichnungserlaeuterung: Option<String>,
    /// Table field `branche`.
    pub branche: Option<String>,
    /// Table field `risikoklasse_des_wertpapiers`.
    pub risikoklasse_des_wertpapiers: Option<String>,
    /// Table field `emissionspreis`.
    pub emissionspreis: Option<crate::field::Amount>,
    /// Table field `emissionspreis_erlaeuterung`.
    pub emissionspreis_erlaeuterung: Option<String>,
    /// Table field `wertpapierart_text`.
    pub wertpapierart_text: Option<String>,
    /// Table field `zeichnungsfrist_von`.
    pub zeichnungsfrist_von: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `zeichnungsfrist_bis`.
    pub zeichnungsfrist_bis: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `zeichnungsfrist_erlaeuterung`.
    pub zeichnungsfrist_erlaeuterung: Option<String>,
    /// Table field `earlyorderfrist_bis`.
    pub earlyorderfrist_bis: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `earlyorderfrist_bis_erlaeuterung`.
    pub earlyorderfrist_bis_erlaeuterung: Option<String>,
    /// Table field `erster_handelstag`.
    pub erster_handelstag: Option<jiff::civil::Date>,
    /// Table field `erster_handelstag_erlaeuterung`.
    pub erster_handelstag_erlaeuterung: Option<String>,
    /// Table field `emissionsvolumen`.
    pub emissionsvolumen: Option<String>,
    /// Table field `greenshoe`.
    pub greenshoe: Option<String>,
    /// Table field `einheit_der_effektennotiz`.
    pub einheit_der_effektennotiz: Option<String>,
    /// Table field `preisspanne_von`.
    pub preisspanne_von: Option<crate::field::Amount>,
    /// Table field `preisspanne_bis`.
    pub preisspanne_bis: Option<crate::field::Amount>,
    /// Table field `preisspanne_erlaeuterung`.
    pub preisspanne_erlaeuterung: Option<String>,
    /// Table field `mindestzeichnung_stueck`.
    pub mindestzeichnung_stueck: Option<crate::field::Decimal>,
    /// Table field `mindestzeichnung_betrag`.
    pub mindestzeichnung_betrag: Option<crate::field::Amount>,
    /// Table field `zulaessige_limitschritte`.
    pub zulaessige_limitschritte: Option<crate::field::Decimal>,
    /// Table field `konsortialfuehrer`.
    pub konsortialfuehrer: Option<String>,
    /// Table field `angaben_zur_wertstellung`.
    pub angaben_zur_wertstellung: Option<String>,
    /// Table field `weitere_zeichnungsinformationen`.
    pub weitere_zeichnungsinformationen: Option<String>,
    /// Table field `besondere_hinweise`.
    pub besondere_hinweise: Option<String>,
    /// Table field `weblink`.
    pub weblink: Option<String>,
    /// Table field `boersenplatzinformation`.
    pub boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
}

/// Decoded `Hineas2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hineas2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_liste_neuemissionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHineas2ParameterListeNeuemissionen::put",
        deserialize_with = "schema_layouts::RowHineas2ParameterListeNeuemissionen::required"
    )]
    pub parameter_liste_neuemissionen: schema_layouts::ParameterListeNeuemissionenV1,
}

/// Decoded `Hinez2` table.
pub struct Hinez2 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hinez3` table.
pub struct Hinez3 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `exante_offenlegung_pdf`.
    pub exante_offenlegung_pdf: Option<Vec<u8>>,
    /// Table field `zielmarktdaten`.
    pub zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hinezs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hinezs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_neuemission_zeichnen`.
    #[serde(
        serialize_with = "schema_layouts::RowHinezs2ParameterNeuemissionZeichnen::put",
        deserialize_with = "schema_layouts::RowHinezs2ParameterNeuemissionZeichnen::required"
    )]
    pub parameter_neuemission_zeichnen: schema_layouts::ParameterNeuemissionZeichnenV2,
}

/// Decoded `Hinezs3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hinezs3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_neuemission_zeichnen`.
    #[serde(
        serialize_with = "schema_layouts::RowHinezs3ParameterNeuemissionZeichnen::put",
        deserialize_with = "schema_layouts::RowHinezs3ParameterNeuemissionZeichnen::required"
    )]
    pub parameter_neuemission_zeichnen: schema_layouts::ParameterNeuemissionZeichnenV3,
}

/// Decoded `Hioan2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hioan2 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub wertpapierorder: Vec<u8>,
    /// Table field `wertpapierorderstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::maybe",
        deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::optional"
    )]
    pub wertpapierorderstatus: Option<String>,
    /// Table field `ordersplitt`.
    pub ordersplitt: bool,
    /// Table field `order_aenderbar`.
    pub order_aenderbar: Option<bool>,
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
    /// Table field `gueltigkeitszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
}

/// Decoded `Hioan3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hioan3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub wertpapierorder: Vec<u8>,
    /// Table field `wertpapierorderstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::maybe",
        deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::optional"
    )]
    pub wertpapierorderstatus: Option<String>,
    /// Table field `ordersplitt`.
    pub ordersplitt: bool,
    /// Table field `order_aenderbar`.
    pub order_aenderbar: Option<bool>,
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
    /// Table field `gueltigkeitszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
}

/// Decoded `Hioan4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hioan4 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub wertpapierorder: Vec<u8>,
    /// Table field `wertpapierorderstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::maybe",
        deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::optional"
    )]
    pub wertpapierorderstatus: Option<String>,
    /// Table field `ordersplitt`.
    pub ordersplitt: bool,
    /// Table field `order_aenderbar`.
    pub order_aenderbar: Option<bool>,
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
    /// Table field `gueltigkeitszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
}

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

/// Decoded `Hipba1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipba1 {
    /// Table field `postfachid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub postfachid: String,
    /// Table field `postfachinhabername`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::put",
        deserialize_with = "schema_layouts::RowHidsb1NameZahlungsempfaenger::required"
    )]
    pub postfachinhabername: String,
    /// Table field `postfachberechtigung`.
    #[serde(
        serialize_with = "schema_layouts::RowHipba1Postfachberechtigung::maybe",
        deserialize_with = "schema_layouts::RowHipba1Postfachberechtigung::optional"
    )]
    pub postfachberechtigung: Option<String>,
}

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

/// Decoded `Hipkb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipkb1 {
    /// Table field `zugang_ueber_drittdienstleister_moeglich`.
    pub zugang_ueber_drittdienstleister_moeglich: Option<bool>,
    /// Table field `scaausnahmen_verwenden`.
    pub scaausnahmen_verwenden: Option<bool>,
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
}

/// Decoded `Hipkb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipkb2 {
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
        serialize_with = "schema_layouts::RowHipkb2StatusWhitelistZahlungsempfaengerkonten::maybe",
        deserialize_with = "schema_layouts::RowHipkb2StatusWhitelistZahlungsempfaengerkonten::optional"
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

catalog_parameter_types! {
    Hipkbs1, "HIPKBS", 1, {eigene_kontoverbindung_erforderlich};
}

catalog_parameter_types! {
    Hipkbs2, "HIPKBS", 2, {eigene_kontoverbindung_erforderlich};
}

/// Decoded `Hipks1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipks1 {
    /// Table field `dokumentid`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::put",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::required"
    )]
    pub dokumentid: String,
    /// Table field `kundenberater`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::put",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::required"
    )]
    pub kundenberater: String,
    /// Table field `telefon`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub telefon: Option<String>,
    /// Table field `telefaxnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub telefaxnummer: Option<String>,
    /// Table field `emailadresse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub emailadresse: Option<String>,
    /// Table field `sachgebietsbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHipks1Sachgebietsbezeichnung::maybe",
        deserialize_with = "schema_layouts::RowHipks1Sachgebietsbezeichnung::optional"
    )]
    pub sachgebietsbezeichnung: Option<String>,
}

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

/// Decoded `Hipna1` table.
pub struct Hipna1 {
    /// Table field `nachrichtentypinformation`.
    pub nachrichtentypinformation: Vec<schema_layouts::NachrichtentypinformationV1>,
}

catalog_parameter_types! {
    Hipnas1, "HIPNAS", 1, {eingabe_anzahl_eintraege_erlaubt};
}

catalog_parameter_types! {
    Hipnls1, "HIPNLS", 1, {loeschung_ungelesener_nachrichten_erlaubt};
}

/// Decoded `Hipof1` table.
pub struct Hipof1 {
    /// Table field `dokumentid`.
    pub dokumentid: String,
    /// Table field `nachrichtentyp`.
    pub nachrichtentyp: Option<String>,
    /// Table field `betrefftext`.
    pub betrefftext: String,
    /// Table field `bereitstellungsdatum`.
    pub bereitstellungsdatum: jiff::civil::Date,
    /// Table field `nachricht_abgerufen`.
    pub nachricht_abgerufen: bool,
    /// Table field `nachricht_abgerufen_am`.
    pub nachricht_abgerufen_am: Option<jiff::civil::Date>,
    /// Table field `quittierung`.
    pub quittierung: crate::field::schema::codes::ReceiptStatus,
    /// Table field `quittierung_bis`.
    pub quittierung_bis: Option<jiff::civil::Date>,
    /// Table field `quittierung_am`.
    pub quittierung_am: Option<jiff::civil::Date>,
    /// Table field `eka_kontoverbindung`.
    pub eka_kontoverbindung: Option<schema_layouts::KontoverbindungInternationalV1>,
    /// Table field `aufbewahrungszeitraum`.
    pub aufbewahrungszeitraum: Option<jiff::civil::Date>,
    /// Table field `formatinformation`.
    pub formatinformation: Vec<schema_layouts::FormatinformationV3>,
}

/// Decoded `Hipofs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipofs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_postfach_nachrichtenliste_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHipofs1ParameterPostfachNachrichtenlisteAnfordern::put",
        deserialize_with = "schema_layouts::RowHipofs1ParameterPostfachNachrichtenlisteAnfordern::required"
    )]
    pub parameter_postfach_nachrichtenliste_anfordern:
        schema_layouts::ParameterPostfachnachrichtenlisteAnfordernV1,
}

/// Decoded `Hipofs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipofs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_postfach_nachrichtenliste_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHipofs2ParameterPostfachNachrichtenlisteAnfordern::put",
        deserialize_with = "schema_layouts::RowHipofs2ParameterPostfachNachrichtenlisteAnfordern::required"
    )]
    pub parameter_postfach_nachrichtenliste_anfordern:
        schema_layouts::ParameterPostfachnachrichtenlisteAnfordernV2,
}

/// Decoded `Hippb1` table.
pub struct Hippb1 {
    /// Table field `kontoverbindung_international`.
    pub kontoverbindung_international: schema_layouts::KontoverbindungInternationalV1,
    /// Table field `mobilfunknummer`.
    pub mobilfunknummer: String,
    /// Table field `ladebetrag_prepaid`.
    pub ladebetrag_prepaid: crate::field::Amount,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: String,
    /// Table field `dauerauftragdetails`.
    pub dauerauftragdetails: schema_layouts::DauerauftragdetailsV3,
    /// Table field `auftrag_loeschbar`.
    pub auftrag_loeschbar: Option<bool>,
    /// Table field `providermerkmale`.
    pub providermerkmale: Vec<schema_layouts::ProvidermerkmaleV1>,
}

/// Decoded `Hippbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hippbs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_bestand_dauerauftraege_prepaidkarte_laden`.
    #[serde(
        serialize_with = "schema_layouts::RowHippbs1ParameterBestandDauerauftraegePrepaidkarteLaden::put",
        deserialize_with = "schema_layouts::RowHippbs1ParameterBestandDauerauftraegePrepaidkarteLaden::required"
    )]
    pub parameter_bestand_dauerauftraege_prepaidkarte_laden:
        schema_layouts::ParameterBestandDauerauftraegePrepaidkarteLadenV1,
}

/// Decoded `Hippds1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hippds1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_prepaidkarte_laden`.
    #[serde(
        serialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::put",
        deserialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::required"
    )]
    pub parameter_prepaidkarte_laden: schema_layouts::ParameterPrepaidkarteLadenV1,
}

/// Decoded `Hippds2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hippds2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_prepaidkarte_laden`.
    #[serde(
        serialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::put",
        deserialize_with = "schema_layouts::RowHippds1ParameterPrepaidkarteLaden::required"
    )]
    pub parameter_prepaidkarte_laden: schema_layouts::ParameterPrepaidkarteLadenV1,
}

business_transactions_hi! {
    Hippe1(OrderReceipt) = ("HIPPE", 1);
}

/// Decoded `Hippes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hippes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_dauerauftrag_prepaidkarte_laden_einrichten`.
    #[serde(
        serialize_with = "schema_layouts::RowHippes1ParameterDauerauftragPrepaidkarteLadenEinrichten::put",
        deserialize_with = "schema_layouts::RowHippes1ParameterDauerauftragPrepaidkarteLadenEinrichten::required"
    )]
    pub parameter_dauerauftrag_prepaidkarte_laden_einrichten:
        schema_layouts::ParameterDauerauftragPrepaidkarteLadenEinrichtenV1,
}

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

/// Decoded `Hipvb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipvb1 {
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
    /// Table field `transaktionsinformationen`.
    #[serde(
        serialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::maybe",
        deserialize_with = "schema_layouts::RowHifpb1Transaktionsinformationen::optional"
    )]
    pub transaktionsinformationen: Option<schema_layouts::TransaktionsinformationenV1>,
    /// Table field `aispabonnement_vorhanden`.
    pub aispabonnement_vorhanden: Option<bool>,
    /// Table field `aispabonnement`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvb1Aispabonnement::maybe",
        deserialize_with = "schema_layouts::RowHipvb1Aispabonnement::optional"
    )]
    pub aispabonnement: Option<schema_layouts::AispabonnementV1>,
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

/// Decoded `Hipvb2` table.
pub struct Hipvb2 {
    /// Table field `tpp_name`.
    pub tpp_name: String,
    /// Table field `eidasregistrierung`.
    pub eidasregistrierung: String,
    /// Table field `tpprolle`.
    pub tpprolle: crate::field::schema::codes::ThirdPartyRole,
    /// Table field `technische_kennung`.
    pub technische_kennung: Option<String>,
    /// Table field `informationen_pisp`.
    pub informationen_pisp: Option<schema_layouts::InformationenPispV1>,
    /// Table field `informationen_piisp`.
    pub informationen_piisp: Option<schema_layouts::InformationenPiispV1>,
    /// Table field `information_aisp`.
    pub information_aisp: Vec<schema_layouts::InformationAispV1>,
}

/// Decoded `Hipvbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipvbs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_registrierte_drittdienstleister_anzeigen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvbs1ParameterRegistrierteDrittdienstleisterAnzeigen::put",
        deserialize_with = "schema_layouts::RowHipvbs1ParameterRegistrierteDrittdienstleisterAnzeigen::required"
    )]
    pub parameter_registrierte_drittdienstleister_anzeigen:
        schema_layouts::ParameterRegistrierteDrittdienstleisterAnzeigenV1,
}

/// Decoded `Hipvbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipvbs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_registrierte_drittdienstleister_anzeigen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvbs2ParameterRegistrierteDrittdienstleisterAnzeigen::put",
        deserialize_with = "schema_layouts::RowHipvbs2ParameterRegistrierteDrittdienstleisterAnzeigen::required"
    )]
    pub parameter_registrierte_drittdienstleister_anzeigen:
        schema_layouts::ParameterRegistrierteDrittdienstleisterAnzeigenV2,
}

/// Decoded `Hipvls1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipvls1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eintrag_eines_registrierten_dienstleisters_widerrufen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipvls1ParameterEintragEinesRegistriertenDienstleistersWiderrufen::put",
        deserialize_with = "schema_layouts::RowHipvls1ParameterEintragEinesRegistriertenDienstleistersWiderrufen::required"
    )]
    pub parameter_eintrag_eines_registrierten_dienstleisters_widerrufen:
        schema_layouts::ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1,
}

catalog_parameter_types! {
    Hipvls2, "HIPVLS", 2, {eigene_kontoverbindung_erforderlich, senden_der_tpp_informationen_erforderlich};
}

/// Decoded `Hipwas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eintrag_in_einer_psd2_whitelist_aendern`.
    #[serde(
        serialize_with = "schema_layouts::RowHipwas1ParameterEintragInEinerPsd2WhitelistAendern::maybe",
        deserialize_with = "schema_layouts::RowHipwas1ParameterEintragInEinerPsd2WhitelistAendern::optional"
    )]
    pub parameter_eintrag_in_einer_psd2_whitelist_aendern:
        Option<schema_layouts::ParameterEintragInEinerPsd2WhitelistAendernV1>,
}

catalog_parameter_types! {
    Hipwas2, "HIPWAS", 2, {eigene_kontoverbindung_erforderlich, aendern_name_whitelist_eintrag_erlaubt, aendern_sepaname_beguenstigter_erlaubt, aendern_kontoverbindung_international_beguenstigter_erlaubt};
}

/// Decoded `Hipwb1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwb1 {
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

/// Decoded `Hipwb2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwb2 {
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub technische_kennung: String,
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

/// Decoded `Hipwbs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwbs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eintraege_einer_whitelist_abrufen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::put",
        deserialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::required"
    )]
    pub parameter_eintraege_einer_whitelist_abrufen:
        schema_layouts::ParameterEintraegeEinerPsd2WhitelistAbrufenV1,
}

/// Decoded `Hipwbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwbs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eintraege_einer_whitelist_abrufen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::put",
        deserialize_with = "schema_layouts::RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen::required"
    )]
    pub parameter_eintraege_einer_whitelist_abrufen:
        schema_layouts::ParameterEintraegeEinerPsd2WhitelistAbrufenV1,
}

/// Decoded `Hipwe1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwe1 {
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub technische_kennung: Option<String>,
}

/// Decoded `Hipwe2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwe2 {
    /// Table field `technische_kennung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub technische_kennung: Option<String>,
}

/// Decoded `Hipwes1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwes1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eintrag_in_einer_psd2_whitelist_anlegen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipwes1ParameterEintragInEinerPsd2WhitelistAnlegen::maybe",
        deserialize_with = "schema_layouts::RowHipwes1ParameterEintragInEinerPsd2WhitelistAnlegen::optional"
    )]
    pub parameter_eintrag_in_einer_psd2_whitelist_anlegen:
        Option<schema_layouts::ParameterEintragInEinerPsd2WhitelistAnlegenV1>,
}

catalog_parameter_types! {
    Hipwes2, "HIPWES", 2, {eigene_kontoverbindung_erforderlich};
}

/// Decoded `Hipwls1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hipwls1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_eintrag_aus_einer_psd2_whitelist_loeschen`.
    #[serde(
        serialize_with = "schema_layouts::RowHipwls1ParameterEintragAusEinerPsd2WhitelistLoeschen::put",
        deserialize_with = "schema_layouts::RowHipwls1ParameterEintragAusEinerPsd2WhitelistLoeschen::required"
    )]
    pub parameter_eintrag_aus_einer_psd2_whitelist_loeschen:
        schema_layouts::ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
}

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

/// Decoded `Hisccs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hisccs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepa_card_clearing_nachricht_einreichen`.
    #[serde(
        serialize_with = "schema_layouts::RowHisccs1ParameterSepaCardClearingNachrichtEinreichen::put",
        deserialize_with = "schema_layouts::RowHisccs1ParameterSepaCardClearingNachrichtEinreichen::required"
    )]
    pub parameter_sepa_card_clearing_nachricht_einreichen:
        schema_layouts::ParameterSepaCardClearingNachrichtEinreichenV1,
}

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

/// Decoded `Hispa1` table.
pub struct Hispa1 {
    /// Table field `sepakontoverbindung`.
    pub sepakontoverbindung: Vec<schema_layouts::KontoverbindungZvInternationalV1>,
}

/// Decoded `Hispas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hispas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepakontoverbindung_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHispas1ParameterSepakontoverbindungAnfordern::put",
        deserialize_with = "schema_layouts::RowHispas1ParameterSepakontoverbindungAnfordern::required"
    )]
    pub parameter_sepakontoverbindung_anfordern:
        schema_layouts::ParameterSepakontoverbindungAnfordernV1,
}

/// Decoded `Hispas2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hispas2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepakontoverbindung_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHispas2ParameterSepakontoverbindungAnfordern::put",
        deserialize_with = "schema_layouts::RowHispas2ParameterSepakontoverbindungAnfordern::required"
    )]
    pub parameter_sepakontoverbindung_anfordern:
        schema_layouts::ParameterSepakontoverbindungAnfordernV2,
}

/// Decoded `Hispas3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hispas3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepakontoverbindung_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHispas3ParameterSepakontoverbindungAnfordern::put",
        deserialize_with = "schema_layouts::RowHispas3ParameterSepakontoverbindungAnfordern::required"
    )]
    pub parameter_sepakontoverbindung_anfordern:
        schema_layouts::ParameterSepakontoverbindungAnfordernV3,
}

/// Decoded `Hisrbs2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hisrbs2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sortenund_reisescheckbestellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHisrbs2ParameterSortenundReisescheckbestellung::put",
        deserialize_with = "schema_layouts::RowHisrbs2ParameterSortenundReisescheckbestellung::required"
    )]
    pub parameter_sortenund_reisescheckbestellung:
        schema_layouts::ParameterSortenUndReisescheckbestellungV1,
}

/// Decoded `Hisrk2` table.
pub struct Hisrk2 {
    /// Table field `produktart_sorten_reiseschecks`.
    pub produktart_sorten_reiseschecks: String,
    /// Table field `fremdwaehrung`.
    pub fremdwaehrung: crate::field::CurrencyCode,
    /// Table field `waehrungsbezeichnung`.
    pub waehrungsbezeichnung: Option<String>,
    /// Table field `standardeinheit`.
    pub standardeinheit: u64,
    /// Table field `kursnotierungsart`.
    pub kursnotierungsart: String,
    /// Table field `geldkurs`.
    pub geldkurs: Option<schema_layouts::BoersenkursV1>,
    /// Table field `briefkurs`.
    pub briefkurs: schema_layouts::BoersenkursV1,
    /// Table field `erlaubte_stueckelungsart`.
    pub erlaubte_stueckelungsart: Option<String>,
    /// Table field `kleinster_betrag`.
    pub kleinster_betrag: Option<crate::field::Amount>,
    /// Table field `kleinster_schritt`.
    pub kleinster_schritt: Option<crate::field::Amount>,
    /// Table field `art_des_einfuhrlimits`.
    pub art_des_einfuhrlimits: Option<String>,
    /// Table field `einfuhrlimit`.
    pub einfuhrlimit: Option<crate::field::Amount>,
    /// Table field `art_des_ausfuhrlimits`.
    pub art_des_ausfuhrlimits: Option<String>,
    /// Table field `ausfuhrlimit`.
    pub ausfuhrlimit: Option<crate::field::Amount>,
    /// Table field `seltene_waehrung`.
    pub seltene_waehrung: Option<bool>,
    /// Table field `nennwerte`.
    pub nennwerte: Option<schema_layouts::NennwerteV1>,
    /// Table field `stueckelungsmoeglichkeiten`.
    pub stueckelungsmoeglichkeiten: Option<schema_layouts::StueckelungsmoeglichkeitenV1>,
    /// Table field `bestellkonditionen`.
    pub bestellkonditionen: Vec<schema_layouts::BestellkonditionenV2>,
}

/// Decoded `Hisrks2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hisrks2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sortenund_reisescheckkonditionen`.
    #[serde(
        serialize_with = "schema_layouts::RowHisrks2ParameterSortenundReisescheckkonditionen::put",
        deserialize_with = "schema_layouts::RowHisrks2ParameterSortenundReisescheckkonditionen::required"
    )]
    pub parameter_sortenund_reisescheckkonditionen:
        schema_layouts::ParameterSortenUndReisescheckkonditionenV2,
}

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

/// Decoded `Hissr1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hissr1 {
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
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub auftragsidentifikation: Option<String>,
}

/// Decoded `Hissrs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hissrs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_sepastatusreport`.
    #[serde(
        serialize_with = "schema_layouts::RowHissrs1ParameterSepastatusreport::put",
        deserialize_with = "schema_layouts::RowHissrs1ParameterSepastatusreport::required"
    )]
    pub parameter_sepastatusreport: schema_layouts::ParameterSepastatusreportV1,
}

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

/// Decoded `Hiszt1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiszt1 {
    /// Table field `serverzeit`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::put",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::required"
    )]
    pub serverzeit: schema_layouts::ZeitstempelV1,
    /// Table field `zeitzone`.
    #[serde(
        serialize_with = "schema_layouts::RowHiszt1Zeitzone::put",
        deserialize_with = "schema_layouts::RowHiszt1Zeitzone::required"
    )]
    pub zeitzone: String,
}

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
#[derive(Clone, Debug, Eq, PartialEq, ::serde::Deserialize)]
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

impl crate::field::administration::NumberedPayload for Hiupa4 {}

impl crate::segments::SegmentPayload for Hiupa4 {
    const TYPE: &'static str = "HIUPA";
    const VERSION: u16 = 4;
}

/// Account-specific user parameters (`HIUPD:6`).
#[derive(Clone, Debug, Eq, PartialEq, ::serde::Deserialize)]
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

impl crate::field::administration::NumberedPayload for Hiupd6 {}

impl crate::segments::SegmentPayload for Hiupd6 {
    const TYPE: &'static str = "HIUPD";
    const VERSION: u16 = 6;
}

catalog_parameter_types! {
    Hiutas1, "HIUTAS", 1, {eingabe_anzahl_eintraege_erlaubt, alle_konten_erlaubt};
}

/// Decoded `Hiutas2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiutas2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_uebersicht_institutsverwalteter_auftraege_anfordern`.
    #[serde(
        serialize_with = "schema_layouts::RowHiutas2ParameterUebersichtInstitutsverwalteterAuftraegeAnfordern::put",
        deserialize_with = "schema_layouts::RowHiutas2ParameterUebersichtInstitutsverwalteterAuftraegeAnfordern::required"
    )]
    pub parameter_uebersicht_institutsverwalteter_auftraege_anfordern:
        schema_layouts::ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2,
}

/// Decoded `Hivdbs3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hivdbs3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_vordruckbestellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHivdbs3ParameterVordruckbestellung::put",
        deserialize_with = "schema_layouts::RowHivdbs3ParameterVordruckbestellung::required"
    )]
    pub parameter_vordruckbestellung: schema_layouts::ParameterVordruckbestellungV1,
}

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
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hivoo1 {
    /// Identifier bound to the original payment order.
    #[serde(with = "crate::field::extensions::binary")]
    pub vop_id: Vec<u8>,
    /// Bank disclosure for the user authorizing the opt-out.
    #[serde(with = "crate::field::extensions::fields::OptionalText::<65535>")]
    pub disclosure: Option<String>,
}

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
#[derive(Clone, Debug, Default, ::serde::Deserialize, Eq, PartialEq)]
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

/// Decoded `Hiwdu5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwdu5 {
    /// Table field `umsatzauskunft`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub umsatzauskunft: Vec<u8>,
}

catalog_layouts! {
    reference = true;
    Hiwdus5, "HIWDUS", 5, catalog_retention::Parameters<catalog_retention::RetentionDays>;
}

catalog_parameter_types! {
    Hiweks1, "HIWEKS", 1, {bestaetigungstext_strukturiert};
}

/// Decoded `Hiwfo2` table.
pub struct Hiwfo2 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwfo3` table.
pub struct Hiwfo3 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `exante_offenlegung_pdf`.
    pub exante_offenlegung_pdf: Option<Vec<u8>>,
    /// Table field `zielmarktdaten`.
    pub zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwfos2` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwfos2 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_fondsorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfos2ParameterFondsorder::put",
        deserialize_with = "schema_layouts::RowHiwfos2ParameterFondsorder::required"
    )]
    pub parameter_fondsorder: schema_layouts::ParameterFondsorderV2,
}

/// Decoded `Hiwfos3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwfos3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_fondsorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfos3ParameterFondsorder::put",
        deserialize_with = "schema_layouts::RowHiwfos3ParameterFondsorder::required"
    )]
    pub parameter_fondsorder: schema_layouts::ParameterFondsorderV3,
}

/// Decoded `Hiwfp3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwfp3 {
    /// Table field `festpreisangebotsnummer`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartennummer::put",
        deserialize_with = "schema_layouts::RowHiazk2Kartennummer::required"
    )]
    pub festpreisangebotsnummer: String,
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    /// Table field `wertpapierbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub wertpapierbezeichnung: Option<String>,
    /// Table field `wertpapiergruppe_text`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Auftragsreferenz::optional"
    )]
    pub wertpapiergruppe_text: Option<String>,
    /// Table field `nominalzinssatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub nominalzinssatz: Option<crate::field::Decimal>,
    /// Table field `nennwert`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub nennwert: Option<crate::field::Amount>,
    /// Table field `zinstermin`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Zinstermin::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Zinstermin::optional"
    )]
    pub zinstermin: Option<String>,
    /// Table field `mindestabnahmebetrag`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Kartenlimit::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Kartenlimit::optional"
    )]
    pub mindestabnahmebetrag: Option<crate::field::Amount>,
    /// Table field `einheit_der_effektennotiz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::optional"
    )]
    pub einheit_der_effektennotiz: Option<String>,
    /// Table field `kurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub kurs: Option<crate::field::Decimal>,
    /// Table field `ende_der_laufzeit`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2GueltigAb::maybe",
        deserialize_with = "schema_layouts::RowHiazk2GueltigAb::optional"
    )]
    pub ende_der_laufzeit: Option<jiff::civil::Date>,
    /// Table field `einloesungskurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub einloesungskurs: Option<crate::field::Decimal>,
    /// Table field `rendite`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub rendite: Option<crate::field::Decimal>,
    /// Table field `kontingentinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::optional"
    )]
    pub kontingentinformation: Option<String>,
}

/// Decoded `Hiwfps3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwfps3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_festpreisangebote`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfps3ParameterFestpreisangebote::put",
        deserialize_with = "schema_layouts::RowHiwfps3ParameterFestpreisangebote::required"
    )]
    pub parameter_festpreisangebote: schema_layouts::ParameterFestpreisangeboteV3,
}

/// Decoded `Hiwoa3` table.
pub struct Hiwoa3 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `auftragsidentifikation_alt`.
    pub auftragsidentifikation_alt: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_alt`.
    pub ordernummer_alt: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwoa4` table.
pub struct Hiwoa4 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `auftragsidentifikation_alt`.
    pub auftragsidentifikation_alt: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_alt`.
    pub ordernummer_alt: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwoas3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwoas3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierorderaenderung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwoas3ParameterWertpapierorderaenderung::put",
        deserialize_with = "schema_layouts::RowHiwoas3ParameterWertpapierorderaenderung::required"
    )]
    pub parameter_wertpapierorderaenderung: schema_layouts::ParameterWertpapierorderaenderungV3,
}

/// Decoded `Hiwoas4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwoas4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierorderaenderung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwoas4ParameterWertpapierorderaenderung::put",
        deserialize_with = "schema_layouts::RowHiwoas4ParameterWertpapierorderaenderung::required"
    )]
    pub parameter_wertpapierorderaenderung: schema_layouts::ParameterWertpapierorderaenderungV4,
}

/// Decoded `Hiwoh3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwoh3 {
    /// Table field `wertpapierorderstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::put",
        deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::required"
    )]
    pub wertpapierorderstatus: String,
    /// Table field `ordersplitt`.
    pub ordersplitt: bool,
    /// Table field `wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub wertpapierorder: Vec<u8>,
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
    /// Table field `gueltigkeitszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
}

catalog_layouts! {
    reference = true;
    Hiwohs3, "HIWOHS", 3, catalog_retention::Parameters<catalog_retention::OrderHistory>;
}

/// Decoded `Hiwpd6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpd6 {
    /// Table field `depotaufstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::put",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::required"
    )]
    pub depotaufstellung: Vec<u8>,
}

/// Decoded `Hiwpds6` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpds6 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_depotaufstellung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpds6ParameterDepotaufstellung::put",
        deserialize_with = "schema_layouts::RowHiwpds6ParameterDepotaufstellung::required"
    )]
    pub parameter_depotaufstellung: schema_layouts::ParameterDepotaufstellungV2,
}

/// Decoded `Hiwph3` table.
pub struct Hiwph3 {
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwphs3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwphs3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wichtige_informationen`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwphs3ParameterWichtigeInformationen::put",
        deserialize_with = "schema_layouts::RowHiwphs3ParameterWichtigeInformationen::required"
    )]
    pub parameter_wichtige_informationen: schema_layouts::ParameterWichtigeInformationenV2,
}

/// Decoded `Hiwpi3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpi3 {
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    /// Table field `wertpapierbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::maybe",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::optional"
    )]
    pub wertpapierbezeichnung: Option<String>,
    /// Table field `wertpapierinformation`.
    #[serde(
        serialize_with = "schema_layouts::RowHiazk2Bemerkungen::maybe",
        deserialize_with = "schema_layouts::RowHiazk2Bemerkungen::optional"
    )]
    pub wertpapierinformation: Option<String>,
    /// Table field `grafikformat`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Kontingentinformation::optional"
    )]
    pub grafikformat: Option<String>,
    /// Table field `grafik`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub grafik: Option<Vec<u8>>,
    /// Table field `weblink`.
    #[serde(
        serialize_with = "schema_layouts::RowHiape1Dokumentid::maybe",
        deserialize_with = "schema_layouts::RowHiape1Dokumentid::optional"
    )]
    pub weblink: Option<String>,
}

catalog_parameter_types! {
    Hiwpis3, "HIWPIS", 3, {depot_erforderlich};
}

/// Decoded `Hiwpk3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpk3 {
    /// Table field `wertpapierreferenz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::put",
        deserialize_with = "schema_layouts::RowHiwfp3Wertpapierreferenz::required"
    )]
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    /// Table field `wertpapierbezeichnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::put",
        deserialize_with = "schema_layouts::RowHibbs1Auftragsidentifikation::required"
    )]
    pub wertpapierbezeichnung: String,
    /// Table field `boersenplatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpk3Boersenplatz::put",
        deserialize_with = "schema_layouts::RowHiwpk3Boersenplatz::required"
    )]
    pub boersenplatz: String,
    /// Table field `einheit_der_effektennotiz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::put",
        deserialize_with = "schema_layouts::RowHiwfp3EinheitDerEffektennotiz::required"
    )]
    pub einheit_der_effektennotiz: String,
    /// Table field `zeitbezug`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Kursnotierungsart::optional"
    )]
    pub zeitbezug: Option<String>,
    /// Table field `wertpapierumsatz`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::maybe",
        deserialize_with = "schema_layouts::RowHiwfp3Nominalzinssatz::optional"
    )]
    pub wertpapierumsatz: Option<crate::field::Decimal>,
    /// Table field `kassakurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub kassakurs: Option<schema_layouts::BoersenkursV1>,
    /// Table field `vorboerse`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub vorboerse: Option<schema_layouts::BoersenkursV1>,
    /// Table field `eroeffnungskurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub eroeffnungskurs: Option<schema_layouts::BoersenkursV1>,
    /// Table field `letzter_kurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub letzter_kurs: Option<schema_layouts::BoersenkursV1>,
    /// Table field `nachboerse`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub nachboerse: Option<schema_layouts::BoersenkursV1>,
    /// Table field `vortageskurs`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub vortageskurs: Option<schema_layouts::BoersenkursV1>,
    /// Table field `jahreshoechststand`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub jahreshoechststand: Option<schema_layouts::BoersenkursV1>,
    /// Table field `jahrestiefststand`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub jahrestiefststand: Option<schema_layouts::BoersenkursV1>,
    /// Table field `ausgabepreis`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub ausgabepreis: Option<schema_layouts::BoersenkursV1>,
    /// Table field `ruecknahmepreis`.
    #[serde(
        serialize_with = "schema_layouts::RowHidvk2Geldkurs::maybe",
        deserialize_with = "schema_layouts::RowHidvk2Geldkurs::optional"
    )]
    pub ruecknahmepreis: Option<schema_layouts::BoersenkursV1>,
}

/// Decoded `Hiwpks3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpks3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierkurse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpks3ParameterWertpapierkurse::put",
        deserialize_with = "schema_layouts::RowHiwpks3ParameterWertpapierkurse::required"
    )]
    pub parameter_wertpapierkurse: schema_layouts::ParameterWertpapierkurseV2,
}

/// Decoded `Hiwpo3` table.
pub struct Hiwpo3 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `ausfuehrungsanzeige`.
    pub ausfuehrungsanzeige: Option<Vec<u8>>,
    /// Table field `wertpapierabrechnung`.
    pub wertpapierabrechnung: Option<Vec<u8>>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwpo4` table.
pub struct Hiwpo4 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `ausfuehrungsanzeige`.
    pub ausfuehrungsanzeige: Option<Vec<u8>>,
    /// Table field `wertpapierabrechnung`.
    pub wertpapierabrechnung: Option<Vec<u8>>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwpo5` table.
pub struct Hiwpo5 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `ordernummer_splitting`.
    pub ordernummer_splitting: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `ausfuehrungsanzeige`.
    pub ausfuehrungsanzeige: Option<Vec<u8>>,
    /// Table field `wertpapierabrechnung`.
    pub wertpapierabrechnung: Option<Vec<u8>>,
    /// Table field `exante_offenlegung_pdf`.
    pub exante_offenlegung_pdf: Option<Vec<u8>>,
    /// Table field `zielmarktdaten`.
    pub zielmarktdaten: Option<schema_layouts::ZielmarktdatenV1>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

/// Decoded `Hiwpos3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpos3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::put",
        deserialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::required"
    )]
    pub parameter_wertpapierorder: schema_layouts::ParameterWertpapierorderV3,
}

/// Decoded `Hiwpos4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpos4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::put",
        deserialize_with = "schema_layouts::RowHiwpos3ParameterWertpapierorder::required"
    )]
    pub parameter_wertpapierorder: schema_layouts::ParameterWertpapierorderV3,
}

/// Decoded `Hiwpos5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwpos5 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierorder`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwpos5ParameterWertpapierorder::put",
        deserialize_with = "schema_layouts::RowHiwpos5ParameterWertpapierorder::required"
    )]
    pub parameter_wertpapierorder: schema_layouts::ParameterWertpapierorderV4,
}

/// Decoded `Hiwpr3` table.
pub struct Hiwpr3 {
    /// Table field `wertpapierbezeichnung`.
    pub wertpapierbezeichnung: String,
    /// Table field `stammdaten_lieferbar`.
    pub stammdaten_lieferbar: bool,
    /// Table field `kursdaten_lieferbar`.
    pub kursdaten_lieferbar: bool,
    /// Table field `wertpapierinformationen_lieferbar`.
    pub wertpapierinformationen_lieferbar: bool,
    /// Table field `wertpapierreferenz`.
    pub wertpapierreferenz: Vec<schema_layouts::WertpapierreferenzV2>,
}

/// Decoded `Hiwprs3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwprs3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierreferenznummern`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwprs3ParameterWertpapierreferenznummern::put",
        deserialize_with = "schema_layouts::RowHiwprs3ParameterWertpapierreferenznummern::required"
    )]
    pub parameter_wertpapierreferenznummern: schema_layouts::ParameterWertpapierreferenznummernV2,
}

/// Decoded `Hiwps3` table.
pub struct Hiwps3 {
    /// Table field `erneutes_senden_erforderlich`.
    pub erneutes_senden_erforderlich: bool,
    /// Table field `auftragsidentifikation`.
    pub auftragsidentifikation: Option<String>,
    /// Table field `ordernummer`.
    pub ordernummer: Option<String>,
    /// Table field `wertpapierorderstatus`.
    pub wertpapierorderstatus: Option<String>,
    /// Table field `auftragsbezogene_informationen`.
    pub auftragsbezogene_informationen: Option<String>,
    /// Table field `wichtige_informationen`.
    pub wichtige_informationen: Vec<schema_layouts::WichtigeInformationenV2>,
}

catalog_parameter_types! {
    Hiwpss3, "HIWPSS", 3, {depot_erforderlich, wichtige_informationen_verpflichtend};
}

/// Decoded `Hiwsd3` table.
pub struct Hiwsd3 {
    /// Table field `wertpapierreferenz`.
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    /// Table field `wertpapierbezeichnung`.
    pub wertpapierbezeichnung: String,
    /// Table field `einheit_der_effektennotiz`.
    pub einheit_der_effektennotiz: String,
    /// Table field `wertpapierkategorie`.
    pub wertpapierkategorie: String,
    /// Table field `wertpapierart`.
    pub wertpapierart: Option<u64>,
    /// Table field `wertpapiergruppe`.
    pub wertpapiergruppe: Option<String>,
    /// Table field `wertpapierart_text`.
    pub wertpapierart_text: Option<String>,
    /// Table field `depotwaehrung`.
    pub depotwaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `abrechnungswaehrung`.
    pub abrechnungswaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `ordern_moeglich`.
    pub ordern_moeglich: Option<String>,
    /// Table field `risikoklasse_des_wertpapiers`.
    pub risikoklasse_des_wertpapiers: Option<String>,
    /// Table field `emittent`.
    pub emittent: Option<u64>,
    /// Table field `weitere_informationen`.
    pub weitere_informationen: Option<String>,
    /// Table field `stammdaten_aktien`.
    pub stammdaten_aktien: Option<schema_layouts::StammdatenAktienV2>,
    /// Table field `stammdaten_renten`.
    pub stammdaten_renten: Option<schema_layouts::StammdatenRentenV2>,
    /// Table field `stammdaten_fonds`.
    pub stammdaten_fonds: Option<schema_layouts::StammdatenFondsV1>,
    /// Table field `stammdaten_optionsscheine`.
    pub stammdaten_optionsscheine: Option<schema_layouts::StammdatenOptionsscheineV1>,
    /// Table field `boersenplatzinformation`.
    pub boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
}

/// Decoded `Hiwsd4` table.
pub struct Hiwsd4 {
    /// Table field `wertpapierreferenz`.
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    /// Table field `wertpapierbezeichnung`.
    pub wertpapierbezeichnung: String,
    /// Table field `einheit_der_effektennotiz`.
    pub einheit_der_effektennotiz: String,
    /// Table field `wertpapierkategorie`.
    pub wertpapierkategorie: String,
    /// Table field `wertpapierart`.
    pub wertpapierart: Option<u64>,
    /// Table field `wertpapiergruppe`.
    pub wertpapiergruppe: Option<String>,
    /// Table field `wertpapierart_text`.
    pub wertpapierart_text: Option<String>,
    /// Table field `kennzeichen_komplexes_finanzinstrument`.
    pub kennzeichen_komplexes_finanzinstrument: Option<String>,
    /// Table field `bestexecutionboersenplatz`.
    pub bestexecutionboersenplatz: Option<String>,
    /// Table field `depot`.
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `kennzeichen_executiononlydepot`.
    pub kennzeichen_executiononlydepot: Option<bool>,
    /// Table field `direkthandeldepot`.
    pub direkthandeldepot: Option<bool>,
    /// Table field `depotwaehrung`.
    pub depotwaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `abrechnungswaehrung`.
    pub abrechnungswaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `ordern_moeglich`.
    pub ordern_moeglich: Option<String>,
    /// Table field `risikoklasse_des_wertpapiers`.
    pub risikoklasse_des_wertpapiers: Option<String>,
    /// Table field `emittent`.
    pub emittent: Option<u64>,
    /// Table field `weitere_informationen`.
    pub weitere_informationen: Option<String>,
    /// Table field `stammdaten_aktien`.
    pub stammdaten_aktien: Option<schema_layouts::StammdatenAktienV2>,
    /// Table field `stammdaten_renten`.
    pub stammdaten_renten: Option<schema_layouts::StammdatenRentenV2>,
    /// Table field `stammdaten_fonds`.
    pub stammdaten_fonds: Option<schema_layouts::StammdatenFondsV2>,
    /// Table field `stammdaten_optionsscheine`.
    pub stammdaten_optionsscheine: Option<schema_layouts::StammdatenOptionsscheineV1>,
    /// Table field `boersenplatzinformation`.
    pub boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
}

/// Decoded `Hiwsd5` table.
pub struct Hiwsd5 {
    /// Table field `wertpapierreferenz`.
    pub wertpapierreferenz: schema_layouts::WertpapierreferenzV2,
    /// Table field `wertpapierbezeichnung`.
    pub wertpapierbezeichnung: String,
    /// Table field `einheit_der_effektennotiz`.
    pub einheit_der_effektennotiz: String,
    /// Table field `wertpapierkategorie`.
    pub wertpapierkategorie: String,
    /// Table field `wertpapierart`.
    pub wertpapierart: Option<u64>,
    /// Table field `wertpapiergruppe`.
    pub wertpapiergruppe: Option<String>,
    /// Table field `wertpapierart_text`.
    pub wertpapierart_text: Option<String>,
    /// Table field `kennzeichen_komplexes_finanzinstrument`.
    pub kennzeichen_komplexes_finanzinstrument: Option<String>,
    /// Table field `bestexecutionboersenplatz`.
    pub bestexecutionboersenplatz: Option<String>,
    /// Table field `depot`.
    pub depot: Option<crate::field::NationalAccount>,
    /// Table field `kennzeichen_executiononlydepot`.
    pub kennzeichen_executiononlydepot: Option<bool>,
    /// Table field `direkthandeldepot`.
    pub direkthandeldepot: Option<bool>,
    /// Table field `depotwaehrung`.
    pub depotwaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `abrechnungswaehrung`.
    pub abrechnungswaehrung: Option<crate::field::CurrencyCode>,
    /// Table field `ordern_moeglich`.
    pub ordern_moeglich: Option<String>,
    /// Table field `risikoklasse_des_wertpapiers`.
    pub risikoklasse_des_wertpapiers: Option<String>,
    /// Table field `emittent`.
    pub emittent: Option<u64>,
    /// Table field `weitere_informationen`.
    pub weitere_informationen: Option<String>,
    /// Table field `stammdaten_aktien`.
    pub stammdaten_aktien: Option<schema_layouts::StammdatenAktienV2>,
    /// Table field `stammdaten_renten`.
    pub stammdaten_renten: Option<schema_layouts::StammdatenRentenV2>,
    /// Table field `stammdaten_fonds`.
    pub stammdaten_fonds: Option<schema_layouts::StammdatenFondsV2>,
    /// Table field `stammdaten_optionsscheine`.
    pub stammdaten_optionsscheine: Option<schema_layouts::StammdatenOptionsscheineV1>,
    /// Table field `kennzeichen_priiprelevantes_wertpapier`.
    pub kennzeichen_priiprelevantes_wertpapier: bool,
    /// Table field `priipsidentifikation`.
    pub priipsidentifikation: Option<String>,
    /// Table field `link_kid_wai`.
    pub link_kid_wai: Option<String>,
    /// Table field `versionsnummer_link_kid_wai`.
    pub versionsnummer_link_kid_wai: Option<String>,
    /// Table field `hinweistext_link_kid_wai`.
    pub hinweistext_link_kid_wai: Option<String>,
    /// Table field `boersenplatzinformation`.
    pub boersenplatzinformation: Vec<schema_layouts::BoersenplatzinformationV3>,
}

/// Decoded `Hiwsds3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwsds3 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierstammdaten`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::put",
        deserialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::required"
    )]
    pub parameter_wertpapierstammdaten: schema_layouts::ParameterWertpapierstammdatenV1,
}

/// Decoded `Hiwsds4` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwsds4 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierstammdaten`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::put",
        deserialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::required"
    )]
    pub parameter_wertpapierstammdaten: schema_layouts::ParameterWertpapierstammdatenV1,
}

/// Decoded `Hiwsds5` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwsds5 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_wertpapierstammdaten`.
    #[serde(
        serialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::put",
        deserialize_with = "schema_layouts::RowHiwsds3ParameterWertpapierstammdaten::required"
    )]
    pub parameter_wertpapierstammdaten: schema_layouts::ParameterWertpapierstammdatenV1,
}

/// Decoded `Hiwso3` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hiwso3 {
    /// Table field `depot`.
    #[serde(
        serialize_with = "schema_layouts::RowHifga4Anlagekonto::put",
        deserialize_with = "schema_layouts::RowHifga4Anlagekonto::required"
    )]
    pub depot: crate::field::NationalAccount,
    /// Table field `wertpapierorderstatus`.
    #[serde(
        serialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::put",
        deserialize_with = "schema_layouts::RowHioan2Wertpapierorderstatus::required"
    )]
    pub wertpapierorderstatus: String,
    /// Table field `ordersplitt`.
    pub ordersplitt: bool,
    /// Table field `order_aenderbar`.
    pub order_aenderbar: bool,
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
    /// Table field `vormerkungszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub vormerkungszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `gueltigkeitszeitpunkt`.
    #[serde(
        serialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::maybe",
        deserialize_with = "schema_layouts::RowHidsb1Buchungszeitpunkt::optional"
    )]
    pub gueltigkeitszeitpunkt: Option<schema_layouts::ZeitstempelV1>,
    /// Table field `ausfuehrungsanzeige`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub ausfuehrungsanzeige: Option<Vec<u8>>,
    /// Table field `wertpapierabrechnung`.
    #[serde(
        serialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::maybe",
        deserialize_with = "schema_layouts::RowHiapn1Bestaetigungscode::optional"
    )]
    pub wertpapierabrechnung: Option<Vec<u8>>,
}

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

/// Decoded `Hizdas1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hizdas1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_aendern_ausfuehrungsdatum_zahlungsverkehrsdatei`.
    #[serde(
        serialize_with = "schema_layouts::RowHizdas1ParameterAendernAusfuehrungsdatumZahlungsverkehrsdatei::put",
        deserialize_with = "schema_layouts::RowHizdas1ParameterAendernAusfuehrungsdatumZahlungsverkehrsdatei::required"
    )]
    pub parameter_aendern_ausfuehrungsdatum_zahlungsverkehrsdatei:
        schema_layouts::ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1,
}

/// Decoded `Hizdfs1` table.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hizdfs1 {
    /// Table field `maximale_anzahl_auftraege`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::put",
        deserialize_with = "schema_layouts::RowHiaoms2MaximaleAnzahlAuftraege::required"
    )]
    pub maximale_anzahl_auftraege: u64,
    /// Table field `anzahl_signaturen_mindestens`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::put",
        deserialize_with = "schema_layouts::RowHiaoms2AnzahlSignaturenMindestens::required"
    )]
    pub anzahl_signaturen_mindestens: u64,
    /// Table field `sicherheitsklasse`.
    #[serde(
        serialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::put",
        deserialize_with = "schema_layouts::RowHiaoms2Sicherheitsklasse::required"
    )]
    pub sicherheitsklasse: crate::field::job::SecurityClass,
    /// Table field `parameter_zahlungsverkehrsdatei_freigeben`.
    #[serde(
        serialize_with = "schema_layouts::RowHizdfs1ParameterZahlungsverkehrsdateiFreigeben::put",
        deserialize_with = "schema_layouts::RowHizdfs1ParameterZahlungsverkehrsdateiFreigeben::required"
    )]
    pub parameter_zahlungsverkehrsdatei_freigeben:
        schema_layouts::ParameterZahlungsverkehrsdateiFreigebenV1,
}

catalog_parameter_types! {
    Hizdls1, "HIZDLS", 1, {};
}
