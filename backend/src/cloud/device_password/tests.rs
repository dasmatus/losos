use super::*;

#[test]
fn a_computer_set_up_again_keeps_one_entry() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let auth = Auth::new(&store).unwrap();
    let mint = |login: &str, agent: &str| auth.device_password(&store, login, agent).unwrap();
    mint("eva", "LosOS on windows-desktop");
    mint("eva", "LosOS on laptop");
    mint("ada", "LosOS on laptop");
    let (last, _) = mint("eva", "LosOS on laptop");
    let kept = Auth::app_passwords(&store, "eva").unwrap();
    let mut names: Vec<&str> = kept.iter().map(|d| d.name().as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["LosOS on laptop", "LosOS on windows-desktop"]);
    assert!(kept.iter().any(|d| d.id() == last));
    assert_eq!(Auth::app_passwords(&store, "ada").unwrap().len(), 1);
}

#[test]
fn two_phones_that_say_the_same_both_stay() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let auth = Auth::new(&store).unwrap();
    for _ in 0..2 {
        let agent = "Mozilla/5.0 (Android) sync";
        auth.device_password(&store, "eva", agent).unwrap();
    }
    assert_eq!(Auth::app_passwords(&store, "eva").unwrap().len(), 2);
}
