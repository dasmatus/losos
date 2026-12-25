use super::*;

#[test]
fn a_request_names_an_item_by_one_name() {
    let ask = TrashAsk::of;
    assert_eq!(ask("GET", "trash/a.d1"), TrashAsk::Download("a.d1"));
    assert_eq!(ask("GET", "trash"), TrashAsk::Refused);
    assert_eq!(ask("MOVE", "trash/a/b"), TrashAsk::Refused);
    assert_eq!(ask("DELETE", "trash"), TrashAsk::Empty);
    assert_eq!(ask("DELETE", "trash/a"), TrashAsk::Purge("a"));
    assert_eq!(ask("DELETE", "trash/a/b"), TrashAsk::Refused);
    assert_eq!(ask("PROPFIND", ""), TrashAsk::List(TrashList::Areas));
    assert_eq!(ask("PROPFIND", "trash"), TrashAsk::List(TrashList::Items));
    assert_eq!(ask("PROPFIND", "x"), TrashAsk::List(TrashList::Nowhere));
}

#[test]
fn a_folder_has_no_length_to_give() {
    let folder = Discarded {
        id: 4,
        original: "Docs/a&b",
        name: "a&b",
        mime: "application/octet-stream",
        dir: true,
        size: 9,
        deleted: 0,
        stored: "a&b.d1",
    };
    let all = folder.response("/t/eva", &PropRequest::everything());
    assert_eq!(*all.href(), "/t/eva/trash/a%26b.d1/");
    assert_eq!(all.found().len(), 5);
    assert_eq!(*all.missing(), [Namespace::Dav.name("getcontentlength")]);
    let etag = PropRequest::Props(std::vec![Namespace::Dav.name("getetag")]);
    let asked = folder.response("/t/eva", &etag);
    assert_eq!(asked.found()[0].1, "&quot;t4&quot;");
}
