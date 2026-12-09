//! Archived two-step TAN bank parameters (PIN/TAN E.1 and data dictionary).
//! These are method advertisements, not authentication or challenge payloads.

pub(crate) mod positional;

use self::positional::{An, Elements, Flag, Mode, Num, Opt, Slots, ZeroOrTwo};
use crate::{serde::value::Element, wire::writer::WriteError};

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
pub(crate) fn valid(id: &Identification, options: &Options, synchronous: bool) -> bool {
    id.process != 1 || (options.order_hash != 0 && synchronous)
}
