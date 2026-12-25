use std::format;
use std::string::{String, ToString};

use super::Who;
use crate::ids::{CallId, UserId};
use crate::refusal::Refusal;

impl Who {
    fn call() -> String {
        "0".repeat(32)
    }

    fn join(call: &str) -> String {
        format!(r#"{{"type":"join","call":"{call}","device":"D"}}"#)
    }

    fn guest() -> String {
        let call = Self::call();
        format!(r#"{{"type":"guest","call":"{call}","invite":"i","name":"Jan"}}"#)
    }

    fn eva() -> UserId {
        UserId::parse("@eva:b").unwrap()
    }
}

#[test]
fn a_person_joins_and_a_guest_comes_in_on_a_link() {
    let person = Who::from_first(&Who::join(&Who::call()), Some(Ok(Who::eva())));
    let member = Who::Member {
        user: Who::eva(),
        device: "D".to_string(),
        agent: false,
    };
    assert_eq!(member.to_string(), "@eva:b");
    assert_eq!(person, Ok((CallId::new(Who::call()), member)));

    let guest = Who::Guest {
        invite: "i".to_string(),
        name: "Jan".to_string(),
    };
    assert_eq!(guest.to_string(), "guest \"Jan\"");
    let joined = Who::from_first(&Who::guest(), None);
    assert_eq!(joined, Ok((CallId::new(Who::call()), guest)));
}

#[test]
fn neither_comes_in_the_others_way() {
    let refused = Err(Refusal::NotInvited);
    assert_eq!(
        Who::from_first(&Who::guest(), Some(Ok(Who::eva()))),
        refused
    );
    assert_eq!(Who::from_first(&Who::join(&Who::call()), None), refused);
    for first in ["", "{}", r#"{"type":"leave"}"#] {
        assert_eq!(Who::from_first(first, Some(Ok(Who::eva()))), refused);
        assert_eq!(Who::from_first(first, None), refused);
    }
}

#[test]
fn the_call_is_checked_before_the_person() {
    let nobody = || Some(Err(Refusal::Unauthenticated));
    let read = |call: &str| Who::from_first(&Who::join(call), nobody());
    assert_eq!(read("short"), Err(Refusal::NoSuchCall));
    assert_eq!(read(&Who::call()), Err(Refusal::Unauthenticated));
}
