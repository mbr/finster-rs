//! Archived two-step TAN messages from PIN/TAN E.1.1 through E.1.5.
//! These codecs do not evaluate requirements conditional on bank parameters.

use jiff::civil::DateTime;
use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use self::{
    body::{BodySlot, Populated},
    fields::Slot,
};
use super::{SecurityError, groups, number, shape, tan::Account};
use crate::{
    segments::SegmentPayload,
    serde::value::Body,
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

mod body;
mod fields;

/// Defines a concrete archived layout in wire order, after the process code.
macro_rules! layout {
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
            fn validate(&self) -> Result<(), SecurityError> {
                let $s = self;
                if (1..=4).contains(&self.process) && ($valid) { Ok(()) }
                else { Err(SecurityError::Field("TAN process fields")) }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.validate().map_err(serde::ser::Error::custom)?;
                let mut groups = vec![
                    self.process.encode(1).map_err(serde::ser::Error::custom)?,
                    $(self.$field.to_group($max).map_err(serde::ser::Error::custom)?,)+
                ];
                groups.truncate(groups.iter().rposition(|g| !g.0.is_empty()).map_or(0, |i| i + 1));
                Body(groups).serialize(serializer)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let Body(groups) = Body::deserialize(deserializer)?;
                if !(1..=$width).contains(&groups.len()) {
                    return Err(serde::de::Error::custom("TAN group count"));
                }
                let mut groups = groups.into_iter();
                let payload = Self {
                    process: u16::decode(groups.next().expect("checked group count"), 1)
                        .map_err(serde::de::Error::custom)?,
                    $($field: BodySlot::from_group(groups.next(), $max)
                        .map_err(serde::de::Error::custom)?,)+
                };
                payload.validate().map_err(serde::de::Error::custom)?;
                Ok(payload)
            }
        }

        impl SegmentPayload for $name {
            type DecodeError = SecurityError;
            const TYPE: &'static str = $kind;
            const VERSION: u16 = $version;

            fn decode_body(segment: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                if segment.reference().is_some() != (Self::TYPE == "HITAN") {
                    return Err(SecurityError::Field("TAN header reference"));
                }
                groups(segment, 1, $width)?;
                shape(segment, 0, 1, 1)?;
                let payload = Self {
                    process: number(segment, 0, 0, 1)? as u16,
                    $($field: Slot::read(segment, $idx, $max)?,)+
                };
                payload.validate()?;
                Ok(payload)
            }

            fn write(&self, out: &mut SegmentWriter) -> Result<(), WriteError> {
                self.validate()?;
                out.deg().de(WireText::an(&self.process.to_string())?);
                let mut next = 1;
                $(self.$field.write_at(out, &mut next, $idx, $max)?;)+
                Ok(())
            }
        }
    };
}

/// Checks rules common to customer requests.
macro_rules! request {
    ($r:expr) => {
        ($r.process == 1 || $r.order_hash.is_none())
            && (!matches!($r.process, 2 | 3) || $r.order_reference.is_some())
            && ($r.further_tan.is_some() == matches!($r.process, 1 | 2))
    };
}

/// Checks the cancellation and challenge fields introduced in version two.
macro_rules! challenge_class {
    ($r:expr) => {
        ($r.cancel.is_none() || $r.process == 2)
            && ($r.challenge_class.is_none() || $r.process == 1)
            && ($r.parameters.is_empty() || $r.challenge_class.is_some())
    };
}

/// Checks rules common to bank responses.
macro_rules! response {
    ($r:expr) => {
        ($r.process == 1 || ($r.order_hash.is_none() && $r.order_reference.is_some()))
            && ($r.process == 2 || $r.challenge.is_some())
    };
}

layout! {
    Hktan1, "HKTAN", 1, 6,
    |r| request!(r)
        && (!matches!(r.process, 1 | 4) || r.order_reference.is_none())
        && (r.additional_info.is_none() || r.process == 1);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Additional method-specific TAN information.
    5 additional_info: Option<Secret<String>>, 99;
}

layout! {
    Hktan2, "HKTAN", 2, 8,
    |r| request!(r)
        && challenge_class!(r);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    5 cancel: Option<bool>, 1;
    /// Method-specific challenge class.
    6 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    7 parameters: Vec<Option<Secret<String>>>, 999;
}

layout! {
    Hktan3, "HKTAN", 3, 9,
    |r| request!(r)
        && challenge_class!(r);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    5 cancel: Option<bool>, 1;
    /// Method-specific challenge class.
    6 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    7 parameters: Vec<Option<Secret<String>>>, 999;
    /// Designated TAN medium.
    8 medium: Option<Secret<String>>, 32;
}

