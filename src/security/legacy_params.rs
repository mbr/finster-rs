//! Archived two-step TAN bank parameters (PIN/TAN E.1 and data dictionary).
//! These are method advertisements, not authentication or challenge payloads.

use self::fields::{An, Codec, Flag, Input, Mode, Num, Opt, Output, ZeroOrTwo};
use crate::{
    field::job::JobParameters,
    security::{SecurityError, groups, read_job},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

mod fields;

/// Declares a positional block once for both wire directions.
macro_rules! block {
    ($(#[$doc:meta])* $name:ident { $($(#[$fd:meta])* $f:ident : $t:ty => $c:ty),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Eq, PartialEq)]
        pub struct $name {
            $($(#[$fd])* pub $f: $t),+
        }
        impl Codec for $name {
            type Value = Self;

            fn read(i: &mut Input) -> Result<Self, SecurityError> {
                Ok(Self { $($f: <$c>::read(i)?),+ })
            }

            fn write(v: &Self, o: &mut Output) -> Result<(), WriteError> {
                $(<$c>::write(&v.$f, o)?;)+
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

/// Version-specific method list within the single parameter group.
#[derive(Clone, Eq, PartialEq)]
pub enum Methods {
    /// Includes the retired HITAN bank signature option.
    V1 {
        /// Bank response signature profile.
        signature: u16,
        /// Advertised methods.
        methods: Vec<Method1>,
    },
    /// Second archived schema.
    V2(Vec<Method2>),
    /// Third archived schema.
    V3(Vec<Method3>),
    /// Fourth archived schema.
    V4(Vec<Method4>),
    /// Fifth archived schema.
    V5(Vec<Method5>),
}
/// A decoded archive parameter segment.
#[derive(Clone, Eq, PartialEq)]
pub enum LegacyParams {
    /// Two-step TAN method parameters.
    Hitans {
        /// Shared business parameter limits.
        header: JobParameters,
        /// Bank-wide method options.
        options: Options,
        /// Version-specific parameters.
        methods: Methods,
    },
}

impl Methods {
    /// Checks the process-1 hash and synchronous submission requirements.
    fn validate_process(&self, options: &Options) -> Result<(), SecurityError> {
        let valid = |id: &Identification, synchronous: bool| {
            id.process != 1 || (options.order_hash != 0 && synchronous)
        };
        let ok = match self {
            Self::V1 { methods, .. } => methods
                .iter()
                .all(|m| valid(&m.id, !m.deferred) && (!m.deferred || m.lists.multiple_tans)),
            Self::V2(ms) => ms.iter().all(|m| valid(&m.id, m.policy.dialog == 4)),
            Self::V3(ms) => ms
                .iter()
                .all(|m| valid(&m.base.id, m.base.policy.dialog == 4)),
            Self::V4(ms) => ms.iter().all(|m| valid(&m.id, m.policy.dialog == 4)),
            Self::V5(ms) => ms.iter().all(|m| valid(&m.id, m.policy.dialog == 4)),
        };
        if ok {
            Ok(())
        } else {
            Err(SecurityError::Field("TAN process options"))
        }
    }
}

/// Reads consecutive nested method records without allocating from wire counts.
fn methods<C: Codec>(i: &mut Input, len: usize) -> Result<Vec<C::Value>, SecurityError> {
    let mut list = Vec::new();
    while i.index < len {
        if list.len() == 98 {
            return Err(SecurityError::Field("method count"));
        }
        list.push(C::read(i)?);
    }
    if list.is_empty() {
        return Err(SecurityError::Field("method count"));
    }
    Ok(list)
}
/// Decodes the archived HITANS segment versions, not their order or response.
pub fn decode(s: &ParsedSegment) -> Result<LegacyParams, SecurityError> {
    if s.seg_type() != "HITANS" || !(1..=5).contains(&s.version()) {
        return Err(SecurityError::Unsupported);
    }
    if s.reference().is_none() {
        return Err(SecurityError::Field("segment reference"));
    }
    groups(s, 4, 4)?;
    let header = read_job(s)?;
    let len = s
        .deg(3)
        .ok_or(SecurityError::Field("method parameters"))?
        .0
        .len();
    let mut i = Input {
        segment: s,
        index: 0,
    };
    let options = Options::read(&mut i)?;
    let methods = match s.version() {
        1 => Methods::V1 {
            signature: ZeroOrTwo::read(&mut i)?,
            methods: methods::<Method1>(&mut i, len)?,
        },
        2 => Methods::V2(methods::<Method2>(&mut i, len)?),
        3 => Methods::V3(methods::<Method3>(&mut i, len)?),
        4 => Methods::V4(methods::<Method4>(&mut i, len)?),
        5 => Methods::V5(methods::<Method5>(&mut i, len)?),
        _ => return Err(SecurityError::Unsupported),
    };
    methods.validate_process(&options)?;
    Ok(LegacyParams::Hitans {
        header,
        options,
        methods,
    })
}
/// Writes a bounded list of method records into the same group.
fn write_list<C: Codec>(list: &[C::Value], out: &mut Output) -> Result<(), WriteError> {
    if !(1..=98).contains(&list.len()) {
        return Err(WriteError::InvalidField("method count"));
    }
    for value in list {
        C::write(value, out)?;
    }
    Ok(())
}
impl LegacyParams {
    /// Writes a bank parameter segment referencing the `HKVVB` request.
    pub fn write(
        &self,
        w: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), SecurityError> {
        let Self::Hitans {
            header,
            options,
            methods,
        } = self;
        let reference = reference.ok_or(SecurityError::Field("segment reference"))?;
        methods.validate_process(options)?;
        let version = match methods {
            Methods::V1 { .. } => 1,
            Methods::V2(_) => 2,
            Methods::V3(_) => 3,
            Methods::V4(_) => 4,
            Methods::V5(_) => 5,
        };
        w.append_with_reference("HITANS", number, version, Some(reference), |s| {
            header.write(s);
            let mut out = Output {
                group: &mut s.deg(),
                empty: 0,
            };
            Options::write(options, &mut out)?;
            match methods {
                Methods::V1 { signature, methods } => {
                    ZeroOrTwo::write(signature, &mut out)?;
                    write_list::<Method1>(methods, &mut out)
                }
                Methods::V2(m) => write_list::<Method2>(m, &mut out),
                Methods::V3(m) => write_list::<Method3>(m, &mut out),
                Methods::V4(m) => write_list::<Method4>(m, &mut out),
                Methods::V5(m) => write_list::<Method5>(m, &mut out),
            }
        })?;
        Ok(())
    }
}
