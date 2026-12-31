//! What a PC gets: the script it boots with, and then the settings its
//! installer asks for.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use losos_gateway_core::installs::{Handed, Mac, Script, Seen};

use super::{plain, unix_now, Action, Installs};

impl Installs {
    /// Note that the PC asked, and say what it does next.
    pub(super) async fn script(
        &self,
        mac: &Mac,
        model: &str,
        host: &str,
    ) -> Result<String, Response> {
        let now = unix_now();
        let mut pcs = self.pcs.lock().await;
        if !pcs.open() {
            return Ok(Script::Disk.to_string());
        }
        if pcs.ask(mac, Seen::read(model), now) {
            self.write(&pcs).await?;
            self.changed.notify_one();
            tracing::info!(target: Action::Serve.target(), "the new PC {mac} asks to boot");
        }
        let offers = self.offers();
        let Some(from) = pcs.source(mac, &offers, now) else {
            return Ok(pcs.answer(mac, &offers, (None, ""), now).to_string());
        };
        let token = self.leases().make(mac, from, now).map_err(|_| {
            plain(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the system random source failed",
            )
        })?;
        let lease = format!("http://{host}/netboot/lease/{token}");
        let answer = pcs.answer(mac, &offers, (Some(from), &lease), now);
        Ok(answer.to_string())
    }

    /// The settings for the installer that holds `token`, 202 while an admin
    /// has to accept the PC first, or 403 when it is to start its own disk.
    pub(super) async fn hand_over(&self, token: &str, used: bool) -> Result<Response, Response> {
        let now = unix_now();
        let gone = || plain(StatusCode::NOT_FOUND, "this address is out of date");
        let lease = self.leases().find(token, now).ok_or_else(gone)?;
        let (mac, from) = (lease.mac(), lease.from());
        let settings = {
            let offers = self.offers();
            let (_, offer) = offers.ready(from, now).ok_or_else(gone)?;
            offer.lease().clone()
        };
        if !lease.took() {
            match self
                .change(|pcs| Ok(pcs.hand_over(mac, used, from)))
                .await?
            {
                Handed::Settings => {}
                Handed::Wait => {
                    return Ok(plain(
                        StatusCode::ACCEPTED,
                        "this PC's disks hold data: accept it on the edge's page, under New PCs",
                    ))
                }
                Handed::Refused => {
                    return Err(plain(
                        StatusCode::FORBIDDEN,
                        "this PC starts from its own disk",
                    ))
                }
            }
            self.leases().took(token);
        }
        tracing::info!(target: Action::Serve.target(), "the PC {mac} took the settings of {from}");
        Ok(Json(settings).into_response())
    }
}
