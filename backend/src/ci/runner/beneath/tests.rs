use super::Beneath;
use std::os::unix::fs::symlink;

/// A job plants links to the box's data; the runner follows none.
#[test]
fn a_planted_link_leads_nowhere() {
    let root = std::env::temp_dir().join(format!("losos-beneath-{}", std::process::id()));
    let outside = root.join("outside");
    let job = root.join("job");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::create_dir_all(job.join("steps")).unwrap();
    std::fs::write(outside.join("mail"), "secret").unwrap();
    symlink(outside.join("mail"), job.join("steps/log")).unwrap();
    symlink(&outside, job.join("away")).unwrap();
    let b = Beneath::new(&job);

    assert!(b.read(&job.join("steps/log")).is_err());
    assert!(b.write(&job.join("steps/log"), b"").is_err());
    assert!(b.set_mode(&job.join("steps/log"), 0o777).is_err());
    assert!(b.write(&job.join("away/done"), b"").is_err());
    assert!(b.create_dir_all(&job.join("away/steps/1")).is_err());
    assert!(b.read(&job.join("../outside/mail")).is_err());
    assert!(b.read(&outside.join("mail")).is_err());
    assert_eq!(
        std::fs::read_to_string(outside.join("mail")).unwrap(),
        "secret"
    );
    assert!(b.remove_dir_all(&outside).is_err());
    std::fs::create_dir_all(outside.join("kept")).unwrap();
    assert!(b.remove_dir_all(&job.join("away/kept")).is_err());
    let _ = b.remove_dir_all(&job.join("away"));
    assert!(outside.join("kept").exists() && outside.join("mail").exists());
    assert!(!outside.join("done").exists() && !outside.join("steps").exists());

    b.create_dir_all(&job.join("steps/2")).unwrap();
    b.write(&job.join("steps/2/run.sh"), b"true\n").unwrap();
    b.set_mode(&job.join("steps/2"), 0o777).unwrap();
    assert_eq!(
        b.read_to_string(&job.join("steps/2/run.sh")).unwrap(),
        "true\n"
    );
    b.remove_dir_all(&job.join("steps/2")).unwrap();
    assert!(!job.join("steps/2").exists());
    let _ = std::fs::remove_dir_all(root);
}
