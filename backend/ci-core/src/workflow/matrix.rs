//! `strategy.matrix`.

use crate::expr::Loose;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde_json::{Map, Value};

/// The combinations of a job's matrix.
pub struct Matrix {
    /// The lists' names, without `include` and `exclude`.
    keys: Vec<String>,
    combos: Vec<Map<String, Value>>,
}

impl Matrix {
    /// GitHub's matrix: the product of the lists, less `exclude`, plus
    /// `include`.
    ///
    /// # Errors
    /// What is wrong with the matrix, or how many combinations it may have.
    pub fn expand(matrix: &Value) -> Result<Vec<Map<String, Value>>, String> {
        let Some(map) = matrix.as_object() else {
            return if matrix.is_null() {
                Ok(vec![Map::new()])
            } else {
                Err("strategy.matrix is a mapping".into())
            };
        };
        let mut found = Self::product(map)?;
        if let Some(Value::Array(excluded)) = map.get("exclude") {
            found.exclude(excluded);
        }
        if let Some(Value::Array(included)) = map.get("include") {
            found.include(included);
        }
        if found.combos.is_empty() {
            return Err("the matrix has no combinations".into());
        }
        if found.combos.len() > 256 {
            return Err("a matrix has at most 256 combinations".into());
        }
        Ok(found.combos)
    }

    fn product(map: &Map<String, Value>) -> Result<Matrix, String> {
        let mut combos: Vec<Map<String, Value>> = vec![Map::new()];
        let mut keys = Vec::new();
        for (key, list) in map {
            if key == "include" || key == "exclude" {
                continue;
            }
            let Value::Array(values) = list else {
                return Err(format!("matrix.{key} is a list"));
            };
            keys.push(key.clone());
            let mut next = Vec::new();
            for combo in &combos {
                for value in values {
                    let mut combo = combo.clone();
                    combo.insert(key.clone(), value.clone());
                    next.push(combo);
                }
            }
            combos = next;
        }
        if keys.is_empty() {
            combos.clear();
        }
        Ok(Matrix { keys, combos })
    }

    /// Whether a combination has `value` under `key`, alike as texts.
    fn has(combo: &Map<String, Value>, key: &str, value: &Value) -> bool {
        combo
            .get(key)
            .is_some_and(|own| own == value || Loose::to_text(own) == Loose::to_text(value))
    }

    fn exclude(&mut self, excluded: &[Value]) {
        for entry in excluded.iter().filter_map(Value::as_object) {
            self.combos.retain(|combo| {
                !entry
                    .iter()
                    .all(|(key, value)| Self::has(combo, key, value))
            });
        }
    }

    /// Each entry adds its new keys to the combinations it fits, and is one
    /// of its own when it fits none.
    fn include(&mut self, included: &[Value]) {
        let base = self.combos.len();
        let keys = &self.keys;
        for entry in included.iter().filter_map(Value::as_object) {
            let mut added = false;
            for combo in self.combos.iter_mut().take(base) {
                let fits = entry
                    .iter()
                    .filter(|(key, _)| keys.contains(key))
                    .all(|(key, value)| Self::has(combo, key, value));
                if fits {
                    for (key, value) in entry.iter().filter(|(key, _)| !keys.contains(key)) {
                        combo.insert(key.clone(), value.clone());
                    }
                    added = true;
                }
            }
            if !added {
                self.combos.push(entry.clone());
            }
        }
    }
}
