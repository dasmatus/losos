use super::*;

#[test]
fn an_outcome_survives_the_way_back() {
    let to = Outcome::address("/forum/t/1#p2", Ok("saved"));
    assert_eq!(to, "/forum/t/1?done=saved#p2");
    assert_eq!(
        Outcome::read("done=saved"),
        Some(Outcome::Done("saved".into()))
    );
    let to = Outcome::address("/forum/", Err(crate::error::Error::Invalid("a & b".into())));
    assert_eq!(to, "/forum/?failed=a+%26+b");
    assert_eq!(
        Outcome::read("failed=a+%26+b%0A"),
        Some(Outcome::Failed("a & b".into()))
    );
}

#[test]
fn a_query_cannot_make_up_an_outcome() {
    assert_eq!(Outcome::read(""), None);
    assert_eq!(Outcome::read("done=anything&page=2"), None);
    let Some(Outcome::Failed(detail)) = Outcome::read(&format!("failed={}", "x".repeat(900)))
    else {
        panic!("no outcome");
    };
    assert_eq!(detail.len(), 300);
}
