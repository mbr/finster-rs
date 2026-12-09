//! Positional Serde layouts for medium activation and removal orders.

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::order::{Action, Class, Target};
use crate::{
    segments::hk::{Hkmtf3, Hktml2},
    wire::writer::WireText,
};

/// Mirrors the three scalar groups of an activation order.
#[derive(Deserialize, Serialize)]
struct Activation<T> {
    /// Activation-capable medium class.
    class: char,
    /// Registered name of the medium.
    name: T,
    /// Activation code.
    code: T,
}

/// Mirrors the removal order, including both positional identifier slots.
#[derive(Deserialize, Serialize)]
struct Removal<T> {
    /// Target class discriminator.
    class: char,
    /// Identifier used only for a TAN list.
    list: Option<T>,
    /// Identifier used only for a named medium.
    name: Option<T>,
    /// State change to perform.
    action: char,
}

/// Borrows canonical outbound text after checking its wire length.
fn outbound<E: ser::Error>(value: &Secret<String>, max: usize) -> Result<&str, E> {
    let text = value.reveal().trim_matches(' ');
    WireText::an_required(text, max, "mobile text").map_err(E::custom)?;
    Ok(text)
}

/// Checks inbound canonical form before retaining a secret field.
fn inbound<E: de::Error>(text: String, max: usize) -> Result<Secret<String>, E> {
    if text.trim_matches(' ') != text {
        return Err(E::custom("padded mobile text"));
    }
    WireText::an_required(&text, max, "mobile text").map_err(E::custom)?;
    Ok(Secret::new(text))
}

/// Returns the class code of a named medium.
fn class_code(class: Class) -> char {
    match class {
        Class::Mobile => 'M',
        Class::Bilateral => 'B',
    }
}

/// Recognizes classes that identify media by name.
fn named_class<E: de::Error>(code: char) -> Result<Class, E> {
    match code {
        'M' => Ok(Class::Mobile),
        'B' => Ok(Class::Bilateral),
        _ => Err(E::custom("invalid medium class")),
    }
}

impl Serialize for Hkmtf3 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Activation {
            class: class_code(self.class),
            name: outbound::<S::Error>(&self.name, 32)?,
            code: outbound::<S::Error>(&self.code, 64)?,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hkmtf3 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = Activation::<String>::deserialize(deserializer)?;
        Ok(Self {
            class: named_class(fields.class)?,
            name: inbound(fields.name, 32)?,
            code: inbound(fields.code, 64)?,
        })
    }
}

impl Serialize for Hktml2 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (class, list, name) = match &self.target {
            Target::All => ('A', None, None),
            Target::Generator => ('G', None, None),
            Target::Secoder => ('S', None, None),
            Target::List(list) => ('L', Some(outbound::<S::Error>(list, 20)?), None),
            Target::Named(class, name) => (
                class_code(*class),
                None,
                Some(outbound::<S::Error>(name, 32)?),
            ),
        };
        Removal {
            class,
            list,
            name,
            action: match self.action {
                Action::Deactivate => 'D',
                Action::Delete => 'L',
            },
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hktml2 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = Removal::<String>::deserialize(deserializer)?;
        let target = match (fields.class, fields.list, fields.name) {
            ('A', None, None) => Target::All,
            ('G', None, None) => Target::Generator,
            ('S', None, None) => Target::Secoder,
            ('L', Some(list), None) => Target::List(inbound(list, 20)?),
            (class, None, Some(name)) => Target::Named(named_class(class)?, inbound(name, 32)?),
            _ => return Err(de::Error::custom("invalid medium target")),
        };
        let action = match fields.action {
            'D' => Action::Deactivate,
            'L' => Action::Delete,
            _ => return Err(de::Error::custom("invalid medium action")),
        };
        Ok(Self { target, action })
    }
}
