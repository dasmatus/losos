//! Making a group and its link.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use crate::parse::Reply;
use crate::{Bridge, Error, GroupName, Transport, Users};

impl<Wire: Transport, Kept: Users> Bridge<Wire, Kept> {
    /// Create a group in the person's profile; its id and a link members
    /// can join with (`member` role).
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn create_group(
        &mut self,
        person: &str,
        shown_name: &str,
        name: GroupName<'_>,
    ) -> Result<(i64, String), Error> {
        let user_id = self.active_user(person, shown_name)?;
        let payload = serde_json::to_string(&json!({
            "displayName": name.value(),
            "fullName": "",
        }))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let created = self.user_cmd(
            user_id,
            &format!("/_group {user_id} {payload}"),
            &["groupCreated"],
        )?;
        let group_id = created
            .get("groupInfo")
            .and_then(|group| group.get("groupId"))
            .and_then(Value::as_i64)
            .ok_or_else(|| Error::SimpleX("no group id in answer".into()))?;
        let linked = self.user_cmd(
            user_id,
            &format!("/_create link #{group_id} member"),
            &["groupLinkCreated"],
        )?;
        let link = linked
            .get("groupLink")
            .and_then(|link| link.get("connLinkContact"))
            .and_then(|conn| Reply::new(conn).conn_link())
            .ok_or_else(|| Error::SimpleX("no group link in answer".into()))?;
        Ok((group_id, link))
    }
}
