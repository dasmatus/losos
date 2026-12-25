use super::*;

#[test]
fn a_file_that_forgot_the_struture_comes_back_to_it() {
    let path = std::env::temp_dir().join("losos-tag-forget.json");
    std::fs::write(&path, b"{}").unwrap();
    let tag = Tag::new(path.clone());
    let state = tag.state();
    assert!(state.skills().iter().any(|s| *s.slug() == "find"));
    assert!(state.assistants().iter().any(|a| *a.slug() == "losos-tag"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_forgotten_builtin_comes_back_too() {
    let path = std::env::temp_dir().join("losos-tag-nobuiltin.json");
    std::fs::write(&path, br#"{"skills":[],"assistants":[]}"#).unwrap();
    let tag = Tag::new(path.clone());
    let state = tag.state();
    assert!(state.skills().iter().any(|s| *s.slug() == "find"));
    assert!(state.assistants().iter().any(|a| *a.slug() == "losos-tag"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn an_edit_is_in_the_file_and_a_refused_one_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tag.json");
    let tag = Tag::new(path.clone());
    tag.put_clearance("eva", Visibility::Private);
    let area = Area::build()
        .kind("photos".into())
        .owner("eva".into())
        .reference("x".into())
        .level(Visibility::Private)
        .done();
    assert!(tag.put_area("eva", true, area).is_err());
    assert_eq!(Tag::new(path).state(), tag.state());
    assert_eq!(*tag.state().areas(), [] as [Area; 0]);
}

#[test]
fn the_searchs_own_hits_reach_the_rules() {
    let dir = tempfile::tempdir().unwrap();
    let tag = Tag::new(dir.path().join("tag.json"));
    let cloud = CloudHit::new("garden/plan.md".into(), vec!["a".into()]);
    let git = GitHit::build()
        .owner("eva".into())
        .repo("wallet".into())
        .branch("main".into())
        .path("spend.rs".into())
        .line(1)
        .snippet(vec!["b".into()])
        .done();
    let eva = Reader::default().with_name("eva".into()).with_owner(true);
    let hits = tag.search(&eva, Visibility::Internal, &[cloud], &[git], vec![], vec![]);
    let named = |hit: &SearchHit| (hit.path().clone(), hit.snippet().concat());
    let hits: Vec<(String, String)> = hits.iter().map(named).collect();
    assert_eq!(
        hits,
        [
            ("garden/plan.md".to_string(), "a".to_string()),
            ("eva/wallet:spend.rs".into(), "b".into()),
        ]
    );
}
