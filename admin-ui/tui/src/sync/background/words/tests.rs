use std::collections::HashMap;
use std::path::Path;

use super::*;

fn background() -> Background {
    let env = HashMap::from([("HOME".to_string(), "/home/eva".to_string())]);
    let program = Path::new("/home/eva/my \"bin\"/losos");
    let arguments = ["sync", "--watch", "--host", "https://a.local/%h?x=1&y"];
    Background::new("https://a.local", program, &arguments, &env).unwrap()
}

#[test]
fn the_unit_quotes_what_systemd_reads() {
    let unit = background().unit();
    assert!(unit.contains(
        "ExecStart=\"/home/eva/my \\\"bin\\\"/losos\" \"sync\" \"--watch\" \
             \"--host\" \"https://a.local/%%h?x=1&y\"\n"
    ));
}

#[test]
fn the_agent_is_xml_and_each_box_has_its_own() {
    let agent = background().agent();
    assert!(agent.contains("<string>https://a.local/%h?x=1&amp;y</string>"));
    let env = HashMap::from([("HOME".to_string(), "/home/eva".to_string())]);
    let other = Background::new("https://b.local", Path::new("/x"), &[], &env).unwrap();
    assert_ne!(other.name, background().name);
    assert!(!other.is_on());
}
