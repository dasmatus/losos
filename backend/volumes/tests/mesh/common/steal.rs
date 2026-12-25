//! Taking a volume over from the box that writes it.

use super::Mesh;
use losos_volumes::message::Holder;
use losos_volumes::message::Reply;
use losos_volumes::message::Request;
use std::time::Duration;

impl Mesh {
    /// Have the copy on `name` promise itself to `thief`, as an opening
    /// that got no majority leaves it.
    pub(crate) fn steal(&self, name: &str, thief: &str) {
        std::thread::sleep(Duration::from_millis(400));
        let volume = Holder::build()
            .name(self.record.name().clone())
            .id(self.record.id().clone())
            .writer(thief.into())
            .epoch(2)
            .done();
        let promise = Request::Promise { volume, over: 1 };
        let answer = self
            .host(name)
            .shelf
            .answer(thief, promise.into())
            .into_head();
        assert!(matches!(answer, Reply::Done { .. }), "{answer:?}");
    }
}
