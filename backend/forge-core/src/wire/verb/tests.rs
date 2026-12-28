use super::*;

#[test]
fn speedrun_is_asked_one_of_three_words() {
    let words = [Verb::Refs, Verb::Upload, Verb::Receive].map(Verb::word);
    assert_eq!(words, ["refs", "upload", "receive"]);
    assert_eq!(Verb::of(Service::UploadPack), Verb::Upload);
    assert_eq!(Verb::of(Service::ReceivePack), Verb::Receive);
}
