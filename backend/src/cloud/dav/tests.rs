use super::*;

#[test]
fn paths_resolve_to_spaces() {
    match resolve("/remote.php/webdav/a%20b/c.txt", "alice") {
        Resolve::Ok(t) => {
            assert_eq!(t.space, Space::Files);
            assert_eq!(t.rest, "a b/c.txt");
            assert_eq!(t.href("a b/c.txt", false), "/remote.php/webdav/a%20b/c.txt");
        }
        r => panic!("{r:?}"),
    }
    match resolve("/remote.php/dav/files/alice/", "alice") {
        Resolve::Ok(t) => {
            assert_eq!(t.rest, "");
            assert_eq!(t.href("", true), "/remote.php/dav/files/alice/");
        }
        r => panic!("{r:?}"),
    }
    assert!(matches!(
        resolve("/remote.php/dav/files/bob/x", "alice"),
        Resolve::Forbidden
    ));
    assert!(matches!(
        resolve("/remote.php/dav/files/alice/../bob", "alice"),
        Resolve::BadPath
    ));
    assert!(matches!(
        resolve("/remote.php/dav/files/alice/a%2F..%2Fb", "alice"),
        Resolve::BadPath
    ));
    match resolve("/remote.php/dav/uploads/alice/123/00001", "alice") {
        Resolve::Ok(t) => {
            assert_eq!(t.space, Space::Uploads);
            assert_eq!(t.rest, "123/00001");
        }
        r => panic!("{r:?}"),
    }
    match resolve("/remote.php/dav/", "alice") {
        Resolve::Ok(t) => assert_eq!(t.space, Space::Root),
        r => panic!("{r:?}"),
    }
    assert!(matches!(
        resolve("/remote.php/other", "alice"),
        Resolve::NotFound
    ));
}

#[test]
fn destinations_are_paths_of_urls() {
    assert_eq!(
        destination_path("https://box.local/remote.php/dav/files/a/x"),
        Some("/remote.php/dav/files/a/x")
    );
    assert_eq!(
        destination_path("/remote.php/webdav/x"),
        Some("/remote.php/webdav/x")
    );
    assert_eq!(destination_path("x"), None);
}

#[test]
fn chunks_join_in_number_order() {
    let mut names: Vec<String> = ["10", "2", "1", "00000000000000000003-x"]
        .iter()
        .map(std::string::ToString::to_string)
        .collect();
    Uploads::chunk_order(&mut names);
    assert_eq!(names, ["1", "2", "00000000000000000003-x", "10"]);
}
