//! Archived two-step TAN bank parameters (PIN/TAN E.1 and data dictionary).
//! These are method advertisements, not authentication or challenge payloads.

mod positional;

use ::serde::{Deserialize, Serialize};

use self::positional::{An, Elements, Flag, Mode, Num, Opt, Slots, ZeroOrTwo};
use crate::{
    field::job::JobParameters,
    security::pins::job,
    segments::SegmentPayload,
    serde::value::{Body, Element, Group},
    wire::writer::WriteError,
};

/// Declares a positional block once for both wire directions.
macro_rules! block {
    ($(#[$doc:meta])* $name:ident { $($(#[$fd:meta])* $f:ident : $t:ty => $c:ty),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Eq, PartialEq)]
        pub struct $name {
            $($(#[$fd])* pub $f: $t),+
        }
        impl Elements for $name {
            type Value = Self;

            fn take(slots: &mut Slots) -> Result<Self, WriteError> {
                Ok(Self { $($f: <$c>::take(slots)?),+ })
            }

            fn put(v: &Self, slots: &mut Vec<Element>) -> Result<(), WriteError> {
                $(<$c>::put(&v.$f, slots)?;)+
                Ok(())
            }
        }
    }
}
block! {
    /// Bank-wide options shared by all methods in a segment.
    Options {
        /// Permits one-step authorization.
        one_step: bool => Flag,
        /// Allows multiple TAN-requiring orders in one message.
        multiple_orders: bool => Flag,
        /// Advertised order hash algorithm code.
        order_hash: u16 => Num<0, 2>,
    }
}
block! {
    /// Identifies a method for negotiation.
    Identification {
        /// Bilateral security function code.
        function: u16 => Num<900, 997>,
        /// Two-step process variant.
        process: u16 => Num<1, 2>,
        /// Bank's technical identifier.
        technical_id: String => An<30>,
    }
}
block! {
    /// Describes a standardized TAN procedure.
    Zka {
        /// Standardized procedure name.
        name: Option<String> => Opt<An<32>>,
        /// Procedure version string.
        version: Option<String> => Opt<An<10>>,
    }
}
block! {
    /// Describes the method to the user interface.
    Presentation {
        /// Display name.
        name: String => An<30>,
        /// Maximum input length.
        input_length: u16 => Num<0, 99>,
        /// Numeric or alphanumeric input format code.
        input_format: u16 => Num<1, 2>,
        /// Label for the returned value.
        return_label: String => An<30>,
    }
}
block! {
    /// Describes list and multiple-TAN support.
    Lists {
        /// Supported active list count.
        active: Option<u16> => Opt<Num<0, 9>>,
        /// Allows multiple TANs.
        multiple_tans: bool => Flag,
    }
}
block! {
    /// Describes dialog, list-number and cancellation policies.
    Policy {
        /// Timing and dialog association code.
        dialog: u16 => Num<1, 4>,
        /// Requirement code for a TAN list number.
        list_number: u16 => ZeroOrTwo,
        /// Allows order cancellation.
        cancellation: bool => Flag,
    }
}
block! {
    /// Challenge inputs used by earlier method layouts.
    Challenge {
        /// Requires a challenge class.
        class: bool => Flag,
        /// Requires a challenge amount.
        amount: bool => Flag,
    }
}
block! {
    /// First archived method layout.
    Method1 {
        /// Method identity.
        id: Identification => Identification,
        /// UI parameters.
        display: Presentation => Presentation,
        /// Maximum return length.
        return_length: u16 => Num<1, 256>,
        /// TAN list capabilities.
        lists: Lists => Lists,
        /// Allows deferred TAN submission.
        deferred: bool => Flag,
    }
}
block! {
    /// Method layout introducing cancellation and challenge inputs.
    Method2 {
        /// Method identity.
        id: Identification => Identification,
        /// UI parameters.
        display: Presentation => Presentation,
        /// Maximum return length.
        return_length: u16 => Num<1, 256>,
        /// TAN list capabilities.
        lists: Lists => Lists,
        /// Dialog and order policies.
        policy: Policy => Policy,
        /// Required challenge inputs.
        challenge: Challenge => Challenge,
    }
}
block! {
    /// Method layout introducing TAN media.
    Method3 {
        /// Earlier method options.
        base: Method2 => Method2,
        /// Initialization mode code.
        initialization: u16 => Mode,
        /// Requirement code for the medium name.
        medium_name: u16 => ZeroOrTwo,
        /// Supported active media count.
        active_media: Option<u16> => Opt<Num<0, 9>>,
    }
}
block! {
    /// Method layout introducing standardized procedures and SMS accounts.
    Method4 {
        /// Method identity.
        id: Identification => Identification,
        /// Standardized procedure.
        zka: Zka => Zka,
        /// UI parameters.
        display: Presentation => Presentation,
        /// Maximum return length.
        return_length: u16 => Num<1, 256>,
        /// TAN list capabilities.
        lists: Lists => Lists,
        /// Dialog and order policies.
        policy: Policy => Policy,
        /// Requires an SMS charge account.
        sms_account: bool => Flag,
        /// Required challenge inputs.
        challenge: Challenge => Challenge,
        /// Uses a structured challenge.
        structured: bool => Flag,
        /// Initialization mode code.
        initialization: u16 => Mode,
        /// Requirement code for the medium name.
        medium_name: u16 => Num<0, 2>,
        /// Supported active media count.
        active_media: Option<u16> => Opt<Num<0, 9>>,
    }
}
block! {
    /// Method layout with separate SMS and order account requirement codes.
    Method5 {
        /// Method identity.
        id: Identification => Identification,
        /// Standardized procedure.
        zka: Zka => Zka,
        /// UI parameters.
        display: Presentation => Presentation,
        /// Maximum return length.
        return_length: u16 => Num<1, 2048>,
        /// TAN list capabilities.
        lists: Lists => Lists,
        /// Dialog and order policies.
        policy: Policy => Policy,
        /// SMS charge account requirement code.
        sms_account: u16 => Num<0, 2>,
        /// Order account requirement code.
        order_account: u16 => ZeroOrTwo,
        /// Requires a challenge class.
        challenge_class: bool => Flag,
        /// Uses a structured challenge.
        structured: bool => Flag,
        /// Initialization mode code.
        initialization: u16 => Mode,
        /// Requirement code for the medium name.
        medium_name: u16 => Num<0, 2>,
        /// Supported active media count.
        active_media: Option<u16> => Opt<Num<0, 9>>,
    }
}

/// Checks the process-1 hash and synchronous submission requirements.
fn valid(id: &Identification, options: &Options, synchronous: bool) -> bool {
    id.process != 1 || (options.order_hash != 0 && synchronous)
}

/// Defines a parameter segment with its version-specific method layout.
macro_rules! payload {
    ($name:ident, $version:literal, $method:ident, |$m:ident, $o:ident| $valid:expr $(, $signature:ident)?) => {
        #[doc = concat!("Archived `HITANS` version ", stringify!($version), " parameters.")]
        #[derive(Clone, Deserialize, Eq, PartialEq)]
        #[serde(try_from = "Body")]
        pub struct $name {
            /// Shared business parameter limits.
            pub header: JobParameters,
            /// Bank-wide method options.
            pub options: Options,
            $(/// Bank response signature profile.
            pub $signature: u16,)?
            /// Advertised methods.
            pub methods: Vec<$method>,
        }

        impl $name {
            /// Checks cross-field process constraints for every advertisement.
            fn valid_process(&self) -> bool {
                let $o = &self.options;
                self.methods.iter().all(|$m| $valid)
            }
        }

        impl TryFrom<Body> for $name {
            type Error = WriteError;

            fn try_from(body: Body) -> Result<Self, WriteError> {
                let mut groups = body.0;
                let Group(elements) = groups.pop().ok_or(WriteError::InvalidField("method parameters"))?;
                let header = job::decode(&groups)?;
                let mut slots = elements.into_iter().peekable();
                let options = Options::take(&mut slots)?;
                $(let $signature = ZeroOrTwo::take(&mut slots)?;)?
                let mut methods = Vec::new();
                while slots.peek().is_some() {
                    if methods.len() == 98 {
                        return Err(WriteError::InvalidField("method count"));
                    }
                    methods.push($method::take(&mut slots)?);
                }
                let value = Self { header, options, $($signature,)? methods };
                if value.methods.is_empty() || !value.valid_process() {
                    return Err(WriteError::InvalidField("method parameters"));
                }
                Ok(value)
            }
        }

        impl TryFrom<&$name> for Body {
            type Error = WriteError;

            fn try_from(value: &$name) -> Result<Self, WriteError> {
                if !(1..=98).contains(&value.methods.len()) || !value.valid_process() {
                    return Err(WriteError::InvalidField("method parameters"));
                }
                let mut slots = Vec::new();
                Options::put(&value.options, &mut slots)?;
                $(ZeroOrTwo::put(&value.$signature, &mut slots)?;)?
                for method in &value.methods {
                    $method::put(method, &mut slots)?;
                }
                while matches!(slots.last(), Some(Element::Omitted)) {
                    slots.pop();
                }
                let mut groups = Vec::from(job::encode(value.header));
                groups.push(Group(slots));
                Ok(Body(groups))
            }
        }

        impl Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                Body::try_from(self).map_err(::serde::ser::Error::custom)?.serialize(serializer)
            }
        }

        impl SegmentPayload for $name {
            const TYPE: &'static str = "HITANS";
            const VERSION: u16 = $version;
        }
    };
}

payload!(
    Hitans1,
    1,
    Method1,
    |m, o| valid(&m.id, o, !m.deferred) && (!m.deferred || m.lists.multiple_tans),
    signature
);
payload!(Hitans2, 2, Method2, |m, o| valid(
    &m.id,
    o,
    m.policy.dialog == 4
));
payload!(Hitans3, 3, Method3, |m, o| valid(
    &m.base.id,
    o,
    m.base.policy.dialog == 4
));
payload!(Hitans4, 4, Method4, |m, o| valid(
    &m.id,
    o,
    m.policy.dialog == 4
));
payload!(Hitans5, 5, Method5, |m, o| valid(
    &m.id,
    o,
    m.policy.dialog == 4
));
