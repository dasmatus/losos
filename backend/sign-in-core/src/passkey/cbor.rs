//! Reading the CBOR an authenticator answers with (RFC 8949): the subset
//! CTAP2 writes, definite lengths only, nested at most 16 deep, and no
//! length trusted past the bytes that are there. Then the entries of its
//! maps by number or by name.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

/// A decoded value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Integer(i128),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Value>),
    Map(Vec<(Value, Value)>),
    Tagged(u64, Box<Value>),
    /// `false`, `true`, `null` and the other simple values, by number.
    Simple(u64),
    /// A float, kept only as having been there.
    Float,
}

/// A key in a CBOR map: COSE keys are numbers, attestation keys are text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field<'a> {
    Number(i64),
    Text(&'a str),
}

/// The deepest nesting read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Limit {
    Depth,
}

impl Limit {
    fn value(self) -> usize {
        match self {
            Self::Depth => 16,
        }
    }
}

/// A cursor over the bytes.
struct Reader<'b> {
    bytes: &'b [u8],
    at: usize,
}

impl<'b> Reader<'b> {
    fn take(&mut self, count: usize) -> Option<&'b [u8]> {
        let end = self.at.checked_add(count)?;
        let slice = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    /// The argument after an initial byte's low five bits `info`.
    fn argument(&mut self, info: u8) -> Option<u64> {
        let size = match info {
            0..=23 => return Some(u64::from(info)),
            24 => 1,
            25 => 2,
            26 => 4,
            27 => 8,
            _ => return None,
        };
        let raw = self.take(size)?;
        Some(
            raw.iter()
                .fold(0_u64, |sum, byte| (sum << 8) | u64::from(*byte)),
        )
    }

    /// A count of items, each at least one byte, so none can claim more.
    fn count(&mut self, info: u8) -> Option<usize> {
        let count = usize::try_from(self.argument(info)?).ok()?;
        (count <= self.left()).then_some(count)
    }

    /// The bytes of a byte or text string.
    fn string(&mut self, info: u8) -> Option<&'b [u8]> {
        let count = self.count(info)?;
        self.take(count)
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > Limit::Depth.value() {
            return None;
        }
        let initial = *self.take(1)?.first()?;
        let (major, info) = (initial >> 5, initial & 0x1f);
        Some(match major {
            0 => Value::Integer(i128::from(self.argument(info)?)),
            1 => Value::Integer(-1 - i128::from(self.argument(info)?)),
            2 => Value::Bytes(self.string(info)?.to_vec()),
            3 => Value::Text(String::from_utf8(self.string(info)?.to_vec()).ok()?),
            4 => {
                let count = self.count(info)?;
                let items: Option<Vec<Value>> = (0..count).map(|_| self.value(depth + 1)).collect();
                Value::Array(items?)
            }
            5 => {
                let count = self.count(info)?;
                let mut entries = Vec::with_capacity(count);
                for _ in 0..count {
                    entries.push((self.value(depth + 1)?, self.value(depth + 1)?));
                }
                Value::Map(entries)
            }
            6 => Value::Tagged(self.argument(info)?, Box::new(self.value(depth + 1)?)),
            _ => match info {
                25..=27 => {
                    self.argument(info)?;
                    Value::Float
                }
                _ => Value::Simple(self.argument(info)?),
            },
        })
    }
}

/// Helpers over [`Value`].
pub struct Cbor;

impl Cbor {
    /// The first value in `bytes` and how many bytes it took.
    #[must_use]
    pub fn first(bytes: &[u8]) -> Option<(Value, usize)> {
        let mut reader = Reader { bytes, at: 0 };
        let value = reader.value(0)?;
        Some((value, reader.at))
    }

    /// The whole of `bytes` as one value, nothing left over.
    #[must_use]
    pub fn whole(bytes: &[u8]) -> Option<Value> {
        let (value, used) = Self::first(bytes)?;
        (used == bytes.len()).then_some(value)
    }

    /// The entry of `map` at `field`.
    #[must_use]
    pub fn get<'v>(map: &'v Value, field: Field<'_>) -> Option<&'v Value> {
        let Value::Map(entries) = map else {
            return None;
        };
        entries.iter().find_map(|(key, value)| {
            let hit = match (key, field) {
                (Value::Integer(number), Field::Number(want)) => *number == i128::from(want),
                (Value::Text(text), Field::Text(want)) => text == want,
                _ => false,
            };
            hit.then_some(value)
        })
    }

    /// The bytes at `field` of `map`.
    #[must_use]
    pub fn bytes<'v>(map: &'v Value, field: Field<'_>) -> Option<&'v [u8]> {
        match Self::get(map, field)? {
            Value::Bytes(bytes) => Some(bytes),
            _ => None,
        }
    }

    /// The number at `field` of `map`.
    #[must_use]
    pub fn number(map: &Value, field: Field<'_>) -> Option<i64> {
        match Self::get(map, field)? {
            Value::Integer(number) => i64::try_from(*number).ok(),
            _ => None,
        }
    }
}
