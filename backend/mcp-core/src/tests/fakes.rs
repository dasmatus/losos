//! A box and a registry in memory, which remember what they were asked.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cell::RefCell;

use losos_agents_core::{Grants, Operation};
use serde_json::{json, Value};

use crate::answer::Printed;
use crate::caller::Caller;
use crate::lososd::{HttpCall, Lososd};
use crate::registry::{NewServer, Registry};
use crate::server::Server;

/// A box whose fields answer what they are told to: a field's document is
/// its own name here. A field with no answer is refused with 403.
#[derive(Default, losos_fields::Fields)]
#[fields(get(asked), with(no_token, broken, cut_off))]
pub(super) struct FakeBox {
    no_token: bool,
    /// By document.
    answers: BTreeMap<String, Value>,
    /// Why no curl runs.
    broken: Option<String>,
    /// The code curl ends with instead of an answer.
    cut_off: Option<i32>,
    asked: RefCell<Vec<HttpCall>>,
}

impl FakeBox {
    pub(super) fn answering(answers: &[(&str, Value)]) -> Self {
        Self {
            answers: answers
                .iter()
                .map(|(field, answer)| ((*field).to_string(), answer.clone()))
                .collect(),
            ..Self::default()
        }
    }

    /// The documents asked for, in order.
    pub(super) fn documents(&self) -> Vec<String> {
        let asked = self.asked.borrow();
        asked.iter().map(Self::document).collect()
    }

    fn document(call: &HttpCall) -> String {
        let body: Value = serde_json::from_str(call.body()).unwrap();
        body["query"].as_str().unwrap().to_string()
    }
}

impl Lososd for FakeBox {
    fn has_token(&self) -> bool {
        !self.no_token
    }

    fn operation(&self, name: &str) -> Option<Operation> {
        let (reads, properties) = match name {
            "noSuchField" => return None,
            "search" => (true, json!({ "q": {} })),
            "whoami" | "tagView" | "agentTools" | "boxStatus" => (true, json!({})),
            _ => (false, json!({ "input": {} })),
        };
        let mutation = format!("mutation {name}");
        let document = if reads { name.into() } else { mutation };
        let arguments = json!({ "properties": properties });
        Some(Operation::new(reads, document, arguments))
    }

    fn send(&self, call: &HttpCall) -> Result<Printed, String> {
        self.asked.borrow_mut().push(call.clone());
        if let Some(why) = &self.broken {
            return Err(why.clone());
        }
        if self.cut_off.is_some() {
            return Ok(Printed::new(self.cut_off, vec![], b" timed out\n".to_vec()));
        }
        let printed = match self.answers.get(&Self::document(call)) {
            Some(answer) => format!("{}\n200", json!({ "data": { "it": answer } })),
            None => "{\"error\":\"not yours\"}\n403".to_string(),
        };
        Ok(Printed::new(Some(0), printed.into_bytes(), vec![]))
    }
}

/// A registry that takes everything, and forgets it when told to.
#[derive(Default, losos_fields::Fields)]
#[fields(get(servers), with(forgetful, grants))]
pub(super) struct FakeRegistry {
    servers: RefCell<BTreeMap<String, NewServer<Value>>>,
    forgetful: bool,
    /// What everyone lets their AI tools do.
    grants: Grants,
}

impl Registry for FakeRegistry {
    type Transport = Value;

    fn grants(&self, _: &str) -> Grants {
        self.grants
    }

    fn transport(&self, given: Value) -> Result<Value, String> {
        if given.is_object() {
            Ok(given)
        } else {
            Err("an MCP transport: no object".into())
        }
    }

    fn install(&self, _: &Caller, server: &NewServer<Value>) -> Result<(), String> {
        if !self.forgetful {
            let mut servers = self.servers.borrow_mut();
            servers.insert(server.slug().to_string(), server.clone());
        }
        Ok(())
    }

    fn kept(&self, slug: &str) -> Option<Value> {
        let servers = self.servers.borrow();
        let server = servers.get(slug)?;
        Some(json!({ "slug": server.slug(), "owner": server.owner() }))
    }

    fn visible(&self, caller: &Caller) -> Value {
        json!([{ "seen-by": caller.name() }])
    }

    fn remove(&self, caller: &Caller, slug: &str) -> Result<(), String> {
        match self.servers.borrow_mut().remove(slug) {
            Some(_) => Ok(()),
            None => Err(format!("not {}'s MCP: {slug}", caller.name())),
        }
    }

    fn store_installed(&self) -> Value {
        json!({ "items": [], "total": 0 })
    }
}

/// One `tools/call` and what came back: the text, and whether it is an error.
pub(super) fn call(lososd: &FakeBox, name: &str, args: &Value) -> (String, bool) {
    call_with(lososd, &FakeRegistry::default(), name, args)
}

pub(super) fn call_with(
    lososd: &FakeBox,
    registry: &FakeRegistry,
    name: &str,
    args: &Value,
) -> (String, bool) {
    let line = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": args },
    });
    let server = Server::new(lososd, registry, "1.2.3");
    let answer = server.answer(&line.to_string()).unwrap();
    let answer: Value = serde_json::from_str(&answer).unwrap();
    let result = &answer["result"];
    (
        result["content"][0]["text"].as_str().unwrap().to_string(),
        result["isError"].as_bool().unwrap(),
    )
}
