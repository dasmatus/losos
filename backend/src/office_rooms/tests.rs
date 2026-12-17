use super::*;

#[test]
fn mark_ids_are_plain_names() {
    assert!(plain_anchor("c-01a2b3"));
    assert!(!plain_anchor(""));
    assert!(!plain_anchor("bad id"));
    assert!(!plain_anchor("../42"));
}

#[test]
fn membership_is_the_owner_plus_everyone_with_access_to_the_file() {
    let shares = [
        ShareRef {
            file_id: 42,
            folder: false,
            recipient: "eva@other.example".into(),
            perm: Perm::Edit,
        },
        ShareRef {
            file_id: 42,
            folder: false,
            recipient: "no@other.example".into(),
            perm: Perm::None,
        },
        ShareRef {
            file_id: 7,
            folder: true,
            recipient: "sam@other.example".into(),
            perm: Perm::Read,
        },
        ShareRef {
            file_id: 7,
            folder: true,
            recipient: "gone@other.example".into(),
            perm: Perm::None,
        },
        ShareRef {
            file_id: 9,
            folder: false,
            recipient: "else@other.example".into(),
            perm: Perm::Read,
        },
    ];
    let parents = |id: i64| (id == 42).then_some(7);
    assert_eq!(
        members("@matus:box.example", "box.example", &shares, 42, parents),
        BTreeSet::from([
            "@matus:box.example".into(),
            "@eva:other.example".into(),
            "@sam:other.example".into()
        ])
    );
    // Revoking a share removes the person from the room's membership.
    let after = shares[..2].to_vec();
    assert_eq!(
        members("@matus:box.example", "box.example", &after, 42, parents),
        BTreeSet::from(["@matus:box.example".into(), "@eva:other.example".into()])
    );
}

#[test]
fn a_folder_share_covers_its_descendants_by_id_not_by_name() {
    let share = ShareRef {
        file_id: 7,
        folder: true,
        recipient: "sam@other.example".into(),
        perm: Perm::Read,
    };
    let parents = |id: i64| match id {
        42 => Some(7),
        43 => Some(8),
        _ => None,
    };
    assert!(covers(42, &share, parents));
    assert!(!covers(43, &share, parents));
    assert!(covers(7, &share, parents), "the folder itself is covered");
}

#[test]
fn rooms_remember_one_room_per_document() {
    let dir = tempfile::tempdir().unwrap();
    let rooms = Rooms::at(dir.path().join("office-rooms.json"));
    assert_eq!(rooms.get(42), None);
    rooms.set(42, "!a:box.example").unwrap();
    rooms.set(7, "!b:box.example").unwrap();
    assert_eq!(rooms.get(42).as_deref(), Some("!a:box.example"));
    assert_eq!(rooms.get(7).as_deref(), Some("!b:box.example"));
    assert_eq!(rooms.all().len(), 2);
    assert_eq!(
        rooms.all().get(&42).map(String::as_str),
        Some("!a:box.example")
    );
}
