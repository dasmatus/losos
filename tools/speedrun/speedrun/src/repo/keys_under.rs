//! Prefix lookups in a sorted map.

use std::collections::BTreeMap;

/// Whether a sorted map holds any key starting with `prefix`.
pub(crate) trait KeysUnder {
    fn has_key_under(&self, prefix: &str) -> bool;
}

impl<V> KeysUnder for BTreeMap<String, V> {
    fn has_key_under(&self, prefix: &str) -> bool {
        use std::ops::Bound;
        self.range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
            .next()
            .is_some_and(|(k, _)| k.starts_with(prefix))
    }
}
