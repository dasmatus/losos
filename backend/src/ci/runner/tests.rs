//! Tests of `runner`.

use super::*;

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
