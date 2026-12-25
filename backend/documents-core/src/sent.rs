//! What a request body asks for, when a caller spelled out what it left out:
//! GraphQL hands a route every key of an input, null for one with no value,
//! and an object read back from the box carries the keys of the other kinds
//! as null.

use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A body in which a key that is null counts as left out, at any depth.
/// Not for one where null means something of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), get, take)]
pub struct Sent<T>(T);

impl<T: DeserializeOwned> Sent<T> {
    /// Reads `body` that way.
    ///
    /// # Errors
    /// What is wrong with the body.
    pub fn read(mut body: Value) -> serde_json::Result<T> {
        Sent::<T>::tidy(&mut body);
        serde_json::from_value(body)
    }

    fn tidy(value: &mut Value) {
        match value {
            Value::Object(keys) => {
                keys.retain(|_, kept| !kept.is_null());
                keys.values_mut().for_each(Sent::<T>::tidy);
            }
            Value::Array(items) => items.iter_mut().for_each(Sent::<T>::tidy),
            _ => {}
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Sent<T> {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        let body = Value::deserialize(source)?;
        Sent::<T>::read(body).map(Sent).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests;
