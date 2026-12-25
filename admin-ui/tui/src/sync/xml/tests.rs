use super::*;

#[test]
fn a_listing_is_read_whatever_its_prefixes() {
    let answer = "<x:multistatus xmlns:x=\"DAV:\" xmlns:o=\"http://owncloud.org/ns\">\
            <x:response><x:href>/remote.php/dav/files/eva/A%20&amp;%20B/</x:href><x:propstat><x:prop>\
            <x:resourcetype><x:collection/></x:resourcetype><x:getetag>\"6f1\"</x:getetag>\
            <o:id>00000007abc</o:id></x:prop></x:propstat></x:response>\
            <x:response><x:href>/remote.php/dav/files/eva/n.md</x:href><x:propstat><x:prop>\
            <x:resourcetype/><x:getetag>\"6f2\"</x:getetag><x:getcontentlength>12</x:getcontentlength>\
            <x:getlastmodified>Tue, 22 Dec 2026 16:00:00 GMT</x:getlastmodified>\
            <o:checksums><o:checksum>SHA1:0ABC</o:checksum></o:checksums>\
            </x:prop></x:propstat></x:response></x:multistatus>";
    let all = Multistatus::read(answer).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].href, "/remote.php/dav/files/eva/A%20&%20B/");
    assert!(all[0].there.folder());
    assert_eq!(
        (all[0].id.as_str(), all[0].there.etag().as_str()),
        ("00000007abc", "6f1")
    );
    let there = &all[1].there;
    assert!(!there.folder());
    assert_eq!((there.size(), there.modified()), (12, 1_797_955_200));
    assert_eq!(there.sha1().as_deref(), Some("0abc"));
}
