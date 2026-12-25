use super::*;

#[test]
fn a_folder_goes_up_and_comes_back_down() {
    let root = std::env::temp_dir().join(format!("losos-ci-art-{}", std::process::id()));
    let dirs = Dirs::new(&root).unwrap();
    std::fs::create_dir_all(dirs.workspace().join("dist/sub")).unwrap();
    std::fs::write(dirs.workspace().join("dist/site.html"), "hi").unwrap();
    std::fs::write(dirs.workspace().join("dist/sub/a.txt"), "a").unwrap();
    let t = Transfer {
        dirs: &dirs,
        inside_workspace: "/github/workspace",
    };
    assert!(t.pack("../etc", Missing::Error).is_err());
    assert!(t.pack("nothing-here", Missing::Warn).unwrap().is_none());
    let data = t
        .pack("/github/workspace/dist", Missing::Error)
        .unwrap()
        .unwrap();
    std::fs::write(dirs.artifacts().join("site.tar.gz"), data).unwrap();
    assert_eq!(t.unpack("site", "out").unwrap(), ["site"]);
    let got = std::fs::read_to_string(dirs.workspace().join("out/sub/a.txt")).unwrap();
    assert_eq!(got, "a");
    assert!(dirs.workspace().join("out/site.html").is_file());
    assert_eq!(t.unpack("", "all").unwrap(), ["site"]);
    assert!(dirs.workspace().join("all/site/site.html").is_file());
    assert!(t.unpack("other", "").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_planted_link_packs_and_unpacks_nothing_of_the_box() {
    use std::os::unix::fs::symlink;
    // Everything in a packed artifact, names and bytes alike, as text.
    let contents = |data: &[u8]| {
        let mut text = String::new();
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(data));
        for entry in tar.entries().unwrap() {
            let mut entry = entry.unwrap();
            text.push_str(&entry.path().unwrap().to_string_lossy());
            std::io::Read::read_to_string(&mut entry, &mut text).unwrap();
        }
        text
    };
    let base = std::env::temp_dir().join(format!("losos-ci-art-link-{}", std::process::id()));
    let (root, outside) = (base.join("job"), base.join("box-data"));
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("mail"), "the box's mail").unwrap();
    let dirs = Dirs::new(&root).unwrap();
    std::fs::create_dir_all(dirs.workspace().join("dist")).unwrap();
    std::fs::write(dirs.workspace().join("dist/site.html"), "hi").unwrap();
    symlink(&outside, dirs.workspace().join("dist/data")).unwrap();
    symlink(&outside, dirs.workspace().join("leak")).unwrap();
    let t = Transfer {
        dirs: &dirs,
        inside_workspace: "/github/workspace",
    };
    // A link is kept as a link, never read through.
    let data = t.pack("dist", Missing::Error).unwrap().unwrap();
    assert!(!contents(&data).contains("the box's mail"));
    let data = t.pack("leak", Missing::Error).unwrap().unwrap();
    assert!(!contents(&data).contains("the box's mail"));
    assert!(t.pack("leak/*", Missing::Error).is_err());
    // Unpacking into a link, or over one, writes nothing outside.
    let site = t.pack("dist/site.html", Missing::Error).unwrap().unwrap();
    std::fs::write(dirs.artifacts().join("site.tar.gz"), &site).unwrap();
    assert!(t.unpack("site", "leak").is_err());
    assert!(t.unpack("site", "leak/x").is_err());
    let names: Vec<_> = std::fs::read_dir(&outside)
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(names, ["mail"]);
    let _ = std::fs::remove_dir_all(base);
}
