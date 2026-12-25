use super::*;

#[test]
fn ocs_xml_turns_lists_into_elements() {
    let mut out = String::new();
    Envelope::write(
        "data",
        &json!({"a": [1, 2], "b": true, "c": "x<y"}),
        &mut out,
    );
    assert_eq!(
        out,
        "<data><a><element>1</element><element>2</element></a><b>1</b><c>x&lt;y</c></data>"
    );
    out.clear();
    Envelope::write("1st", &json!({"": null, "n": false}), &mut out);
    assert_eq!(out, "<element><element/><n>0</n></element>");
}

#[test]
fn the_first_version_hides_the_status_in_its_own_code() {
    let old = Envelope::of("/ocs/v1.php/cloud/user", "", None);
    let new = Envelope::of("/ocs/v2.php/cloud/user", "a=b&format=json", None);
    assert!(!old.json && new.json);
    assert!(Envelope::of("/", "", Some("application/json")).json);
    assert_eq!((old.http(404), new.http(404)), (200, 404));
    let code = |envelope: Envelope, status| {
        envelope.document(status, "", &Value::Null)["ocs"]["meta"]["statuscode"].clone()
    };
    assert_eq!(code(old, 200), 100);
    assert_eq!(code(old, 401), 997);
    assert_eq!(code(old, 500), 996);
    assert_eq!(code(new, 200), 200);
    let failed = old.document(404, "gone", &Value::Null);
    assert_eq!(failed["ocs"]["meta"]["status"], "failure");
    assert_eq!(failed["ocs"]["meta"]["message"], "gone");
    assert!(old
        .markup(200, "", &json!([]))
        .ends_with("<message>OK</message></meta><data></data></ocs>\n"));
}
