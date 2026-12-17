//! A removed person's `SimpleX` profile goes with them: a later person of
//! the same name starts with no contacts, groups or history of theirs.

use serde_json::Value;

use super::bridge::{Held, UsersFile};
use super::{Answer, Bridge, Error, Transport};

impl<T: Transport> Bridge<T> {
    /// Deletes the person's `SimpleX` user with its relay queues and drops
    /// them from the users file; nothing to do for someone never mapped.
    /// simplex-chat refuses to delete its active user, so another one is
    /// made active first.
    pub(crate) fn forget(&self, person: &str) -> Result<(), Error> {
        let _guard = self.lock.held();
        let users_file = UsersFile(&self.users_file);
        let mut users = users_file.read()?;
        let Some(user_id) = users.get(person).copied() else {
            return Ok(());
        };
        let listed = Answer(self.transport.call("/users")?).expect(&["usersList"])?;
        let other = listed
            .get("users")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|u| {
                u.get("user")
                    .and_then(|u| u.get("userId"))
                    .and_then(Value::as_i64)
            })
            .find(|id| *id != user_id)
            .ok_or_else(|| Error::SimpleX("no other user to make active".into()))?;
        Answer(self.transport.call(&format!("/_user {other}"))?).expect(&["activeUser"])?;
        Answer(
            self.transport
                .call(&format!("/_delete user {user_id} del_smp=on"))?,
        )
        .expect(&["cmdOk"])?;
        users.remove(person);
        users_file.save(&users)
    }
}
