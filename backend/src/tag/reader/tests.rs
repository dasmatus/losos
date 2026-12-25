use super::*;

fn eva() -> Reader {
    Reader {
        name: "eva".into(),
        rooms: BTreeSet::from(["!garden:b".to_string()]),
        ..Reader::default()
    }
}

fn private_of(owner: &str) -> Area {
    Area {
        kind: "git".into(),
        owner: owner.into(),
        reference: "x/y".into(),
        level: Visibility::Private,
    }
}

#[test]
fn a_person_reads_no_cloud_and_only_their_own_repositories() {
    assert!(!eva().reads_cloud());
    assert!(eva().reads_repo("eva"));
    assert!(!eva().reads_repo("matus"));
    assert!(Reader::spare().reads_cloud());
    assert!(Reader::spare().reads_repo("matus"));
}

#[test]
fn a_room_reads_only_for_its_members() {
    assert!(eva().reads_room("!garden:b"));
    assert!(!eva().reads_room("!owners:b"));
    assert!(!Reader::spare().reads_room("!garden:b"));
}

#[test]
fn a_private_area_reads_only_for_its_own_person() {
    assert!(eva().reads_area(None));
    assert!(eva().reads_area(Some(&private_of("eva"))));
    assert!(eva().reads_area(Some(&private_of(EVERYONE))));
    assert!(!eva().reads_area(Some(&private_of("matus"))));
    let internal = Area {
        level: Visibility::Internal,
        ..private_of("matus")
    };
    assert!(eva().reads_area(Some(&internal)));
}
