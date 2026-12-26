//! Shared implementation macros for segment payloads.

/// Formats only explicitly listed diagnostic fields, omitting sensitive data.
macro_rules! redacted_debug {
    ($name:ident $(, $field:ident)*) => {
        impl ::std::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.debug_struct(stringify!($name))
                    $(.field(stringify!($field), &self.$field))*
                    .finish_non_exhaustive()
            }
        }
    };
}

/// Declares the field types and their wire order together.
macro_rules! record {
    ($(#[$record_attr:meta])* $name:ident, $($(#[$attr:meta])* $field:ident: $ty:ty,)*) => {
        $(#[$record_attr])*
        #[doc = concat!("Decoded `", stringify!($name), "` table.")]
        pub struct $name {
            $(#[doc = concat!("Table field `", stringify!($field), "`.")]
            $(#[$attr])*
            pub $field: $ty,)*
        }
    };
}

/// Defines distinct wire identities for layouts sharing a body codec.
macro_rules! catalog_layouts {
    (reference = $required:literal; $($name:ident, $id:literal, $ver:literal, $body:ty;)+) => {
        $(#[doc = concat!("Payload for `", $id, "` version ", stringify!($ver), ".")]
        #[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name(#[doc = "Business fields in wire order."] pub $body);
        impl $crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn accepts_reference(reference: Option<u16>) -> bool { reference.is_some() == $required }
        }
        impl $name {
            /// Encodes the body with its checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, $crate::field::catalog::CatalogError> {
                $crate::field::catalog::encode(self, number, reference)
            }
        })+
    };
}

/// Serializes a payload through its checked positional representation.
macro_rules! legacy_mobile_serialize_body {
    ($name:ident, |$this:ident| $body:block) => {
        impl TryFrom<&$name> for crate::serde::value::Body {
            type Error = crate::field::security::SecurityError;
            fn try_from($this: &$name) -> Result<Self, Self::Error> $body
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                crate::serde::value::Body::try_from(self)
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }
    };
}

/// Binds the fixed fields and the version-specific option suffix.
macro_rules! legacy_mobile_connection {
    ($name:ident,$options:ident,$($field:ident:$adapter:ident),+) => {
        impl TryFrom<crate::serde::value::Body> for $name {
            type Error = crate::field::security::SecurityError;
            fn try_from(body: crate::serde::value::Body) -> Result<Self, Self::Error> {
                let [$($field,)+ tail @ ..] = body.0.as_slice() else {
                    return Err(crate::field::security::SecurityError::Field("connection fields"));
                };
                Ok(Self {
                    $($field: crate::field::security::legacy_mobile::representation::$adapter::read($field)?,)+
                    options: crate::field::security::legacy_mobile::$options::from_groups(tail)?,
                })
            }
        }
        legacy_mobile_serialize_body!($name, |value| {
            let mut groups = vec![$(crate::field::security::legacy_mobile::representation::$adapter::write(&value.$field)?),+];
            value.options.append(&mut groups)?;
            Ok(crate::serde::value::Body(groups))
        });
    };
}

/// Binds named flags to consecutive parameter positions.
macro_rules! legacy_mobile_parameter_body {
    ($name:ident $(, $field:ident)*) => {
        impl TryFrom<crate::serde::value::Body> for $name {
            type Error = crate::field::security::SecurityError;
            fn try_from(body: crate::serde::value::Body) -> Result<Self, Self::Error> {
                let (header, [$($field),*]) = crate::field::security::legacy_mobile::representation::flags(body)?;
                Ok(Self { header, $($field),* })
            }
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                crate::field::security::legacy_mobile::representation::parameters(self.header, &[$(self.$field),*]).serialize(s)
            }
        }
    };
}

/// Associates a mobile payload with its wire identifier and version.
macro_rules! legacy_mobile_layout {
    ($name:ident, $id:literal, $v:literal) => {
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $v;
        }
    };
}

/// Defines a registration order with layout-specific options.
macro_rules! legacy_mobile_register {
    ($name:ident, $id:literal, $v:literal, $options:ident) => {
        #[doc = concat!("Registers a mobile connection (", $id, ").")]
        #[derive(Debug, ::serde::Deserialize, Eq, PartialEq)]
        #[serde(try_from = "crate::serde::value::Body")]
        pub struct $name {
            /// National phone number.
            pub phone: sec::Secret<String>,
            /// New medium name.
            pub name: sec::Secret<String>,
            /// Optional connection settings.
            pub options: crate::field::security::legacy_mobile::$options,
        }
        legacy_mobile_connection!($name, $options, phone: Phone, name: Name);
        legacy_mobile_layout!($name, $id, $v);
    };
}

