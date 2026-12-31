//! A paired box that says what is not so: it costs nobody a copy, and does
//! not change the picture of anyone else's volumes.

use losos_volumes::kept::Health;
use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::placing::Places;
use losos_volumes::record::Record;
use losos_volumes::relay::Hivemind;
use losos_volumes::survey::Survey;
use serde_json::json;

use crate::hive::Hive;

struct Told;

impl Told {
    /// The copy of the mesh's `db` on box `at`.
    fn copy(hive: &Hive, at: usize) -> Option<Record> {
        let name = "mesh.db".to_string();
        let host = &hive.mesh().hosts()[at];
        match host
            .shelf()
            .answer("box0", Request::Find { name }.into())
            .into_head()
        {
            Reply::Found { state } => state.map(losos_volumes::state::State::into_record),
            other => panic!("{other:?}"),
        }
    }

    async fn survey(hive: &Hive) -> Survey {
        let places = Places::look(Hivemind::new(hive.run().join("hive.sock"))).await;
        places.expect("box0 answers").survey().await
    }

    fn on(real: &Record, boxes: &[&str]) -> Record {
        real.clone()
            .with_boxes(boxes.iter().map(|name| (*name).to_string()).collect())
    }
}

#[tokio::test]
async fn one_box_cannot_have_the_others_copies_deleted() {
    let hive = Hive::new(3);
    hive.create("mesh", "3").await.expect("made");
    let real = Told::copy(&hive, 0).expect("a copy");
    for boxes in [
        &["box2", "box2", "box2", "box0", "box1"][..],
        &["box0", "box2"],
        &["box2"],
    ] {
        *hive.lie().lock().expect("lie") = Some(Told::on(&real, boxes));
        let _ = hive.call("mesh", "Get", &json!({ "Name": "db" })).await;
        for at in [0, 1] {
            assert_eq!(Told::copy(&hive, at).as_ref(), Some(&real), "{boxes:?}");
        }
    }
}

/// A box notes a delete it was told of. The last box tells it of one under
/// a name that box does not have, so the copy it has stays.
#[tokio::test]
async fn a_delete_noted_on_the_side_deletes_no_copy() {
    let hive = Hive::new(3);
    hive.create("mesh", "3").await.expect("made");
    let real = Told::copy(&hive, 0).expect("a copy");
    let volume = |name: &str, writer: &str, epoch| {
        Holder::build()
            .name(name.into())
            .id(real.id().clone())
            .writer(writer.into())
            .epoch(epoch)
            .done()
    };
    for host in hive.mesh().hosts() {
        let promise = Request::Promise {
            volume: volume("mesh.db", "box0", 1),
            over: 0,
        };
        let promised = host.shelf().answer("box0", promise.into()).into_head();
        assert!(matches!(promised, Reply::Done { .. }), "{promised:?}");
        let remove = Request::Remove {
            volume: volume("nope", "box2", 0),
        };
        let told = host.shelf().answer("box2", remove.into()).into_head();
        assert!(matches!(told, Reply::Refused { .. }), "{told:?}");
    }
    let places = Places::look(Hivemind::new(hive.run().join("hive.sock"))).await;
    places.expect("box0 answers").tidy().await;
    *hive.lie().lock().expect("lie") = Some(Told::on(&real, &["box0", "box1", "box2"]));
    let _ = hive.call("mesh", "Get", &json!({ "Name": "db" })).await;
    for at in [0, 1] {
        assert_eq!(Told::copy(&hive, at).as_ref(), Some(&real));
    }
}

/// One note and one lie are a majority of three.
#[tokio::test]
async fn a_made_up_record_reaches_no_box_that_did_not_tell_it() {
    let hive = Hive::new(3);
    hive.create("mesh", "2").await.expect("made");
    let real = Told::copy(&hive, 0).expect("a copy");
    let gone = Request::Remove {
        volume: Holder::build()
            .name(real.name().clone())
            .id(real.id().clone())
            .writer("box2".into())
            .epoch(0)
            .done(),
    };
    // box1 lost its copy for real, so it has the note; box0 has not.
    let told = hive.mesh().hosts()[1]
        .shelf()
        .answer("box2", gone.into())
        .into_head();
    assert!(matches!(told, Reply::Done { .. }), "{told:?}");
    *hive.lie().lock().expect("lie") = Some(Told::on(&real, &["box0", "box1", "box2"]));
    let _ = hive.call("mesh", "Get", &json!({ "Name": "db" })).await;
    assert_eq!(Told::copy(&hive, 0), Some(real));
}

#[tokio::test]
async fn a_box_with_a_new_name_still_tells_of_its_old_copies() {
    let hive = Hive::new(2);
    let record = Record::build()
        .name("mesh.old".into())
        .id("old".into())
        .blocks(16)
        .boxes(["before", "box1"].map(String::from).to_vec())
        .sealed(false)
        .done();
    let made = hive.mesh().hosts()[0]
        .shelf()
        .answer("box0", Request::Create { record }.into());
    assert!(matches!(*made.head(), Reply::Done { .. }), "{made:?}");
    let volumes = Told::survey(&hive).await.into_volumes();
    assert_eq!(volumes.len(), 1);
    assert_eq!(volumes[0].state(), Health::Stalled);
}

#[tokio::test]
async fn one_box_cannot_hide_anothers_volume() {
    let hive = Hive::new(3);
    hive.create("mesh", "2").await.expect("made");
    let real = Told::copy(&hive, 0).expect("a copy");
    let mut lie = Told::on(&real, &["box2"]);
    lie.set_name("mesh.zzz".into());
    *hive.lie().lock().expect("lie") = Some(lie);
    let volumes = Told::survey(&hive).await.into_volumes();
    let db = volumes.iter().find(|volume| *volume.name() == "db");
    assert_eq!(db.expect("still there").state(), Health::Ready);
}

#[tokio::test]
async fn a_volume_on_boxes_this_one_does_not_know_is_not_called_stalled() {
    let hive = Hive::new(3);
    let far = Record::build()
        .name("mesh.far".into())
        .id("far".into())
        .blocks(16)
        .boxes(["box2", "far1", "far2"].map(String::from).to_vec())
        .sealed(false)
        .done();
    *hive.lie().lock().expect("lie") = Some(far);
    let survey = Told::survey(&hive).await;
    assert_eq!(*survey.volumes(), []);
    assert_eq!(survey.state(), Health::Ready);
}
