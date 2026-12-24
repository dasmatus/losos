//! A service the edge starts to know after a box connected: the box named
//! it in its hello, so its live link takes it, with no new connection.

use super::{Claim, Hello, Link, Service, Services, SERVER_RELOAD};

impl Service {
    /// Whether `claim` carries this service's token.
    pub(super) fn is_proven_by(&self, claim: &Claim) -> bool {
        subtle::ConstantTimeEq::ct_eq(self.token.as_bytes(), claim.token.as_bytes()).into()
    }
}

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
        let Self(_, link, _) = self;
        let watch = async {
            loop {
                tokio::time::sleep(SERVER_RELOAD).await;
                let late = self.take_unheld();
                if !late.is_empty() {
                    let peer = link.peer();
                    tracing::info!("tunnel: {peer} also holds {}", late.join(", "));
                }
            }
        };
        tokio::select! {
            () = link.closed() => {}
            () = watch => {}
        }
    }

    /// Take the services the hello proves that nobody holds. The token is
    /// checked and the service taken under one lock, so a token replaced
    /// meanwhile takes nothing.
    fn take_unheld(&self) -> Vec<String> {
        let Self(services, link, hello) = self;
        let mut map = services.lock().expect("services");
        let mut late = Vec::new();
        for claim in &hello.services {
            let known = map.get_mut(&claim.name);
            let Some(service) = known.filter(|s| s.is_proven_by(claim)) else {
                continue;
            };
            if service.holder.borrow().is_none() {
                service.holder.send_replace(Some((*link).clone()));
                late.push(claim.name.clone());
            }
        }
        late
    }
}
