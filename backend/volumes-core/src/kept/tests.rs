use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};

use super::{Health, Kept};
use crate::block::Version;
use crate::record::Record;
use crate::state::State;

fn record() -> Record {
    Record::build()
        .name("mesh.my.db".into())
        .id("a1".into())
        .blocks(16)
        .boxes(["alpha", "beta", "gamma"].map(String::from).to_vec())
        .sealed(false)
        .done()
}

fn copies(told: &[(&str, i64)]) -> BTreeMap<String, State> {
    let copy = |(name, version): &(&str, i64)| {
        let state = State::build()
            .record(record())
            .version(Version::new(*version))
            .epoch(1)
            .promised("alpha".into())
            .writer(Some("alpha".into()))
            .done();
        ((*name).to_string(), state)
    };
    told.iter().map(copy).collect()
}

#[test]
fn a_volume_is_as_safe_as_its_copies() {
    let read = |told: &[(&str, i64)]| Kept::read(&record(), &copies(told), &copies(told));
    let whole = read(&[("alpha", 9), ("beta", 9), ("gamma", 9)]);
    assert_eq!(whole.state, Health::Ready);
    assert_eq!((&*whole.account, &*whole.name), ("mesh", "my.db"));
    assert_eq!(
        (whole.size, whole.mounted_on.as_deref()),
        (65536, Some("alpha"))
    );

    let behind = read(&[("alpha", 9), ("beta", 9), ("gamma", 4)]);
    assert_eq!(behind.state, Health::Degraded);
    assert_eq!(behind.current, ["alpha", "beta"]);
    assert_eq!(read(&[("alpha", 9), ("gamma", 9)]).state, Health::Degraded);
    assert_eq!(read(&[("gamma", 9)]).state, Health::Stalled);
    assert_eq!(read(&[]).state, Health::Stalled);
}

#[test]
fn a_copy_that_is_behind_never_looks_current() {
    // beta, which is off, may have had version 9 too.
    let told = copies(&[("alpha", 9), ("gamma", 4)]);
    let kept = Kept::read(&record(), &told, &told);
    assert_eq!(kept.current, ["alpha"]);
    assert_eq!(kept.state, Health::Degraded, "two answer, so writes go on");
}

#[test]
fn a_copy_one_flush_late_is_not_behind() {
    let before = copies(&[("alpha", 9), ("beta", 9), ("gamma", 8)]);
    let now = copies(&[("alpha", 12), ("beta", 12), ("gamma", 11)]);
    assert_eq!(Kept::read(&record(), &before, &now).state, Health::Ready);
}
