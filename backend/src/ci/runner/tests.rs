//! Tests of `runner`.

use super::*;

#[test]
fn chunks_and_images() {
    let buf = Mutex::new("é".repeat(MAX_CHUNK));
    let first = take_chunk(&buf);
    assert!(first.len() <= MAX_CHUNK);
    assert_eq!(first.len() + take_chunk(&buf).len(), MAX_CHUNK * 2);
    let cfg = Config {
        socket: PathBuf::new(),
        work: PathBuf::new(),
        name: "b".into(),
        sandbox: "host".into(),
        default_image: "losos-ci-base".into(),
        pm: None,
        images: [(
            "ubuntu-latest".to_string(),
            "docker.io/library/ubuntu:24.04".to_string(),
        )]
        .into_iter()
        .collect(),
        limits: Limits {
            memory: "2g".into(),
            cpus: "1".into(),
        },
        node: None,
    };
    assert_eq!(
        image_for(&cfg, &json!({ "runsOn": ["ubuntu-latest"] })),
        "docker.io/library/ubuntu:24.04"
    );
    assert_eq!(
        image_for(&cfg, &json!({ "runsOn": ["self-hosted"] })),
        "losos-ci-base"
    );
    assert_eq!(
        image_for(&cfg, &json!({ "container": "node:20", "runsOn": [] })),
        "node:20"
    );
    assert_eq!(
        image_for(&cfg, &json!({ "container": { "image": "x:1" } })),
        "x:1"
    );
}

#[test]
fn unpacking_refuses_escapes() {
    let mut raw = Vec::new();
    {
        let gz = flate2::write::GzEncoder::new(&mut raw, flate2::Compression::fast());
        let mut tar = tar::Builder::new(gz);
        let mut h = tar::Header::new_gnu();
        h.set_size(2);
        h.set_mode(0o644);
        // Header::set_path refuses `..`, so write the name by hand.
        let name = b"top/../../evil";
        h.as_old_mut().name[..name.len()].copy_from_slice(name);
        h.set_cksum();
        tar.append(&h, &b"hi"[..]).unwrap();
        tar.into_inner().unwrap().finish().unwrap();
    }
    let dir = std::env::temp_dir().join(format!("losos-ci-unpack-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let jail = beneath::Beneath::new(&dir);
    assert!(jail.unpack(&raw, &dir, true).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
