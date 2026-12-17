//! Tests of `files`.

use super::*;

fn tmp() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "losos-files-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(d.join("state")).unwrap();
    d
}

fn roots(base: &Path) -> Vec<FileRoot> {
    vec![
        FileRoot {
            path: format!("{}/state", base.display()),
            access: Access::Rw,
            chown: vec![],
        },
        FileRoot {
            path: format!("{}/state/sealed", base.display()),
            access: Access::Ro,
            chown: vec![],
        },
        FileRoot {
            path: format!("{}/one.json", base.display()),
            access: Access::Rw,
            chown: vec![],
        },
    ]
}

fn opts() -> WriteOptions {
    WriteOptions {
        mode: Some(0o600),
        owner: None,
        create_dirs: true,
    }
}

#[test]
fn files_inside_a_root_are_read_and_written() {
    let base = tmp();
    let r = roots(&base);
    let p = format!("{}/state/a/b.json", base.display());
    write(&r, &p, b"{}", &opts()).unwrap();
    assert_eq!(read(&r, &p).unwrap(), b"{}");
    let m = stat(&r, &p).unwrap();
    assert_eq!(m.mode, 0o600);
    assert_eq!(m.kind, Kind::File);
    append(&r, &p, b"x").unwrap();
    assert_eq!(read_tail(&r, &p, 2).unwrap(), b"}x");
    let names: Vec<String> = read_dir(&r, &format!("{}/state/a", base.display()))
        .unwrap()
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(names, ["b.json"]);
    let one = format!("{}/one.json", base.display());
    write(&r, &one, b"1", &opts()).unwrap();
    remove(&r, &one).unwrap();
    assert!(matches!(remove(&r, &one), Err(Error::NotFound)));
    assert!(matches!(read(&r, &one), Err(Error::NotFound)));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn paths_outside_the_roots_are_denied() {
    let base = tmp();
    let r = roots(&base);
    let b = base.display();
    for bad in [
        "/etc/shadow".to_string(),
        format!("{b}/stateful/x"),
        format!("{b}/state/../one.json"),
        format!("{b}/state//x"),
        format!("{b}/one.json/x"),
        format!("{b}/two.json"),
        "relative".to_string(),
    ] {
        assert!(
            matches!(read(&r, &bad), Err(Error::Denied(_))),
            "{bad} should be denied"
        );
    }
    // A narrower ro root inside an rw one holds.
    assert!(matches!(
        write(&r, &format!("{b}/state/sealed/x"), b"", &opts()),
        Err(Error::Denied(_))
    ));
    // Handing a file to someone needs the root's say-so.
    let with_owner = WriteOptions {
        owner: Some(1000),
        ..opts()
    };
    assert!(matches!(
        write(&r, &format!("{b}/state/x"), b"", &with_owner),
        Err(Error::Denied(_))
    ));
    // A root itself stays.
    assert!(matches!(
        remove_tree(&r, &format!("{b}/state")),
        Err(Error::Denied(_))
    ));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn a_symlink_below_a_root_is_not_followed() {
    let base = tmp();
    let r = roots(&base);
    std::fs::create_dir_all(base.join("state")).unwrap();
    std::fs::write(base.join("secret"), "s").unwrap();
    std::os::unix::fs::symlink(base.join("secret"), base.join("state/link")).unwrap();
    std::os::unix::fs::symlink(&base, base.join("state/dir")).unwrap();
    let b = base.display();
    assert!(matches!(
        read(&r, &format!("{b}/state/link")),
        Err(Error::Denied(_))
    ));
    assert!(matches!(
        read(&r, &format!("{b}/state/dir/secret")),
        Err(Error::Denied(_))
    ));
    assert!(matches!(
        write(&r, &format!("{b}/state/link"), b"x", &opts()),
        Err(Error::Denied(_))
    ));
    assert_eq!(std::fs::read_to_string(base.join("secret")).unwrap(), "s");
    std::fs::remove_dir_all(&base).ok();
}
