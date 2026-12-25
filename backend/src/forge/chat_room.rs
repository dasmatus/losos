//! A repository's room in LosOS Chat: which ids it takes, and the server a
//! link to the room is joined over.

use super::db::Repo;
use super::Config;
use crate::room_id::RoomId;
use losos_forge_core::matrix::ServerName;

pub(crate) struct ChatRoom;

impl ChatRoom {
    /// Whether an id may be linked: well formed, and a server it names has
    /// a name one can have.
    pub(crate) fn takes(id: &str) -> bool {
        RoomId::parse(id).is_some_and(|room| room.server.is_none_or(ServerName::is_ok))
    }

    /// The server someone of another box joins the room over: the one its id
    /// names, or this box's own for an id that names none.
    pub(crate) fn via(repo: &Repo, config: &Config) -> Option<String> {
        Self::server(repo.chat_room.as_deref()?, config.matrix.own.as_deref())
    }

    fn server(id: &str, own: Option<&str>) -> Option<String> {
        RoomId::parse(id)?.server.or(own).map(str::to_string)
    }
}

#[cfg(test)]
mod tests {
    use super::ChatRoom;

    #[test]
    fn an_id_with_no_server_is_joined_over_this_box() {
        let hashed = "!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0";
        let own = Some("mattbox.local");
        assert!(ChatRoom::takes(hashed));
        assert_eq!(ChatRoom::server(hashed, own).as_deref(), own);
        assert_eq!(ChatRoom::server(hashed, None), None);
        let named = ChatRoom::server("!abc:kitchenbox.local", own);
        assert_eq!(named.as_deref(), Some("kitchenbox.local"));
    }

    #[test]
    fn an_id_that_is_no_rooms_is_refused() {
        assert!(ChatRoom::takes("!abc:mattbox.local"));
        assert!(!ChatRoom::takes("!abc:matt_box/x"));
        assert!(!ChatRoom::takes("not a room"));
    }
}
