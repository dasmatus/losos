use super::Category;

#[test]
fn a_move_closes_reopens_or_says_nothing() {
    let (started, done) = (Category::Started, Category::Done);
    assert_eq!(started.closing(done), Some("closed"));
    assert_eq!(done.closing(started), Some("reopened"));
    assert_eq!(done.closing(Category::Canceled), None);
    assert_eq!(Category::Backlog.closing(started), None);
}
