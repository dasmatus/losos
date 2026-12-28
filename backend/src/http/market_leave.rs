//! What ends when schizo mode takes the box off the market.

use super::Api;
use actix_web::web;

impl Api {
    /// Call off an image on its way to the edge, and close the box's open
    /// listings there in the background: schizo mode sells nothing, and a
    /// listing left open would.
    pub(super) fn leave_market(api: &web::Data<Api>) {
        api.image_copies.call_off();
        let api = api.clone();
        std::thread::spawn(move || {
            let closed = api
                .backend
                .serialized(|losos| Ok::<_, anyhow::Error>(crate::erase::close_listings(losos)));
            match closed {
                Ok((count, true)) => {
                    tracing::info!(closed = count, "schizo mode closed the box's listings");
                }
                Ok((count, false)) => {
                    tracing::warn!(closed = count, "schizo mode could not close every listing");
                }
                Err(error) => {
                    tracing::warn!(%error, "schizo mode could not close the listings");
                }
            }
        });
    }
}
