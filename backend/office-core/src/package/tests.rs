use super::{ArchiveError, Kind, Package, Unpacked};
use alloc::string::ToString;
use alloc::vec;

fn package() -> Package {
    Package {
        kind: Kind::Paper,
        name: "Report".to_string(),
        document: "# Title\n".to_string(),
        media: vec![
            ("tent.png".to_string(), vec![1, 2]),
            ("camp.jpg".to_string(), vec![3]),
        ],
    }
}

/// The members of `package` taken in as an archive's are.
fn taken_in(package: &Package) -> Unpacked {
    let mut unpacked = Unpacked::default();
    for member in package.members().unwrap() {
        let size = member.data().len() as u64;
        let name = unpacked
            .admit(member.name().as_bytes(), true, size)
            .unwrap();
        unpacked
            .keep(name, size, member.data().clone().into_owned())
            .unwrap();
    }
    unpacked
}

#[test]
fn the_members_of_a_package_make_it_again() {
    let mut package = package();
    let (back, manifest) = taken_in(&package).document().unwrap();
    package.media.sort();
    assert_eq!(back, package);
    assert_eq!(*manifest.media()[0].mime(), "image/jpeg");
}

#[test]
fn the_manifest_keeps_its_field_order() {
    let package = package();
    let members = package.members().unwrap();
    assert_eq!(*members[1].name(), "manifest.json");
    assert_eq!(
        core::str::from_utf8(members[1].data()).unwrap(),
        concat!(
            r#"{"format":"losos-office","version":1,"kind":"paper","name":"Report","media":["#,
            r#"{"name":"camp.jpg","mime":"image/jpeg","size":1},"#,
            r#"{"name":"tent.png","mime":"image/png","size":2}]}"#
        )
    );
}

#[test]
fn a_member_that_does_not_belong_is_refused() {
    let mut unpacked = taken_in(&package());
    let mut refused = |raw: &[u8], regular, size| unpacked.admit(raw, regular, size).unwrap_err();
    assert!(matches!(
        refused(b"media/a\0.png", true, 1),
        ArchiveError::Unsafe(_)
    ));
    assert!(matches!(
        refused(b"media\\a.png", true, 1),
        ArchiveError::Unsafe(_)
    ));
    assert!(matches!(
        refused(b"/etc/x", true, 1),
        ArchiveError::Unsafe(_)
    ));
    assert!(matches!(
        refused(b"mimetype", true, 129),
        ArchiveError::TooLarge
    ));
    assert!(matches!(
        refused(b"./mimetype", true, 1),
        ArchiveError::Unexpected(_)
    ));
    assert!(matches!(
        refused(b"media/a.png", false, 1),
        ArchiveError::NotRegular(_)
    ));
}

#[test]
fn a_canvas_is_packed_with_the_pictures_it_names() {
    let canvas = r#"{"nodes":[{"id":"a","type":"file","file":"Photos/cat.png"}],"edges":[]}"#;
    let mut asked = vec![];
    let package = Package::from_plain(Kind::Canvas, "Plan", canvas, &mut |path| {
        asked.push(path.to_string());
        Some(vec![7])
    });
    assert_eq!(asked, ["Photos/cat.png"]);
    assert_eq!(package.media, [("cat.png".to_string(), vec![7])]);
    assert!(package.document.contains(r#""file": "media/cat.png""#));
    assert_eq!(*package.members().unwrap()[2].name(), "document.canvas");
    let (back, _) = taken_in(&package).document().unwrap();
    assert_eq!(back, package);
}

#[test]
fn a_document_under_the_other_kinds_name_is_refused() {
    let mut paper = taken_in(&package());
    let name = paper.admit(b"document.canvas", true, 2);
    let taken = name.and_then(|name| paper.keep(name, 2, b"{}".to_vec()));
    assert!(taken.is_err() || paper.document().is_err());
}

#[test]
fn pictures_past_the_total_stay_links() {
    let canvas = r#"{"nodes":[{"type":"file","file":"a.png"},{"type":"file","file":"b.png"},{"type":"file","file":"c.png"},{"type":"file","file":"d.png"}]}"#;
    let each = usize::try_from(super::PackageLimits::media()).unwrap();
    let package = Package::from_plain(Kind::Canvas, "Big", canvas, &mut |_| Some(vec![0; each]));
    let fit = super::PackageLimits::gathered() / super::PackageLimits::media();
    assert_eq!(package.media.len() as u64, fit.min(4));
}
