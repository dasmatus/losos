use super::*;

#[test]
fn the_version_is_the_same_wherever_it_is_said() {
    let server = Discovery { product: "Box" };
    let status = server.status();
    assert_eq!(status["version"], "34.0.4.1");
    assert_eq!(status["versionstring"], "34.0.4");
    assert_eq!(status["productname"], "Box");
    let can = server.capabilities();
    assert_eq!(can["version"]["string"], "34.0.4");
    assert_eq!(can["version"]["major"], 34);
    assert_eq!(can["capabilities"]["theming"]["name"], "Box");
    assert_eq!(
        can["capabilities"]["files_sharing"]["api_enabled"],
        json!(false)
    );
}
