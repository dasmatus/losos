use alloc::string::String;

use super::Call;

#[test]
fn a_call_is_read_with_any_body_docker_sends() {
    for empty in ["", "null", "{}"] {
        assert_eq!(Call::read(empty.as_bytes()).name, "", "{empty}");
    }
    let given = Call::read(br#"{"Name":"db","ID":"a1","Opts":{"size":"1G"},"New":1}"#);
    assert_eq!((given.name.as_str(), given.id.as_str()), ("db", "a1"));
    let opts = given.opts.expect("options");
    assert_eq!(opts.get("size").map(String::as_str), Some("1G"));
}
