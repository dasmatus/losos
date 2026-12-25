use super::*;

pub(super) fn eva() -> Person {
    Person::build().name("eva".into()).admin(false).done()
}
pub(super) fn ana_note() -> Federated<'static> {
    Federated::new(
        "https://social.example/n/1",
        "https://social.example/users/ana",
    )
}
pub(super) fn owner() -> Person {
    Person::build().name("matus".into()).admin(true).done()
}

mod blogs;
mod board;
mod older;
