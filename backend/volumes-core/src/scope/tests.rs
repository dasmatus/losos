use alloc::boxed::Box;
use alloc::string::{String, ToString as _};
use alloc::vec;
use alloc::vec::Vec;

use super::{Copies, Guest, Scope};
use crate::block::Version;
use crate::message::{Holder, Reply, Request};
use crate::record::Record;
use crate::state::State;

/// Whether the box said no and why.
fn refuses(answer: Result<Request, Box<Reply>>) -> bool {
    answer.is_err_and(|reply| matches!(*reply, Reply::Refused { .. }))
}

/// A box with these copies, the sealed ones marked, and room for more.
struct Shelf(Vec<(&'static str, bool)>, u64);

impl Copies for Shelf {
    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(there, _)| *there == name)
    }

    fn is_sealed(&self, name: &str) -> bool {
        self.0.contains(&(name, true))
    }

    fn spare(&self) -> u64 {
        self.1
    }
}

struct Made;

impl Made {
    fn record(name: &str, sealed: bool) -> Record {
        Record::build()
            .name(name.into())
            .id("1".into())
            .blocks(16)
            .boxes(vec!["a.local".into(), "b.local".into()])
            .sealed(sealed)
            .done()
    }

    fn commit(name: &str) -> Request {
        let volume = Holder::build()
            .name(name.into())
            .id("1".into())
            .writer("a.local".into())
            .epoch(1)
            .done();
        let (from, to) = (Version::new(1), Version::new(2));
        Request::Commit { volume, from, to }
    }

    fn names(reply: Reply) -> Vec<String> {
        let Reply::Volumes { records } = reply else {
            panic!("{reply:?}");
        };
        records.into_iter().map(|one| one.name().clone()).collect()
    }
}

#[test]
fn a_box_never_reaches_past_its_own_volumes() {
    let shelf = Shelf(
        vec![("notshared.db", true), ("pool.b.local.notshared.db", true)],
        1,
    );
    for pooled in [true, false] {
        let guest = Guest::new("a.local".into(), pooled);
        let find = Request::Find {
            name: "notshared.db".into(),
        };
        let filed = Request::Find {
            name: "pool.a.local.notshared.db".into(),
        };
        assert_eq!(guest.enter(find, &shelf), Ok(filed));
        let sly = Request::Find {
            name: "pool.b.local.notshared.db".into(),
        };
        assert_eq!(
            guest.enter(sly, &shelf),
            Err(Box::new(Reply::Found { state: None }))
        );
        let sly = Made::commit("pool.b.local.notshared.db");
        assert_eq!(guest.enter(sly, &shelf), Err(Box::new(Reply::Missing)));
    }
}

#[test]
fn an_open_volume_is_for_paired_boxes_only() {
    let shelf = Shelf(vec![("mesh.db", false)], 1);
    let paired = Guest::new("a.local".into(), false);
    let listed = Guest::new("a.local".into(), true);
    assert_eq!(
        paired.enter(Made::commit("mesh.db"), &shelf),
        Ok(Made::commit("mesh.db"))
    );
    let filed = Made::commit("pool.a.local.mesh.db");
    assert_eq!(listed.enter(Made::commit("mesh.db"), &shelf), Ok(filed));

    let open = || Request::Create {
        record: Made::record("mesh.new", false),
    };
    assert_eq!(paired.enter(open(), &shelf), Ok(open()));
    assert!(refuses(listed.enter(open(), &shelf)));
    let sealed = Request::Create {
        record: Made::record("mesh.new", true),
    };
    let filed = Request::Create {
        record: Made::record("pool.a.local.mesh.new", true),
    };
    assert_eq!(listed.enter(sealed.clone(), &shelf), Ok(filed.clone()));
    assert_eq!(paired.enter(sealed, &shelf), Ok(filed));
}

#[test]
fn a_box_is_told_of_its_own_volumes_under_their_own_names() {
    let all = || Reply::Volumes {
        records: vec![
            Made::record("mesh.db", false),
            Made::record("notshared.mine", true),
            Made::record("pool.a.local.notshared.db", true),
            Made::record("pool.b.local.notshared.db", true),
        ],
    };
    let listed = Guest::new("a.local".into(), true);
    assert_eq!(Made::names(listed.leave(all())), ["notshared.db"]);
    let paired = Guest::new("a.local".into(), false);
    assert_eq!(
        Made::names(paired.leave(all())),
        ["mesh.db", "notshared.db"]
    );

    let found = |name: &str| {
        let state = State::build()
            .record(Made::record(name, true))
            .version(Version::new(3))
            .epoch(1)
            .promised("a.local".into())
            .writer(None)
            .done();
        Reply::Found { state: Some(state) }
    };
    let own = listed.leave(found("pool.a.local.notshared.db"));
    assert_eq!(own, found("notshared.db"));
    let other = listed.leave(found("pool.b.local.notshared.db"));
    assert_eq!(other, Reply::Found { state: None });
}

#[test]
fn a_full_box_takes_no_more_of_others() {
    let shelf = Shelf(vec![("mesh.db", false)], 0);
    let listed = Guest::new("a.local".into(), true);
    let refused = listed.enter(Made::commit("notshared.db"), &shelf);
    assert!(refuses(refused));
    let find = Request::Find {
        name: "notshared.db".into(),
    };
    assert!(listed.enter(find, &shelf).is_ok(), "reading goes on");
    let paired = Guest::new("a.local".into(), false);
    assert!(paired.enter(Made::commit("mesh.db"), &shelf).is_ok());
}

#[test]
fn a_filed_name_tells_its_box() {
    let filed = Scope::of("kitchen.local", "mesh.db.local.old").expect("a name");
    assert_eq!(
        Scope::split(&filed),
        Some(("kitchen.local".to_string(), "mesh.db.local.old"))
    );
    assert_eq!(Scope::split("mesh.db"), None);
    for bad in ["", ".local", "a.b.local", "kitchen", "a/b.local"] {
        assert_eq!(Scope::of(bad, "db"), None, "{bad}");
    }
    let longest = Scope::of(
        &("k".repeat(63) + ".local"),
        &("notshared.".to_string() + &"n".repeat(128)),
    );
    assert!(Record::valid_name(&longest.expect("a name")));
}

#[test]
fn what_is_filed_as_another_boxs_is_sealed_whatever_its_record_says() {
    let guest = Guest::new("a.local".into(), false);
    let records = vec![Made::record("pool.a.local.notshared.db", false)];
    let told = guest.leave(Reply::Volumes { records });
    let records = vec![Made::record("notshared.db", true)];
    assert_eq!(told, Reply::Volumes { records });
}
