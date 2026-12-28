use super::*;
use crate::forge::db::User;

mod history;
mod moving;

fn store() -> (Store, User, User) {
    let s = Store::in_memory().unwrap();
    let m = s.ensure_user("matus", "Matus", "").unwrap();
    let e = s.ensure_user("eva", "Eva", "").unwrap();
    (s, m, e)
}
