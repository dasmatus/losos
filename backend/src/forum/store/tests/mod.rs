use super::*;

pub(super) fn eva() -> Person {
    Person {
        name: "eva".into(),
        admin: false,
    }
}
pub(super) fn owner() -> Person {
    Person {
        name: "matus".into(),
        admin: true,
    }
}

mod blogs;
mod board;
