//! The rooms of LosOS Office's documents: private and encrypted, with the
//! people who may open the document in them.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Service};

impl Service<'_> {
    /// Make an encrypted, private room as the document's owner `owner_id`,
    /// with everyone in `invite` and the account `bot` invited, and `bot` in it.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses the room.
    pub fn office_room(
        &self,
        owner_id: &str,
        bot: &str,
        (name, topic): (&str, &str),
        invite: &[String],
    ) -> Result<String, ChatError> {
        let others = invite.iter().map(String::as_str);
        let invited: Vec<&str> = core::iter::once(bot)
            .chain(others.filter(|id| *id != owner_id))
            .collect();
        let wanted = json!({
            "name": name,
            "topic": topic,
            "preset": "private_chat",
            "visibility": "private",
            "invite": invited,
            "initial_state": [{
                "type": "m.room.encryption",
                "state_key": "",
                "content": { "algorithm": "m.megolm.v1.aes-sha2" },
            }],
        });
        self.room_with(owner_id, bot, &wanted)
    }

    /// Invite or remove a member of a document's room, as its owner
    /// `as_user`, whose power level allows both.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn office_member(
        &self,
        room: &str,
        as_user: &str,
        member: &str,
        remove: bool,
    ) -> Result<(), ChatError> {
        let (action, body) = if remove {
            let reason = "No longer has access to the document.";
            ("kick", json!({ "user_id": member, "reason": reason }))
        } else {
            ("invite", json!({ "user_id": member }))
        };
        let path = format!("/_matrix/client/v3/rooms/{}/{action}", room.encoded());
        let answer = self.call_as(as_user, "POST", &path, Some(&body))?;
        // An already-invited or already-kicked member needs no second action.
        if answer.errcode() == "M_FORBIDDEN" {
            return Ok(());
        }
        answer.accepted().map(|_| ())
    }

    /// The people invited to or joined in a document's room, as Matrix IDs.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses it.
    pub fn office_members(&self, room: &str, as_user: &str) -> Result<BTreeSet<String>, ChatError> {
        let path = format!("/_matrix/client/v3/rooms/{}/members", room.encoded());
        let answer = self.call_as(as_user, "GET", &path, None)?.accepted()?;
        let chunk = answer.body.get("chunk").and_then(Value::as_array);
        Ok(chunk
            .into_iter()
            .flatten()
            .filter(|event| Self::is_inside(event))
            .filter_map(|event| event.get("state_key").and_then(Value::as_str))
            .map(str::to_string)
            .collect())
    }

    /// Whether a membership event has its person in the room, or invited.
    fn is_inside(event: &Value) -> bool {
        let content = event.get("content").and_then(Value::as_object);
        let membership = content.and_then(|fields| fields.get("membership"));
        let membership = membership.and_then(Value::as_str);
        membership.is_some_and(|word| word == "join" || word == "invite")
    }
}

#[cfg(test)]
mod tests {
    use super::super::scripted::Scripted;
    use super::json;

    #[test]
    fn a_document_s_room_is_encrypted_and_never_invites_its_owner() {
        let hs = Scripted::always(json!({ "room_id": "!r" }));
        let invite = ["@eva:b".into(), "@matus:b".into()];
        let room = hs
            .service()
            .office_room("@matus:b", "@bot:b", ("Plan", "a document"), &invite);
        assert_eq!(room.unwrap(), "!r");
        let made = hs.first();
        assert_eq!(made.body["invite"], json!(["@bot:b", "@eva:b"]));
        assert_eq!(made.body["initial_state"][0]["type"], "m.room.encryption");
    }

    #[test]
    fn a_member_who_is_already_there_needs_no_second_invite() {
        let there = Scripted::refusing(403, "M_FORBIDDEN");
        let service = there.service();
        assert!(service.office_member("!r", "@m:b", "@e:b", false).is_ok());
        assert!(there.last().path.contains("/invite?user_id="));
        assert!(service.office_member("!r", "@m:b", "@e:b", true).is_ok());
        assert!(there.last().path.contains("/kick?user_id="));
        let broken = Scripted::refusing(500, "M_UNKNOWN");
        let refused = broken.service().office_member("!r", "@m:b", "@e:b", false);
        assert!(refused.is_err());
    }

    #[test]
    fn members_are_those_joined_or_invited() {
        let member = |id: &str, membership: &str| json!({ "state_key": id, "content": { "membership": membership } });
        let hs = Scripted::always(json!({ "chunk": [
            member("@eva:b", "join"), member("@jan:b", "leave"),
            member("@ada:b", "invite"), json!({ "content": {} }),
        ] }));
        let members = hs.service().office_members("!r", "@m:b").unwrap();
        assert!(members.iter().eq(["@ada:b", "@eva:b"]));
    }
}
