//! A service the edge starts to know after a box connected: the box named
//! it in its hello, so its live link takes it, with no new connection.

use super::{take, verify, Hello, Link, Services, SERVER_RELOAD};

/// One live link and what its box said it serves.
pub(super) struct Held<'a>(
    pub(super) &'a Services,
    pub(super) &'a Link,
    pub(super) &'a Hello,
);

impl Held<'_> {
    /// Until the link closes, hand it every service of its hello that the
    /// edge has come to know since and that no other link holds.
    pub(super) async fn until_closed(&self) {
        let Self(services, link, _) = self;
        let watch = async {
            loop {
                tokio::time::sleep(SERVER_RELOAD).await;
                let late = self.unheld();
                if !late.is_empty() {
                    let peer = link.peer();
                    tracing::info!("tunnel: {peer} also holds {}", late.join(", "));
                    take(services, link, &late);
                }
            }
        };
        tokio::select! {
            () = link.closed() => {}
            () = watch => {}
        }
    }

    /// The services the hello proves that nobody holds.
    fn unheld(&self) -> Vec<String> {
        let Self(services, _, hello) = self;
        let mut proven = verify(services, hello).accepted;
        let map = services.lock().expect("services");
        proven.retain(|name| map.get(name).is_some_and(|s| s.holder.borrow().is_none()));
        proven
    }
}
