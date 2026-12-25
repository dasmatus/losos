//! The folders of a mailbox.

use super::refused::Refused;
use super::{answer, odd, Folder, Server};
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// The folders of a mailbox.
pub struct Folders;

impl Folders {
    /// The person's folders.
    ///
    /// # Errors
    /// Why it was refused, as the answer to send.
    pub fn folders(server: &mut dyn Server) -> Result<Vec<Folder>, Refused> {
        let account = server.account().to_string();
        let resp = server.jmap(vec![json!(["Mailbox/get", {
            "accountId": account,
            "properties": ["name", "parentId", "role"],
        }, "m"])])?;
        let list = answer(&resp, "Mailbox/get", "m")?
            .get("list")
            .and_then(Value::as_array)
            .ok_or_else(|| odd("Mailbox/get list"))?;
        Ok(list
            .iter()
            .filter_map(|m| {
                let s = |k: &str| m.get(k).and_then(Value::as_str).map(str::to_string);
                Some(Folder {
                    id: s("id")?,
                    name: s("name")?,
                    parent_id: s("parentId"),
                    role: s("role"),
                })
            })
            .collect())
    }
}
