use super::*;

#[test]
fn a_version_is_a_file_and_a_moment() {
    let ask = VersionAsk::of;
    assert_eq!(ask("PROPFIND", "versions/7"), VersionAsk::List(Some(7)));
    assert_eq!(ask("PROPFIND", "versions/x"), VersionAsk::List(None));
    assert_eq!(ask("PROPFIND", ""), VersionAsk::Folder);
    assert_eq!(
        ask("GET", "/versions/7/99/"),
        VersionAsk::Download(Some((7, 99)))
    );
    assert_eq!(ask("MOVE", "versions/7/x"), VersionAsk::Restore(None));
    assert_eq!(ask("DELETE", "versions/7/99"), VersionAsk::Refused);
}

#[test]
fn a_version_answers_what_it_knows() {
    let version = Earlier {
        file: 7,
        mtime: 0,
        size: 5,
    };
    let all = version.response("/v/eva", &PropRequest::everything());
    assert_eq!(*all.href(), "/v/eva/versions/7/0");
    assert_eq!(all.found()[2].1, "&quot;v7-0&quot;");
    let odd = Namespace::Oc.name("tags");
    let asked = version.response("/v/eva", &PropRequest::Props(std::vec![odd.clone()]));
    assert_eq!(*asked.missing(), [odd]);
}
