use alloc::string::ToString as _;
use alloc::vec;

use super::Record;

#[test]
fn a_record_from_another_box_is_checked() {
    let good = Record {
        name: "n".repeat(240),
        id: "1".repeat(64),
        blocks: 1,
        boxes: vec!["a".into()],
        sealed: false,
    };
    assert!(good.valid());
    let with = |change: fn(&mut Record)| {
        let mut record = good.clone();
        change(&mut record);
        record.valid()
    };
    assert!(!with(|record| record.blocks = 0));
    assert!(!with(|record| record.boxes.clear()));
    assert!(!with(|record| record.id.clear()));
    assert!(!with(|record| record.id = "a/b".into()));
    assert!(!with(|record| record.id.push('1')));
    assert!(!with(|record| record.name.push('n')));
}

#[test]
fn a_name_never_leaves_its_folder() {
    for good in ["db", "app_data", "a.b-c"] {
        assert!(Record::valid_name(good), "{good}");
    }
    for bad in ["", "..", ".hidden", "a/b", "-x", "a b"] {
        assert!(!Record::valid_name(bad) && !Record::valid_id(bad), "{bad}");
    }
}

#[test]
fn a_box_votes_once() {
    let on = |boxes: &[&str]| Record {
        name: "db".into(),
        id: "1".into(),
        blocks: 1,
        boxes: boxes.iter().map(|name| (*name).to_string()).collect(),
        sealed: false,
    };
    assert!(on(&["alpha", "beta", "gamma"]).valid());
    for bad in [
        &["alpha", "gamma", "gamma"][..],
        &[],
        &["a", "b", "c", "d", "e", "f"],
    ] {
        assert!(!on(bad).valid(), "{bad:?}");
    }
}
