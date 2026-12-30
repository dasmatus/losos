//! Who a request comes from: a person, a program or the spare key.

use crate::http::house::Here;
use crate::http::Api;
use actix_web::HttpRequest;
use losos_admission_core::identity::{Known, Presented};
use losos_admission_core::principal::Principal;
use losos_admission_core::remote::Remote;
use losos_admission_core::secret::Secret;

/// Who a request comes from: a person, a program or the spare key.
pub(in crate::http) struct Identity;

/// A request, to [`losos_admission_core`].
struct Arrived<'a>(&'a HttpRequest);

impl Presented for Arrived<'_> {
    fn header(&self, name: &str) -> Option<&str> {
        let value = self.0.headers().get(name)?.to_str().ok()?.trim();
        (!value.is_empty()).then_some(value)
    }

    fn is_loopback(&self) -> bool {
        self.0
            .peer_addr()
            .is_some_and(|peer| peer.ip().is_loopback())
    }
}

impl Identity {
    /// Who made the request, if anyone this daemon knows.
    pub(in crate::http) fn identify(api: &Api, req: &HttpRequest) -> Option<Principal> {
        losos_admission_core::identity::Identity::of(&Arrived(req), &Here::new(api))
    }

    /// The token of an `Authorization: Bearer` header.
    pub(in crate::http) fn bearer(req: &HttpRequest) -> Option<&str> {
        let header = req.headers().get(actix_web::http::header::AUTHORIZATION)?;
        Secret::bearer(header.to_str().ok()?)
    }

    /// Whether the request carries the admin token.
    pub(in crate::http) fn authorized(api: &Api, req: &HttpRequest) -> bool {
        Self::bearer(req).is_some_and(|presented| Here::new(api).is_admin_token(presented))
    }

    /// The address to attribute a request to.
    pub(in crate::http) fn remote_addr(req: &HttpRequest) -> String {
        let real_ip = req.headers().get("x-real-ip");
        Remote::of(
            req.peer_addr().map(|peer| peer.ip()),
            real_ip.and_then(|value| value.to_str().ok()),
        )
    }
}
