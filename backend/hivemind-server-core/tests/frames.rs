//! A frame survives its own encoding, and a frame that would name a
//! folder or a file outside its own is refused.

use losos_hivemind::ObjectId;
use losos_hivemind_server_core::frames::Frame;

#[test]
fn every_frame_round_trips() {
    let person = "ab12".to_string();
    for frame in [
        Frame::Head {
            person: person.clone(),
            head: vec![1, 2, 3],
        },
        Frame::Want {
            person: person.clone(),
            ids: vec![ObjectId::new([4; 32])],
        },
        Frame::Objects {
            person: person.clone(),
            objects: vec![(ObjectId::new([5; 32]), vec![6; 40])],
        },
        Frame::Drop {
            person: person.clone(),
        },
        Frame::Ask { person },
        Frame::Cert {
            name: "a.losos.cfd".into(),
            chain: vec![7; 9],
            key: vec![8; 5],
        },
    ] {
        assert_eq!(Frame::decode(&frame.encode()), Ok(frame));
    }
}

#[test]
fn a_short_frame_is_refused() {
    let mut bytes = Frame::Drop {
        person: "ab".into(),
    }
    .encode();
    bytes.pop();
    assert!(Frame::decode(&bytes).is_err());
}

#[test]
fn a_person_id_that_names_another_folder_is_refused() {
    for person in ["", "..", "../x", "AB12", "ab/12", &"a".repeat(65)] {
        let bytes = Frame::Drop {
            person: person.into(),
        }
        .encode();
        assert!(Frame::decode(&bytes).is_err(), "{person:?}");
    }
}

#[test]
fn a_certificate_for_a_name_that_is_not_a_host_is_refused() {
    for name in ["", ".", "a..b", "-a.b", "a-.b", "A.b", "a/b", "../x", "a b"] {
        let bytes = Frame::Cert {
            name: name.into(),
            chain: vec![1],
            key: vec![2],
        }
        .encode();
        assert!(Frame::decode(&bytes).is_err(), "{name:?}");
    }
}
