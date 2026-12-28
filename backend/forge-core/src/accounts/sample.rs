//! The account the tests start from.

use crate::records::User;
use alloc::string::String;

pub(crate) struct Sample;

impl Sample {
    pub(crate) fn user(id: i64, login: &str) -> User {
        User::build()
            .id(id)
            .login(login.into())
            .full_name(String::new())
            .email(String::new())
            .is_admin(false)
            .created(String::new())
            .is_bot(false)
            .matrix_id(None)
            .done()
    }
}
