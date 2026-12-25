//! What a box deletes because others said so: never a copy that is mounted,
//! and never one it was only told of under another name.

use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::placing::Places;
use losos_volumes::record::Record;
use losos_volumes::relay::Hivemind;

use crate::hive::Hive;

struct Vote;

impl Vote {
    fn ask(hive: &Hive, at: usize, asked: Request) -> Reply {
        hive.mesh().hosts()[at]
            .shelf()
            .answer("box2", asked.into())
            .into_head()
    }

    fn copy(hive: &Hive, at: usize) -> Option<Record> {
        let name = "mesh.db".to_string();
        match Self::ask(hive, at, Request::Find { name }) {
            Reply::Found { state } => state.map(losos_volumes::state::State::into_record),
            other => panic!("{other:?}"),
        }
    }

    fn remove(record: &Record, name: &str) -> Request {
        let volume = Holder::build()
            .name(name.into())
            .id(record.id().clone())
            .writer("box2".into())
            .epoch(0)
            .done();
        Request::Remove { volume }
    }

    /// box0 has the volume mounted: its copy is promised to it.
    fn mount(hive: &Hive, record: &Record) {
        let volume = Holder::build()
            .name(record.name().clone())
            .id(record.id().clone())
            .writer("box0".into())
            .epoch(1)
            .done();
        let promise = Request::Promise { volume, over: 0 };
        let told = hive.mesh().hosts()[0]
            .shelf()
            .answer("box0", promise.into());
        assert!(matches!(*told.head(), Reply::Done { .. }), "{told:?}");
    }

    async fn tidy(hive: &Hive) {
        let places = Places::look(Hivemind::new(hive.run().join("hive.sock"))).await;
        places.expect("box0 answers").tidy().await;
    }
}

#[tokio::test]
async fn a_second_volume_with_the_same_id_deletes_nothing() {
    let hive = Hive::new(3);
    hive.create("mesh", "3").await.expect("made");
    let real = Vote::copy(&hive, 0).expect("a copy");
    let second = real
        .clone()
        .with_name("mesh.zz".into())
        .with_boxes(vec!["box2".into()]);
    for at in [0, 1] {
        let record = second.clone();
        let made = Vote::ask(&hive, at, Request::Create { record });
        assert!(matches!(made, Reply::Refused { .. }), "{made:?}");
        let told = Vote::ask(&hive, at, Vote::remove(&real, "mesh.zz"));
        assert!(matches!(told, Reply::Refused { .. }), "{told:?}");
    }
    *hive.lie().lock().expect("lie") = Some(real.clone());
    Vote::tidy(&hive).await;
    for at in [0, 1] {
        assert_eq!(Vote::copy(&hive, at).as_ref(), Some(&real));
    }
}

/// box1 deleted its copy and box2 says it did: most boxes say the volume is
/// gone. The box that has it mounted keeps it until it is let go of.
#[tokio::test]
async fn a_mounted_copy_outlives_a_vote_to_delete_it() {
    let hive = Hive::new(3);
    hive.create("mesh", "3").await.expect("made");
    let real = Vote::copy(&hive, 0).expect("a copy");
    Vote::mount(&hive, &real);
    for at in [1, 2] {
        let told = Vote::ask(&hive, at, Vote::remove(&real, "mesh.db"));
        assert!(matches!(told, Reply::Done { .. }), "{told:?}");
    }
    Vote::tidy(&hive).await;
    assert_eq!(Vote::copy(&hive, 0).as_ref(), Some(&real), "mounted");

    let volume = Holder::build()
        .name(real.name().clone())
        .id(real.id().clone())
        .writer("box0".into())
        .epoch(1)
        .done();
    let host = &hive.mesh().hosts()[0];
    let told = host
        .shelf()
        .answer("box0", Request::Release { volume }.into());
    assert!(matches!(*told.head(), Reply::Done { .. }), "{told:?}");
    Vote::tidy(&hive).await;
    assert_eq!(Vote::copy(&hive, 0), None, "a leftover once let go of");
}