/// Defines a change order with layout-specific options.
macro_rules! legacy_mobile_change {
    ($name:ident, $id:literal, $v:literal, $options:ident) => {
        #[doc = concat!("Changes a registered mobile connection (", $id, ").")]
        #[derive(Debug, ::serde::Deserialize, Eq, PartialEq)]
        #[serde(try_from = "crate::serde::value::Body")]
        pub struct $name {
            /// Replacement national phone number.
            pub phone: Option<sec::Secret<String>>,
            /// Current medium name.
            pub old_name: sec::Secret<String>,
            /// Replacement medium name.
            pub new_name: sec::Secret<String>,
            /// Optional connection settings.
            pub options: crate::field::security::legacy_mobile::$options,
        }
        legacy_mobile_connection!($name, $options, phone: OptionalPhone, old_name: Name, new_name: Name);
        legacy_mobile_layout!($name, $id, $v);
    };
}

/// Defines an activation order with its code length limit.
macro_rules! legacy_mobile_activate {
    ($name:ident, $v:literal, $adapter:literal) => {
        /// Activates a registered mobile connection.
        #[derive(Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        pub struct $name {
            /// Medium to activate.
            #[serde(with = "crate::field::security::legacy_mobile::representation::Field::<32>")]
            pub name: sec::Secret<String>,
            /// Bank-issued activation code.
            #[serde(with = $adapter)]
            pub code: sec::Secret<String>,
        }
        legacy_mobile_layout!($name, "HKMTF", $v);
    };
}

/// Defines bank parameters with a fixed set of boolean requirements.
macro_rules! legacy_mobile_parameters {
    ($name:ident, $id:literal, $v:literal $(, $field:ident: $doc:literal)*) => {
        #[doc = concat!("Bank parameters for `", $id, "`.")]
        #[derive(Debug, ::serde::Deserialize, Eq, PartialEq)]
        #[serde(try_from = "crate::serde::value::Body")]
        pub struct $name {
            /// Common order limits.
            pub header: crate::field::job::JobParameters,
            $(#[doc = $doc] pub $field: bool,)*
        }
        legacy_mobile_parameter_body!($name $(, $field)*);
        legacy_mobile_layout!($name, $id, $v);
    };
}

/// Decodes `HITANS` layouts without losing their field validation errors.
macro_rules! tan_parameter_layout {
    ($name:ident, $version:literal) => {
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = "HITANS";
            const VERSION: u16 = $version;

            fn decode_body(
                segment: &crate::wire::ParsedSegment,
            ) -> Result<Self, crate::serde::Error> {
                let body = crate::serde::de::from_body::<crate::serde::value::Body>(segment)?;
                Self::try_from(body).map_err(crate::serde::Error::validation)
            }
        }
    };
}

/// Defines a parameter segment with its version-specific method layout.
macro_rules! legacy_params_payload {
    ($name:ident, $version:literal, $method:ident, |$m:ident, $o:ident| $valid:expr $(, $signature:ident)?) => {
        #[doc = concat!("Archived `HITANS` version ", stringify!($version), " parameters.")]
        #[derive(Clone, ::serde::Deserialize, Eq, PartialEq)]
        #[serde(try_from = "crate::serde::value::Body")]
        pub struct $name {
            /// Shared business parameter limits.
            pub header: crate::field::job::JobParameters,
            /// Bank-wide method options.
            pub options: crate::field::security::legacy_params::Options,
            $(/// Bank response signature profile.
            pub $signature: u16,)?
            /// Advertised methods.
            pub methods: Vec<crate::field::security::legacy_params::$method>,
        }

        impl $name {
            /// Checks cross-field process constraints for every advertisement.
            fn valid_process(&self) -> bool {
                let $o = &self.options;
                self.methods.iter().all(|$m| $valid)
            }
        }

        impl TryFrom<crate::serde::value::Body> for $name {
            type Error = crate::wire::writer::WriteError;

            fn try_from(body: crate::serde::value::Body) -> Result<Self, crate::wire::writer::WriteError> {
                let mut groups = body.0;
                let crate::serde::value::Group(elements) = groups.pop().ok_or(crate::wire::writer::WriteError::InvalidField("method parameters"))?;
                let header = crate::field::security::pins::job::decode(&groups)?;
                let mut slots = elements.into_iter().peekable();
                let options = <crate::field::security::legacy_params::Options as crate::field::security::legacy_params::positional::Elements>::take(&mut slots)?;
                $(let $signature = <crate::field::security::legacy_params::positional::ZeroOrTwo as crate::field::security::legacy_params::positional::Elements>::take(&mut slots)?;)?
                let mut methods = Vec::new();
                while slots.peek().is_some() {
                    if methods.len() == 98 {
                        return Err(crate::wire::writer::WriteError::InvalidField("method count"));
                    }
                    methods.push(<crate::field::security::legacy_params::$method as crate::field::security::legacy_params::positional::Elements>::take(&mut slots)?);
                }
                let value = Self { header, options, $($signature,)? methods };
                if value.methods.is_empty() || !value.valid_process() {
                    return Err(crate::wire::writer::WriteError::InvalidField("method parameters"));
                }
                Ok(value)
            }
        }

        impl TryFrom<&$name> for crate::serde::value::Body {
            type Error = crate::wire::writer::WriteError;

            fn try_from(value: &$name) -> Result<Self, crate::wire::writer::WriteError> {
                if !(1..=98).contains(&value.methods.len()) || !value.valid_process() {
                    return Err(crate::wire::writer::WriteError::InvalidField("method parameters"));
                }
                let mut slots = Vec::new();
                <crate::field::security::legacy_params::Options as crate::field::security::legacy_params::positional::Elements>::put(&value.options, &mut slots)?;
                $(<crate::field::security::legacy_params::positional::ZeroOrTwo as crate::field::security::legacy_params::positional::Elements>::put(&value.$signature, &mut slots)?;)?
                for method in &value.methods {
                    <crate::field::security::legacy_params::$method as crate::field::security::legacy_params::positional::Elements>::put(method, &mut slots)?;
                }
                while matches!(slots.last(), Some(crate::serde::value::Element::Omitted)) {
                    slots.pop();
                }
                let mut groups = Vec::from(crate::field::security::pins::job::encode(value.header));
                groups.push(crate::serde::value::Group(slots));
                Ok(crate::serde::value::Body(groups))
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                crate::serde::value::Body::try_from(self).map_err(::serde::ser::Error::custom)?.serialize(serializer)
            }
        }

        tan_parameter_layout!($name, $version);
    };
}

