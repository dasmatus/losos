//! Tokens that ran out.

use super::handler;
use crate::common::{mock, owner, Client};
use losos::keychain::MemoryKeychain;
use losos::vault::Vault;
use std::sync::Arc;

#[test]
fn an_expired_access_token_is_refreshed_and_a_dead_refresh_ends_the_sign_in() {
    let me = owner();
    let host = mock(false, me.key().armored_public(), handler());
    let keychain = Arc::new(MemoryKeychain::new());
    let client = Client::with(keychain.clone());
    assert_eq!(client.run(&["login", host.url()], "").code(), 0);

    let vault = Vault::new(keychain.clone());
    let mut record = vault.get_host(host.url()).unwrap().unwrap();
    let first = record.access_token().clone().unwrap();
    record.set_expires_at(Some(0));
    vault.put_host(&record).unwrap();
    host.login().lock().unwrap().expire();

    let r = client.run(&["call", "GET", "/api/state"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    let login = host.login().lock().unwrap();
    assert_eq!(login.refreshes(), 1);
    assert_ne!(login.access().last().unwrap(), &first);
    let renewed = login.access().last().unwrap().clone();
    drop(login);
    assert_eq!(
        Vault::new(keychain.clone())
            .get_host(host.url())
            .unwrap()
            .unwrap()
            .access_token()
            .as_deref(),
        Some(renewed.as_str())
    );

    let mut record = Vault::new(keychain.clone())
        .get_host(host.url())
        .unwrap()
        .unwrap();
    record.set_expires_at(Some(0));
    Vault::new(keychain).put_host(&record).unwrap();
    host.login().lock().unwrap().set_refresh(None);
    host.login().lock().unwrap().expire();
    let r = client.run(&["call", "GET", "/api/state"], "");
    assert_eq!(r.code(), 1, "{}", *r.out());
    assert!(
        r.err().contains("losos login"),
        "a dead refresh asks for a new sign-in: {}",
        r.err()
    );
}
