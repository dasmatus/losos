use super::*;

#[test]
fn every_box_has_a_folder_of_its_own() {
    let folder = |url: &str| Sandbox::folder(Path::new("/home/eva"), url);
    let boxes = Path::new("/home/eva/LosOS boxes");
    assert_eq!(folder("https://losos.local"), boxes.join("losos.local"));
    assert_eq!(folder("https://losos.local/"), boxes.join("losos.local"));
    assert_eq!(
        folder("https://192.168.1.5:8443"),
        boxes.join("192.168.1.5-8443")
    );
    assert_eq!(folder("https://[fd00::1]"), boxes.join("-fd00--1-"));
}
