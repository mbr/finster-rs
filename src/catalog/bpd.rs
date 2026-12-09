//! Common bank parameter fields and codecs for fixed-size parameter groups.

/// Defines the body with three scalar DEGs and, when declared, one flag DEG.
macro_rules! parameter_struct {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common BPD prefix.
            pub common: JobParameters,
        }
    };
    ($(#[$doc:meta])* $name:ident $(, $field:ident)+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Common BPD prefix preceding the business-specific parameter DEG.
            pub common: JobParameters,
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
                let common = JobParameters::new(max, signatures, class)
                    .map_err(::serde::de::Error::custom)?;
                Ok(Self { common, $($field,)+ })
            }
        }
    };
}
pub(super) use parameter_struct;

/// Defines concrete parameter payloads from verified schema tuples.
macro_rules! parameter_types {
    ($($name:ident, $id:literal, $ver:literal, {$($field:ident),*};)*) => {
        $(super::bpd::parameter_struct!(
            #[doc = concat!("Bank parameter body for `", $id, "` version ", stringify!($ver), ".")]
            $name $(, $field)*
        );
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn accepts_reference(reference: Option<u16>) -> bool { reference.is_some() }
        }
        impl $name {
            /// Encodes the concrete parameter body with a checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, super::CatalogError> {
                super::encode(self, number, reference)
            }
        })*
    }
}
pub(super) use parameter_types;
