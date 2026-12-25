//! What both sign-in suites start from: Eva, with a password made fresh on
//! every run, so no password is written in the source.

use actix_web::web;
use losos_ctl::people::People;
use losos_ctl::setup::validate_password;
use losos_ctl::signon::factor::seal::SealKey;
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;
use losos_ctl::signon::token::Token;

/// A box with one person on it, and the password she signs in with.
#[derive(losos_fields::Fields)]
#[fields(get, take(service))]
pub(crate) struct Eva {
    service: web::Data<Service>,
    password: String,
}

impl Eva {
    /// Eva in `groups`, in a people file under `dir`.
    pub(crate) fn on(dir: &tempfile::TempDir, groups: &[&str]) -> Eva {
        let password = Eva::fresh_password();
        let secret = validate_password(&password).expect("a valid password");
        let people = People::new(dir.path().join("users.yml"), None);
        people
            .add("eva", "Eva Nová", "eva@example.org", &secret, groups)
            .expect("add");
        let key = SealKey::from_material(
            Token::fresh(&losos_ctl::ring_crypto::RingCrypto)
                .expect("random")
                .expose()
                .as_bytes(),
        )
        .expect("a key");
        let service = Service::new(people, Store::memory().expect("store")).with_seal(key);
        Eva {
            service: web::Data::new(service),
            password,
        }
    }

    /// Random URL-safe text, drawn again until it meets the password rules.
    fn fresh_password() -> String {
        loop {
            let token = Token::fresh(&losos_ctl::ring_crypto::RingCrypto).expect("random");
            if validate_password(token.expose()).is_ok() {
                return token.expose().to_owned();
            }
        }
    }
}
