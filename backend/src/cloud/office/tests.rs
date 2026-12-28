use super::*;
use crate::cloud::Config;

fn files() -> (tempfile::TempDir, CloudFiles, Entry) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Arc::new(Cloud::open(dir.path(), Config::default()).unwrap());
    cloud.store.ensure_home("matus").unwrap();
    cloud.store.mkdir("matus", "Trips").unwrap();
    let e = cloud
        .store
        .write_bytes("matus", "Trips/Plan.docx", b"one")
        .unwrap()
        .entry()
        .clone();
    (dir, CloudFiles { cloud }, e)
}

#[test]
fn a_file_is_its_owners_by_id_and_nobody_elses() {
    let (_dir, files, e) = files();
    let id = e.id().to_string();
    let info = files.stat("matus", &id).unwrap();
    assert_eq!(*info.name(), "Plan.docx");
    assert_eq!(files.stat("eva", &id), Err(StoreError::NotFound));
}

fn xz_available() -> bool {
    std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_ok()
}

#[test]
fn convert_plain_pulls_in_sibling_image_and_leaves_original_untouched() {
    if !xz_available() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let cloud = Arc::new(Cloud::open(dir.path(), Config::default()).unwrap());
    cloud.store.ensure_home("matus").unwrap();
    cloud.store.mkdir("matus", "Trips").unwrap();
    let original = "# Trip\n\n<img src=\"tent.png\"/>\n";
    let e = cloud
        .store
        .write_bytes("matus", "Trips/X.paper", original.as_bytes())
        .unwrap()
        .entry()
        .clone();
    cloud
        .store
        .write_bytes("matus", "Trips/tent.png", b"PNGDATA")
        .unwrap();
    let files = CloudFiles { cloud };
    let id = e.id().to_string();
    let (new_id, info) = convert_plain(&files, "matus", &id).unwrap();
    assert_eq!(*info.name(), "X.paperx");
    // A sibling image is pulled in.
    let created = files.read("matus", &new_id).unwrap();
    let package = crate::office::archive::unpack(&created).unwrap();
    assert!(
        package
            .media()
            .iter()
            .any(|(n, d)| n == "tent.png" && d.as_slice() == b"PNGDATA"),
        "{package:?}"
    );
    // The document is unchanged.
    assert_eq!(*package.document(), original);
    // The original is untouched.
    assert_eq!(files.read("matus", &id).unwrap(), original.as_bytes());
}

#[test]
fn convert_plain_refuses_non_plain() {
    let (_dir, files, e) = files();
    // `Plan.docx` is not a plain `.paper`/`.slides`/`.tmplt`.
    let id = e.id().to_string();
    assert!(matches!(
        convert_plain(&files, "matus", &id),
        Err(ConvertError::Unsupported)
    ));
}
