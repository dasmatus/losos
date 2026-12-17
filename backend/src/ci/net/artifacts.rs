//! The edge's artifact buffer, as this box calls it: a job's artifacts go
//! up while it runs and come back, once, to the box that started the run.

use super::Edge;
use anyhow::Context;
use serde_json::{json, Value};

impl Edge {
    pub(super) fn put(&self, id: &str, name: &str, data: &[u8]) -> anyhow::Result<()> {
        use base64::Engine as _;
        let data = base64::engine::general_purpose::STANDARD.encode(data);
        let body = json!({ "id": id, "name": name, "data": data });
        self.ok("/ci/artifact/put", body, 300).map(drop)
    }

    pub(super) fn names(&self, id: &str) -> anyhow::Result<Vec<String>> {
        let raw = self.ok("/ci/artifact/take", json!({ "id": id }), 30)?;
        let v: Value = serde_json::from_slice(&raw)?;
        Ok(serde_json::from_value(v["names"].clone())?)
    }

    pub(super) fn take(&self, id: &str, name: &str) -> anyhow::Result<Vec<u8>> {
        use base64::Engine as _;
        let raw = self.ok("/ci/artifact/take", json!({ "id": id, "name": name }), 300)?;
        let v: Value = serde_json::from_slice(&raw)?;
        let data = v["data"].as_str().context("the edge gave no artifact")?;
        Ok(base64::engine::general_purpose::STANDARD.decode(data)?)
    }
}
