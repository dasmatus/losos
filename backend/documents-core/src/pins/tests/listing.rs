//! Reading a folder and the address books.

use alloc::vec::Vec;

use crate::pins::{CardAnswer, Entry};

fn multistatus() -> &'static str {
    r#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:s="http://sabredav.org/ns" xmlns:oc="http://owncloud.org/ns">
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><oc:fileid>10</oc:fileid><oc:size>300</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/zeta.pdf</d:href>
  <d:propstat><d:prop><d:resourcetype/><oc:fileid>12</oc:fileid><oc:size>100</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/Tax%20%26%20bills/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><oc:fileid>11</oc:fileid><oc:size>200</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/alpha.md</d:href>
  <d:propstat><d:prop><d:resourcetype/><oc:fileid>13</oc:fileid></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>
  <d:propstat><d:prop><oc:size/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>
</d:multistatus>"#
}

#[test]
fn a_folder_reads_as_its_entries_folders_first() {
    let rows = Entry::read(multistatus(), "notshared", "/Documents");
    let names: Vec<&str> = rows.iter().map(|r| r.name().as_str()).collect();
    assert_eq!(names, ["Tax & bills", "alpha.md", "zeta.pdf"]);
    assert_eq!(*rows[0].path(), "/Documents/Tax & bills");
    assert!(rows[0].folder());
    assert_eq!(rows[0].id(), 11);
    assert_eq!(rows[1].size(), None);
    assert_eq!(rows[2].size(), Some(100));
}

#[test]
fn a_percent_with_no_hex_after_it_stays() {
    let xml =
        "<response><href>/remote.php/dav/files/eve/50%25%zz%4</href><fileid>7</fileid></response>";
    let rows = Entry::read(xml, "eve", "/");
    assert_eq!(*rows[0].name(), "50%%zz%4");
    assert!(!rows[0].folder());
}

#[test]
fn address_books_are_the_folders_under_the_home() {
    let home = "/remote.php/dav/addressbooks/users/e%20va/";
    let xml = ["", "contacts/", "../other/"]
        .map(|tail| {
            alloc::format!(
                "<d:response><d:href>{home}{tail}</d:href><card:addressbook/></d:response>"
            )
        })
        .concat();
    assert_eq!(
        CardAnswer::books(&xml, "e va"),
        [alloc::format!("{home}contacts/")]
    );
}

#[test]
fn a_card_keeps_its_line_ends_and_its_escaped_references() {
    let xml = "<card:address-data>N:A &amp; B&#13;\nX:&amp;lt;&#xD;</card:address-data>";
    assert_eq!(CardAnswer::cards(xml), ["N:A & B\r\nX:&lt;\r"]);
}
