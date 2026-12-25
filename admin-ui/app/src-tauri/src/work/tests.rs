use super::*;

#[test]
fn each_part_runs_its_own_command_against_the_box() {
    let url = "https://a.local";
    let tools = ["codex".to_string()];
    let line = |part| Work::command(part, &tools, url).join(" ");
    assert_eq!(line(Part::Repos), "repos setup --host https://a.local");
    assert_eq!(line(Part::Cloud), "cloud setup --host https://a.local");
    assert_eq!(
        line(Part::Agents),
        "agents install --yes codex --host https://a.local"
    );
}

#[test]
fn only_a_window_still_at_the_boxs_sign_in_comes_home() {
    let place = "https://a.local";
    let at = |url: &str| Work::at_login(&url.parse().unwrap(), place);
    assert!(at("https://a.local/auth/consent?user_code=AB"));
    assert!(!at("https://a.local/cloud/"));
    assert!(!at("https://b.local/auth/"));
    assert!(!at("http://a.local/auth/"));
}