/// Defines a concrete archived layout in wire order, after the process code.
macro_rules! legacy_tan_layout {
    ($name:ident, $kind:literal, $version:literal, $width:literal, |$s:ident| $valid:expr;
        $( $(#[$doc:meta])* $idx:literal $field:ident : $ty:ty, $max:expr; )+) => {
        #[doc = concat!("Payload of archived `", $kind, "` version ", stringify!($version), ".")]
        #[derive(Clone, Debug)]
        pub struct $name {
            /// Step in the two-step TAN process.
            pub process: u16,
            $( $(#[$doc])* pub $field: $ty, )+
        }

        impl $name {
            /// Checks process dependencies that do not require dialog context.
            fn validate(&self) -> Result<(), crate::field::security::SecurityError> {
                let $s = self;
                if (1..=4).contains(&self.process) && ($valid) { Ok(()) }
                else { Err(crate::field::security::SecurityError::Field("TAN process fields")) }
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.validate().map_err(::serde::ser::Error::custom)?;
                let mut groups = vec![
                    crate::field::security::legacy_tan::body::Populated::encode(&self.process, 1).map_err(::serde::ser::Error::custom)?,
                    $(crate::field::security::legacy_tan::body::BodySlot::to_group(&self.$field, $max).map_err(::serde::ser::Error::custom)?,)+
                ];
                groups.truncate(groups.iter().rposition(|g| !g.0.is_empty()).map_or(0, |i| i + 1));
                crate::serde::value::Body(groups).serialize(serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let crate::serde::value::Body(groups) = crate::serde::value::Body::deserialize(deserializer)?;
                if !(1..=$width).contains(&groups.len()) {
                    return Err(::serde::de::Error::custom("TAN group count"));
                }
                let mut groups = groups.into_iter();
                let payload = Self {
                    process: <u16 as crate::field::security::legacy_tan::body::Populated>::decode(groups.next().expect("checked group count"), 1)
                        .map_err(::serde::de::Error::custom)?,
                    $($field: crate::field::security::legacy_tan::body::BodySlot::from_group(groups.next(), $max)
                        .map_err(::serde::de::Error::custom)?,)+
                };
                payload.validate().map_err(::serde::de::Error::custom)?;
                Ok(payload)
            }
        }

        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $kind;
            const VERSION: u16 = $version;
        }
    };
}

/// Checks rules common to customer requests.
macro_rules! legacy_tan_request {
    ($r:expr) => {
        ($r.process == 1 || $r.order_hash.is_none())
            && (!matches!($r.process, 2 | 3) || $r.order_reference.is_some())
            && ($r.further_tan.is_some() == matches!($r.process, 1 | 2))
    };
}

/// Checks the cancellation and challenge fields introduced in version two.
macro_rules! legacy_tan_challenge_class {
    ($r:expr) => {
        ($r.cancel.is_none() || $r.process == 2)
            && ($r.challenge_class.is_none() || $r.process == 1)
            && ($r.parameters.is_empty() || $r.challenge_class.is_some())
    };
}

/// Checks rules common to bank responses.
macro_rules! legacy_tan_response {
    ($r:expr) => {
        ($r.process == 1 || ($r.order_hash.is_none() && $r.order_reference.is_some()))
            && ($r.process == 2 || $r.challenge.is_some())
    };
}
