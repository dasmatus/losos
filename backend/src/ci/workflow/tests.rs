//! Tests of `workflow`: the YAML and the archive.

use super::*;

#[test]
fn yaml_is_read_and_its_errors_name_the_file() {
    let wf = parse(
        "ci.yml",
        "on: push\nenv:\n  1: 2.0\n  true: x\njobs:\n  a:\n    runs-on: x\n    steps: [{run: x}]\n",
    )
    .unwrap();
    assert_eq!(*wf.name(), "ci.yml");
    assert_eq!(wf.doc()["env"], json!({ "1": 2.0, "true": "x" }));
    assert!(parse("a.yml", "on: [push\n")
        .unwrap_err()
        .starts_with("a.yml: "));
    assert_eq!(
        parse("a.yml", "[]").unwrap_err(),
        "a.yml: a workflow is a mapping"
    );
}

#[test]
fn workflows_come_out_of_the_archive() {
    use std::io::Write;
    let mut tar = tar::Builder::new(Vec::new());
    for (path, body) in [
        (".github/workflows/ci.yml", "on: push"),
        (".github/workflows/sub/x.yml", "nope"),
        ("README.md", "hi"),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append_data(&mut header, path, body.as_bytes()).unwrap();
    }
    let raw = tar.into_inner().unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&raw).unwrap();
    let files = files_in_archive(&gz.finish().unwrap()).unwrap();
    assert_eq!(
        files,
        vec![(
            ".github/workflows/ci.yml".to_string(),
            "on: push".to_string()
        )]
    );
}
