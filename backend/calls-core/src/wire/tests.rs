//! The wire messages keep the shape the page reads.

use std::vec;

use super::*;

#[test]
fn messages_have_the_documented_shape() {
    let m: ClientMsg = serde_json::from_str(r#"{"type":"join","call":"c","device":"D"}"#).unwrap();
    assert!(matches!(m, ClientMsg::Join { ref device, agent: false, .. } if device == "D"));
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"join","call":"c","device":"D","agent":true}"#).unwrap();
    assert!(matches!(m, ClientMsg::Join { agent: true, .. }));
    let m: ClientMsg = serde_json::from_str(r#"{"type":"screen","on":true}"#).unwrap();
    assert!(matches!(m, ClientMsg::Screen { on: true }));
    let m: ClientMsg = serde_json::from_str(r#"{"type":"leave"}"#).unwrap();
    assert!(matches!(m, ClientMsg::Leave));
    assert!(serde_json::from_str::<ClientMsg>(r#"{"type":"offer","sdp":"x","more":1}"#).is_err());

    let s = serde_json::to_string(&ServerMsg::Joined {
        you: 3,
        video: true,
        members: vec![MemberInfo {
            guest: None,
            pid: 3,
            user: "@m:b".into(),
            device: "D".into(),
            screen: false,
            agent: false,
        }],
    })
    .unwrap();
    assert_eq!(
        s,
        r#"{"type":"joined","you":3,"video":true,"members":[{"pid":3,"user":"@m:b","device":"D"}]}"#
    );
    let s = serde_json::to_string(&ServerMsg::Members {
        members: vec![MemberInfo {
            guest: None,
            pid: 4,
            user: "@e:b".into(),
            device: "E".into(),
            screen: true,
            agent: false,
        }],
        live: None,
    })
    .unwrap();
    assert_eq!(
        s,
        r#"{"type":"members","members":[{"pid":4,"user":"@e:b","device":"E","screen":true}],"live":null}"#
    );
    let s = serde_json::to_string(&ServerMsg::Left { last: true }).unwrap();
    assert_eq!(s, r#"{"type":"left","last":true}"#);
    assert_eq!(StreamId::of(12, false), "p12");
    assert_eq!(StreamId::of(12, true), "p12-screen");
}
