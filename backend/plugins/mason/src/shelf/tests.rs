use super::*;

#[test]
fn the_index_reads_as_it_was_written() {
    let started = Kept::started(Server::RustAnalyzer);
    let done = Kept::started(Server::Basedpyright)
        .with_state(State::Done)
        .with_version(Some("1.40.3".into()))
        .with_file(Some("basedpyright-1.40.3.tgz".into()));
    let text = Shelf::write(&[started, done]);
    let read = Shelf::read(&text);
    assert_eq!(Shelf::write(&read), text);
    assert_eq!(read[0].state(), State::Running);
    assert_eq!(read[1].file().as_deref(), Some("basedpyright-1.40.3.tgz"));
}

#[test]
fn a_broken_index_is_an_empty_one() {
    assert!(Shelf::read("{\"servers\": [{\"na").is_empty());
}
