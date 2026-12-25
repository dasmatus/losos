use super::*;

pub(super) fn eva() -> Person {
    Person {
        name: "eva".into(),
        admin: false,
    }
}
pub(super) fn ana_note() -> Federated<'static> {
    Federated {
        note: "https://social.example/n/1",
        actor: "https://social.example/users/ana",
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
mod older;
