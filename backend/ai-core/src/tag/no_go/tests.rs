use super::*;

#[test]
fn no_gos_cover_the_verbs_the_prompt_carries() {
    assert_eq!(NoGo::covering("sudo ls", None), Some(NoGo::Escalate));
    assert_eq!(NoGo::covering("DAS root shell", None), Some(NoGo::Escalate));
    assert_eq!(NoGo::covering("market-order", None), Some(NoGo::Trade));
    assert_eq!(NoGo::covering("storage-order", None), Some(NoGo::Trade));
    let write = |path| NoGo::covering("fs-write", Some(path));
    assert_eq!(
        write("/home/notshared/data/plan.md"),
        Some(NoGo::TouchNotShared)
    );
    assert_eq!(write("/home/notshared2/x"), None);
    assert_eq!(write("/home/eva/data/notes.md"), None);
    assert_eq!(NoGo::covering("search", None), None);
}
