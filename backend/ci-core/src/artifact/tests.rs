use super::{Artifact, Limit, Missing};
use alloc::string::ToString;
use alloc::vec::Vec;

#[test]
fn names_that_leave_the_job_directory_are_refused() {
    for name in [
        "", ".", "..", "../x", "a/b", "a\\b", ".hidden", "a\0b", "/etc",
    ] {
        assert!(!Artifact::valid_name(name), "{name:?} passed");
    }
    assert!(Artifact::valid_name("build-out_1.2"));
}

#[test]
fn a_run_keeps_each_name_once_and_a_job_only_so_many() {
    let kept = |job, name: &str| Artifact {
        job,
        name: name.to_string(),
        size: 1,
    };
    let taken: Vec<Artifact> = (0..Limit::PerJob.get())
        .map(|n| kept(7, &alloc::format!("out-{n}")))
        .collect();
    let refused = |job, name, size| Artifact::admit(job, name, size, &taken).unwrap_err();
    assert_eq!(
        refused(8, "out-1", 1),
        "the run already has an artifact named out-1"
    );
    assert_eq!(refused(7, "new", 1), "a job keeps at most 16 artifacts");
    assert_eq!(
        refused(8, "new", Limit::Bytes.get() + 1),
        "new is over 24 MiB"
    );
    assert_eq!(
        Artifact::admit(8, "new", Limit::Bytes.get(), &taken),
        Ok(())
    );
}

#[test]
fn a_file_is_named_after_its_artifact() {
    assert_eq!(Artifact::of_file(&Artifact::file("site")), Some("site"));
    assert_eq!(Artifact::of_file(".site.part"), None);
    assert_eq!(Artifact::of_file(".x.tar.gz"), None);
}

#[test]
fn an_unknown_word_only_warns() {
    assert_eq!(Missing::parse("error"), Missing::Error);
    assert_eq!(Missing::parse("ignore"), Missing::Ignore);
    assert_eq!(Missing::parse(""), Missing::Warn);
}