layout! {
    Hktan4, "HKTAN", 4, 10,
    |r| request!(r)
        && challenge_class!(r)
        && (r.sms_account.is_none() || r.process != 2);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Designated TAN list.
    3 list_number: Option<Secret<String>>, 20;
    /// Whether a further TAN will follow.
    4 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    5 cancel: Option<bool>, 1;
    /// Account to debit for SMS charges.
    6 sms_account: Option<Account>, 0;
    /// Method-specific challenge class.
    7 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    8 parameters: Vec<Option<Secret<String>>>, 999;
    /// Designated TAN medium.
    9 medium: Option<Secret<String>>, 32;
}

layout! {
    Hktan5, "HKTAN", 5, 12,
    |r| request!(r)
        && challenge_class!(r)
        && (r.order_type.is_some() == (r.process == 1))
        && (r.account.is_none() || r.process == 1);
    /// Segment identifier of the order being authorized.
    1 order_type: Option<Secret<String>>, 6;
    /// Ordering account.
    2 account: Option<Account>, 0;
    /// Hash of the authorized order.
    3 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    4 order_reference: Option<Secret<String>>, 35;
    /// Designated TAN list.
    5 list_number: Option<Secret<String>>, 20;
    /// Whether a further TAN will follow.
    6 further_tan: Option<bool>, 1;
    /// Whether to cancel the referenced order.
    7 cancel: Option<bool>, 1;
    /// Account to debit for SMS charges.
    8 sms_account: Option<Account>, 0;
    /// Method-specific challenge class.
    9 challenge_class: Option<u16>, 2;
    /// Positional challenge class parameters.
    10 parameters: Vec<Option<Secret<String>>>, 999;
    /// Designated TAN medium.
    11 medium: Option<Secret<String>>, 32;
}

layout! {
    Hitan1, "HITAN", 1, 7,
    |r| response!(r)
        && (r.additional_info.is_none() || r.process == 1);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<Secret<String>>, 256;
    /// Challenge expiry in bank-local time.
    4 expires: Option<DateTime>, 0;
    /// Designated TAN list.
    5 list_number: Option<Secret<String>>, 20;
    /// Additional method-specific TAN information.
    6 additional_info: Option<Secret<String>>, 99;
}

layout! {
    Hitan2, "HITAN", 2, 7,
    |r| response!(r)
        && (r.ben.is_none() || r.process == 2);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<Secret<String>>, 999;
    /// Challenge expiry in bank-local time.
    4 expires: Option<DateTime>, 0;
    /// Designated TAN list.
    5 list_number: Option<Secret<String>>, 20;
    /// Bank confirmation code.
    6 ben: Option<Secret<String>>, 99;
}

layout! {
    Hitan3, "HITAN", 3, 8,
    |r| response!(r)
        && (r.ben.is_none() || r.process == 2);
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<Secret<String>>, 999;
    /// Challenge expiry in bank-local time.
    4 expires: Option<DateTime>, 0;
    /// Designated TAN list.
    5 list_number: Option<Secret<String>>, 20;
    /// Bank confirmation code.
    6 ben: Option<Secret<String>>, 99;
    /// Designated TAN medium.
    7 medium: Option<Secret<String>>, 32;
}

layout! {
    Hitan4, "HITAN", 4, 9,
    |r| response!(r)
        && (r.ben.is_none() || r.process == 2)
        && (r.hhd_uc.is_none() || r.challenge.is_some());
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<Secret<String>>, 2048;
    /// Opaque challenge for a coupled reader.
    4 hhd_uc: Option<Secret<Vec<u8>>>, MAX_BINARY_LENGTH;
    /// Challenge expiry in bank-local time.
    5 expires: Option<DateTime>, 0;
    /// Designated TAN list.
    6 list_number: Option<Secret<String>>, 20;
    /// Bank confirmation code.
    7 ben: Option<Secret<String>>, 99;
    /// Designated TAN medium.
    8 medium: Option<Secret<String>>, 32;
}

layout! {
    Hitan5, "HITAN", 5, 9,
    |r| response!(r)
        && (r.ben.is_none() || r.process == 2)
        && (r.hhd_uc.is_none() || r.challenge.is_some());
    /// Hash of the authorized order.
    1 order_hash: Option<Secret<Vec<u8>>>, 256;
    /// Reference for the authorized order.
    2 order_reference: Option<Secret<String>>, 35;
    /// Challenge display text.
    3 challenge: Option<Secret<String>>, 2048;
    /// Opaque challenge for a coupled reader.
    4 hhd_uc: Option<Secret<Vec<u8>>>, MAX_BINARY_LENGTH;
    /// Challenge expiry in bank-local time.
    5 expires: Option<DateTime>, 0;
    /// Designated TAN list.
    6 list_number: Option<Secret<String>>, 20;
    /// Bank confirmation code.
    7 ben: Option<Secret<String>>, 99;
    /// Designated TAN medium.
    8 medium: Option<Secret<String>>, 32;
}
