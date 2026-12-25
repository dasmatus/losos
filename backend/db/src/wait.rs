//! Waiting for one of Turso's futures on the calling thread. They do their
//! own file work when polled, so no runtime is needed, and one may be
//! waited for on a runtime's blocking thread.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::Thread;
use std::time::Duration;

/// Wakes the thread that waits.
pub(crate) struct Wait(Thread);

impl Wake for Wait {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

impl Wait {
    /// Run `work` to its end here.
    pub(crate) fn on<Work: Future>(work: Work) -> Work::Output {
        let waker = Waker::from(Arc::new(Self(std::thread::current())));
        let mut context = Context::from_waker(&waker);
        let mut work = pin!(work);
        loop {
            match work.as_mut().poll(&mut context) {
                Poll::Ready(done) => return done,
                // The engine only waits for another writer, and asks to be
                // polled again at once: that would keep a core busy.
                Poll::Pending => {
                    std::thread::park();
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
        }
    }
}
