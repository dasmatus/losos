//! [`Engine`] over a daemon's Unix socket, Docker's Engine API.

use super::{Account, Engine, Swarm, SwarmJoin, SwarmNode};
use anyhow::{bail, Context};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;

/// One account's daemon, reached at its socket.
#[derive(Clone, Debug)]
pub struct Daemon {
    pub socket: PathBuf,
}

impl Daemon {
    /// The daemon of `account`, at the socket modules/docker.nix makes.
    #[must_use]
    pub fn of(account: Account) -> Self {
        Self {
            socket: account.socket(),
        }
    }

    /// One call: the status, and the body read as JSON (null when empty).
    pub(super) fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<(u16, Value)> {
        let sent = body.map_or_default(Value::to_string);
        let kind = body.map(|_| "application/json");
        let (status, raw) = crate::ci::net::unix_http(
            &self.socket,
            method,
            path,
            kind,
            sent.as_bytes(),
            1 << 20,
            Duration::from_secs(120),
        )?;
        let answer = if raw.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&raw)
                .unwrap_or(Value::String(String::from_utf8_lossy(&raw).into()))
        };
        Ok((status, answer))
    }

    /// A call that must answer 200; anything else is the daemon's message.
    pub(super) fn expect_ok(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<Value> {
        let (status, answer) = self.call(method, path, body)?;
        if status != 200 {
            let said = answer["message"]
                .as_str()
                .map_or_else(|| answer.to_string(), str::to_string);
            bail!("{method} {path}: {status}: {said}");
        }
        Ok(answer)
    }

    /// Addresses for init and join. Inside pasta's namespace the box's own
    /// address is not the namespace's, so listen on all and advertise it.
    fn addresses(advertise: &str) -> Value {
        json!({ "ListenAddr": "0.0.0.0:2377", "AdvertiseAddr": advertise })
    }

    /// The string in `value`, or empty when it is not one.
    fn text(value: &Value) -> String {
        value.as_str().unwrap_or_default().to_string()
    }
}

impl Engine for Daemon {
    fn version(&self) -> anyhow::Result<String> {
        let answer = self.expect_ok("GET", "/version", None)?;
        answer["Version"]
            .as_str()
            .map(str::to_string)
            .context("no version in the answer")
    }

    fn swarm(&self) -> anyhow::Result<Swarm> {
        let info = self.expect_ok("GET", "/info", None)?;
        let node = &info["Swarm"];
        let word = node["LocalNodeState"].as_str().unwrap_or_default();
        let cluster = node["Cluster"]["ID"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if word == "inactive" {
            return Ok(Swarm::Alone);
        }
        if word != "active" {
            return Ok(Swarm::Other {
                word: word.to_string(),
            });
        }
        if node["ControlAvailable"].as_bool() != Some(true) {
            return Ok(Swarm::Worker { cluster });
        }
        let tokens = self.expect_ok("GET", "/swarm", None)?;
        let managers = node["RemoteManagers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["Addr"].as_str().map(str::to_string))
            .collect();
        let token = |kind: &str| {
            tokens["JoinTokens"][kind]
                .as_str()
                .unwrap_or_default()
                .to_string()
        };
        let join = SwarmJoin {
            managers,
            worker_token: token("Worker"),
            manager_token: token("Manager"),
        };
        Ok(Swarm::Manager { cluster, join })
    }

    fn swarm_init(&self, advertise: &str) -> anyhow::Result<()> {
        self.expect_ok("POST", "/swarm/init", Some(&Self::addresses(advertise)))?;
        let network = json!({
            "Name": "losos-mesh",
            "Driver": "overlay",
            "Attachable": true,
            "CheckDuplicate": true,
            "Options": { "encrypted": "true" }
        });
        let (status, answer) = self.call("POST", "/networks/create", Some(&network))?;
        if status != 200 && status != 201 && status != 409 {
            let said = answer["message"].as_str().unwrap_or_default();
            bail!("POST /networks/create: {status}: {said}");
        }
        Ok(())
    }

    fn swarm_join(&self, join: &SwarmJoin, advertise: &str) -> anyhow::Result<()> {
        let mut body = Self::addresses(advertise);
        body["RemoteAddrs"] = json!(join.managers);
        body["JoinToken"] = json!(join.worker_token);
        self.expect_ok("POST", "/swarm/join", Some(&body))?;
        Ok(())
    }

    fn swarm_nodes(&self) -> anyhow::Result<Vec<SwarmNode>> {
        let answer = self.expect_ok("GET", "/nodes", None)?;
        let nodes = answer
            .as_array()
            .into_iter()
            .flatten()
            .map(|n| SwarmNode {
                id: Self::text(&n["ID"]),
                hostname: Self::text(&n["Description"]["Hostname"]),
                role: Self::text(&n["Spec"]["Role"]),
                status: Self::text(&n["Status"]["State"]),
                availability: Self::text(&n["Spec"]["Availability"]),
                addr: Self::text(&n["Status"]["Addr"]),
            })
            .collect();
        Ok(nodes)
    }

    fn swarm_join_token(
        &self,
        managers: &[String],
        token: &str,
        advertise: &str,
    ) -> anyhow::Result<()> {
        let mut body = Self::addresses(advertise);
        body["RemoteAddrs"] = json!(managers);
        body["JoinToken"] = json!(token);
        self.expect_ok("POST", "/swarm/join", Some(&body))?;
        Ok(())
    }

    fn swarm_services(&self) -> anyhow::Result<usize> {
        let answer = self.expect_ok("GET", "/services", None)?;
        Ok(answer.as_array().map_or(0, Vec::len))
    }

    fn swarm_leave(&self) -> anyhow::Result<()> {
        let (status, answer) = self.call("POST", "/swarm/leave?force=1", None)?;
        // 503: not in a Swarm, which is where leaving ends up anyway.
        if status != 200 && status != 503 {
            bail!("POST /swarm/leave: {status}: {answer}");
        }
        Ok(())
    }
}
