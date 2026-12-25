//! Closing a document nobody is in.

use super::{Doc, Hub};
use std::sync::Arc;

impl Hub {
    /// Take `doc` out of the open documents if nobody is in it. Another
    /// document opened under the same name since is left alone.
    pub(super) fn close_if_empty(&self, doc: &Arc<Doc>) -> bool {
        let mut docs = self.docs();
        if doc.room.peers() > 0 {
            return false;
        }
        if docs
            .get(&doc.key)
            .is_some_and(|open| Arc::ptr_eq(open, doc))
        {
            docs.remove(&doc.key);
        }
        true
    }
}
