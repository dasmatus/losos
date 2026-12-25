//! The routes against a store in memory: who may call them, what a seal
//! must look like, and one seal per passkey.

use crate::book::{Book, Limit, Store};
use crate::Keys;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use core::hash::BuildHasher;
use losos_plugin::{Caller, Person, Principal, Request};
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
struct Memory {
    books: BTreeMap<String, Book>,
}

impl Store for Memory {
    fn load(&mut self, name: &str) -> anyhow::Result<Book> {
        Ok(self.books.get(name).cloned().unwrap_or_default())
    }

    fn save(&mut self, name: &str, book: &Book) -> anyhow::Result<()> {
        self.books.insert(name.to_string(), book.clone());
        Ok(())
    }

    fn remove(&mut self, name: &str) -> anyhow::Result<bool> {
        Ok(self.books.remove(name).is_some())
    }
}

struct Call;

impl Call {
    fn person(name: &str) -> Principal {
        Principal::Person(Person {
            name: name.into(),
            display_name: name.into(),
            groups: vec!["losos-admins".into()],
            admin: true,
        })
    }

    fn make(principal: Principal, method: &str, body: &Value) -> Request {
        Request {
            method: method.into(),
            path: "/api/chat/keys".into(),
            route: "/api/chat/keys".into(),
            params: Vec::new(),
            query: String::new(),
            headers: Vec::new(),
            body: if body.is_null() {
                Vec::new()
            } else {
                serde_json::to_vec(body).unwrap()
            },
            caller: Caller {
                principal,
                remote: "192.168.1.20".into(),
                section: "signed-in".into(),
            },
        }
    }

    fn run(store: &mut Memory, principal: Principal, method: &str, body: &Value) -> (u16, Value) {
        let out = Keys::answer(store, &Call::make(principal, method, body));
        (
            out.status,
            serde_json::from_slice(&out.body).unwrap_or(Value::Null),
        )
    }

    fn seal(host: &str) -> Value {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let seed = RandomState::new().hash_one((host, now));
        let iv = format!("{seed:016x}");
        json!({
            "version": 1,
            "rpId": host,
            "credentialId": format!("Y3JlZGVudGlhbC1pZC0x{host}").replace('.', "-"),
            "salt": "A".repeat(43),
            "iv": iv,
            "ciphertext": "c".repeat(64),
        })
    }
}

#[test]
fn a_person_saves_and_reads_their_own_seal() {
    let mut store = Memory::default();
    let put = json!({ "seal": Call::seal("box.local") });
    let (status, body) = Call::run(&mut store, Call::person("eva"), "PUT", &put);
    assert_eq!(status, 200, "{body}");
    let (_, mine) = Call::run(&mut store, Call::person("eva"), "GET", &Value::Null);
    assert_eq!(mine["seals"][0]["rpId"], "box.local");
    let (_, theirs) = Call::run(&mut store, Call::person("adam"), "GET", &Value::Null);
    assert_eq!(theirs["seals"], json!([]));
}

#[test]
fn nobody_but_a_person_reaches_the_keys() {
    let mut store = Memory::default();
    for who in [
        Principal::Spare,
        Principal::Edge,
        Principal::Anonymous,
        Principal::Host,
    ] {
        let (status, _) = Call::run(&mut store, who, "GET", &Value::Null);
        assert_eq!(status, 403);
    }
    let (status, _) = Call::run(&mut store, Call::person("../root"), "GET", &Value::Null);
    assert_eq!(status, 403);
}

#[test]
fn one_seal_per_passkey_and_fresh_starts_over() {
    let mut store = Memory::default();
    let eva = || Call::person("eva");
    let first = json!({ "seal": Call::seal("box.local"), "fresh": null });
    let second = Call::seal("box.local");
    let second_iv = second["iv"].clone();
    assert_ne!(first["seal"]["iv"], second["iv"]);
    Call::run(&mut store, eva(), "PUT", &first);
    Call::run(&mut store, eva(), "PUT", &json!({ "seal": second }));
    let (_, body) = Call::run(
        &mut store,
        eva(),
        "PUT",
        &json!({ "seal": Call::seal("10.0.0.2") }),
    );
    assert_eq!(body["seals"].as_array().unwrap().len(), 2);
    assert_eq!(body["seals"][0]["iv"], second_iv);
    let fresh = json!({ "seal": Call::seal("box.local"), "fresh": true });
    let (_, body) = Call::run(&mut store, eva(), "PUT", &fresh);
    assert_eq!(body["seals"].as_array().unwrap().len(), 1);
    let (_, gone) = Call::run(&mut store, eva(), "DELETE", &Value::Null);
    assert_eq!(gone, json!({ "deleted": true }));
}

#[test]
fn a_misshapen_seal_is_refused() {
    let mut store = Memory::default();
    let bad = [
        ("version", json!(2)),
        ("rpId", json!("Box.Local")),
        ("salt", json!("short")),
        ("iv", json!("a+b/".repeat(4))),
        ("ciphertext", json!("")),
    ];
    for (field, value) in bad {
        let mut seal = Call::seal("box.local");
        seal[field] = value;
        let (status, body) = Call::run(
            &mut store,
            Call::person("eva"),
            "PUT",
            &json!({ "seal": seal }),
        );
        assert_eq!(status, 400, "{field}: {body}");
    }
    let (status, _) = Call::run(
        &mut store,
        Call::person("eva"),
        "PUT",
        &json!({ "plain": "key" }),
    );
    assert_eq!(status, 400);
}

#[test]
fn a_person_keeps_at_most_sixteen_passkeys() {
    let mut store = Memory::default();
    for n in 0..Limit::Seals.count() {
        let (status, _) = Call::run(
            &mut store,
            Call::person("eva"),
            "PUT",
            &json!({ "seal": Call::seal(&format!("h{n}.local")) }),
        );
        assert_eq!(status, 200);
    }
    let (status, _) = Call::run(
        &mut store,
        Call::person("eva"),
        "PUT",
        &json!({ "seal": Call::seal("one-more.local") }),
    );
    assert_eq!(status, 400);
}
