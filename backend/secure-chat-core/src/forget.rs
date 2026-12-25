//! A removed person's `SimpleX` profile goes with them: a later person of
//! the same name starts with no contacts, groups or history of theirs.

use alloc::format;

use serde_json::Value;

use crate::answer::Answer;
use crate::users::UserMap;
use crate::{Bridge, Error, Transport, Users};

impl<Wire: Transport, Kept: Users> Bridge<Wire, Kept> {
    /// Deletes the person's `SimpleX` user with its relay queues and drops
    /// them from the users file; nothing to do for someone never mapped.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn forget(&mut self, person: &str) -> Result<(), Error> {
        let mut users = UserMap::load(self.users())?;
        let Some(user_id) = users.value().get(person).copied() else {
            return Ok(());
        };
        let listed = Answer::new(self.transport().call("/users")?).expect(&["usersList"])?;
        // simplex-chat refuses to delete its active user, so another one is
        // made active first.
        let other = listed
            .get("users")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                entry
                    .get("user")
                    .and_then(|user| user.get("userId"))
                    .and_then(Value::as_i64)
            })
            .find(|id| *id != user_id)
            .ok_or_else(|| Error::SimpleX("no other user to make active".into()))?;
        Answer::new(self.transport().call(&format!("/_user {other}"))?).expect(&["activeUser"])?;
        Answer::new(
            self.transport()
                .call(&format!("/_delete user {user_id} del_smp=on"))?,
        )
        .expect(&["cmdOk"])?;
        users.value_mut().remove(person);
        users.keep(self.users())
    }
}
