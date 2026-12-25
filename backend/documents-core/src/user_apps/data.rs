//! What one app keeps, and what a write does to it.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::{DataOp, Invalid, Limit, Name};

/// What one app keeps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct AppData {
    /// Collections by name; every object has a string `id`.
    #[serde(default)]
    collections: BTreeMap<String, Vec<Map<String, Value>>>,
    /// Values by name.
    #[serde(default)]
    stored: BTreeMap<String, Value>,
    #[serde(default = "AppData::first_id", rename = "nextId")]
    next_id: u64,
}

impl Default for AppData {
    fn default() -> Self {
        AppData {
            collections: BTreeMap::new(),
            stored: BTreeMap::new(),
            next_id: AppData::first_id(),
        }
    }
}

impl AppData {
    fn first_id() -> u64 {
        1
    }

    /// One write, at `now` in seconds since the epoch. Answers with what
    /// changed: the object added or updated, or the collection or value as
    /// it now is. After a refusal the data may be half changed: drop it.
    /// # Errors
    /// With the sentence that says why the write is refused.
    pub fn apply(&mut self, op: &DataOp, now: u64) -> Result<Value, Invalid> {
        let answer = match op {
            DataOp::Add { collection, value } => self.add(collection, value, now)?,
            DataOp::Update {
                collection,
                id,
                value,
            } => self.update(collection, id, value)?,
            DataOp::Remove { collection, id } => self.remove(collection, id),
            DataOp::Replace { collection, items } => self.replace(collection, items)?,
            DataOp::Set { key, value } => self.set(key, value)?,
        };
        let most = Limit::DataBytes.size();
        if AppData::size(self) > most {
            return Err(Invalid::new(format!(
                "the app keeps at most {} MiB; delete something first",
                most / (1024 * 1024)
            )));
        }
        Ok(answer)
    }

    fn add(
        &mut self,
        collection: &str,
        value: &Map<String, Value>,
        now: u64,
    ) -> Result<Value, Invalid> {
        self.check_collection(collection)?;
        AppData::check_item(value)?;
        let mut item = value.clone();
        item.insert("id".into(), Value::String(self.new_id()));
        item.insert("createdAt".into(), json!(now * 1000));
        self.collections
            .entry(collection.to_string())
            .or_default()
            .push(item.clone());
        Ok(json!({ "item": item }))
    }

    fn update(
        &mut self,
        collection: &str,
        id: &str,
        value: &Map<String, Value>,
    ) -> Result<Value, Invalid> {
        AppData::check_item(value)?;
        let item = self
            .collections
            .get_mut(collection)
            .and_then(|items| items.iter_mut().find(|item| AppData::is(item, id)))
            .ok_or_else(|| Invalid::new("there is no such entry; it may have been deleted"))?;
        for (key, field) in value {
            if key != "id" {
                item.insert(key.clone(), field.clone());
            }
        }
        AppData::check_item(item)?;
        Ok(json!({ "item": item }))
    }

    fn remove(&mut self, collection: &str, id: &str) -> Value {
        let removed = self.collections.get_mut(collection).is_some_and(|items| {
            let before = items.len();
            items.retain(|item| !AppData::is(item, id));
            items.len() != before
        });
        json!({ "removed": removed })
    }

    fn replace(
        &mut self,
        collection: &str,
        items: &[Map<String, Value>],
    ) -> Result<Value, Invalid> {
        self.check_collection(collection)?;
        let mut kept = Vec::with_capacity(items.len());
        for item in items {
            AppData::check_item(item)?;
            let mut item = item.clone();
            let has_id = item
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| !id.is_empty());
            if !has_id {
                item.insert("id".into(), Value::String(self.new_id()));
            }
            kept.push(item);
        }
        self.collections
            .insert(collection.to_string(), kept.clone());
        Ok(json!({ "items": kept }))
    }

    fn set(&mut self, key: &str, value: &Value) -> Result<Value, Invalid> {
        AppData::check_key(key, self.stored.len(), self.stored.contains_key(key))?;
        AppData::check_item(value)?;
        self.stored.insert(key.to_string(), value.clone());
        Ok(json!({ "value": value }))
    }

    fn is(item: &Map<String, Value>, id: &str) -> bool {
        item.get("id").and_then(Value::as_str) == Some(id)
    }

    fn new_id(&mut self) -> String {
        let id = format!("i{}", self.next_id);
        self.next_id += 1;
        id
    }

    fn size(value: &impl Serialize) -> usize {
        serde_json::to_vec(value).map_or(usize::MAX, |json| json.len())
    }

    fn check_item(value: &impl Serialize) -> Result<(), Invalid> {
        let most = Limit::ItemBytes.size();
        if AppData::size(value) > most {
            return Err(Invalid::new(format!(
                "one entry may be at most {} KiB",
                most / 1024
            )));
        }
        Ok(())
    }

    fn check_collection(&self, name: &str) -> Result<(), Invalid> {
        let exists = self.collections.contains_key(name);
        AppData::check_key(name, self.collections.len(), exists)
    }

    fn check_key(name: &str, names: usize, exists: bool) -> Result<(), Invalid> {
        if !Name::new(name).is_key() {
            return Err(Invalid::new(
                "a collection or value name is letters, digits, - and _, at most 40",
            ));
        }
        let most = Limit::Names.size();
        if !exists && names >= most {
            return Err(Invalid::new(format!(
                "an app keeps at most {most} collections and {most} values"
            )));
        }
        Ok(())
    }
}
