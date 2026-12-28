use super::{ap, store, Actor, Forum};

// ── Deliveries ────────────────────────────────────────────────────────────

/// Sends queued activities to followers' inboxes.
pub struct Deliverer;

impl Deliverer {
    /// One pass over the deliveries whose time has come: each is signed with
    /// its author's key and posted, or tried again later.
    /// # Errors
    /// When the work it names fails; the error says why.
    pub fn deliver(f: &Forum) -> store::Result<usize> {
        let Some(origin) = f.federating() else {
            return Ok(0);
        };
        let due = f.store.due(20)?;
        let n = due.len();
        for d in due {
            let private = match f
                .store
                .keys(d.author(), || ap::Keys::make(&mut rand::rng()))
            {
                Ok((_, private)) => private,
                // Only a post whose author is gone has nobody to sign it.
                Err(store::Error::NotFound) => {
                    f.store.delivered(d.id())?;
                    continue;
                }
                Err(e) => return Err(e),
            };
            let actor = Actor::new(&origin, d.author());
            let sent = ap::Signatures::sign_post(
                &private,
                &actor.key_id(),
                d.inbox(),
                d.body().as_bytes(),
                store::Text::now(),
                &mut rand::rng(),
            )
            .and_then(|headers| f.net.post(d.inbox(), &headers, d.body().as_bytes()));
            match sent {
                Ok(()) => f.store.delivered(d.id())?,
                Err(e) => {
                    tracing::info!(inbox = %d.inbox(), error = %e, "delivery failed, trying again later");
                    f.store.retry(d.id(), d.attempts())?;
                }
            }
        }
        Ok(n)
    }
}
