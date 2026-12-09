//! Maps TAN usage request date bounds to separate optional scalar groups.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::{Hktaz2, date, format_date};

impl Serialize for Hktaz2 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let from = format_date(self.from).map_err(ser::Error::custom)?;
        let until = format_date(self.until).map_err(ser::Error::custom)?;
        (from, until).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hktaz2 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (from, until): (Option<String>, Option<String>) =
            Deserialize::deserialize(deserializer)?;
        Ok(Self {
            from: date(from.as_deref()).map_err(de::Error::custom)?,
            until: date(until.as_deref()).map_err(de::Error::custom)?,
        })
    }
}
