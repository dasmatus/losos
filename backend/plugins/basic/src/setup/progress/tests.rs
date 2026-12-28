use super::*;

#[test]
fn a_cookie_comes_back_as_it_went() {
    let progress = Progress {
        step: Step::Passkey,
        account: Some("notshared".into()),
        login: Some("ma.tus-1_x".into()),
        signed: Some(Signed::PlainHttp),
        since: Some(12),
        lost: true,
    };
    assert_eq!(Progress::parse(&progress.encode()), Some(progress));
    let fresh = Progress::new(Step::Trust);
    assert_eq!(Progress::parse(&fresh.encode()), Some(fresh));
}

#[test]
fn a_cookie_someone_wrote_names_nobody() {
    assert_eq!(Progress::parse("key"), None);
    assert_eq!(Progress::parse("nope::::"), None);
    let odd = Progress::parse("key:<b>:a b:king:x").expect("a step");
    assert_eq!(odd, Progress::new(Step::Key));
}
