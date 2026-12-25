use super::*;

struct Sample;

impl Sample {
    fn of(paths: &[&str]) -> Pages {
        let file = |path: &&str| (path.to_string(), format!("blob of {path}"), 5);
        Pages::among(paths.iter().map(file).collect())
    }
}

#[test]
fn pages_are_the_markdown_files_by_name_whatever_its_case() {
    let pages = Sample::of(&["b.md", "logo.png", "A.md", "_Sidebar.md"]);
    let names: Vec<_> = pages.0.iter().map(|page| &*page.name).collect();
    assert_eq!(names, ["_Sidebar", "A", "b"]);
    let listed: Vec<_> = pages.listed().map(|page| &*page.path).collect();
    assert_eq!(listed, ["A.md", "b.md"]);
}

#[test]
fn home_is_the_page_called_so_or_the_first() {
    assert_eq!(Sample::of(&["a.md", "HOME.md"]).home(), Some("HOME"));
    assert_eq!(Sample::of(&["_Footer.md", "b.md"]).home(), Some("b"));
    assert_eq!(Sample::of(&["_Footer.md"]).home(), None);
    assert_eq!(Pages::default().home(), None);
}

#[test]
fn the_exact_spelling_wins_over_another_case() {
    let pages = Sample::of(&["Setup.md", "setup.md"]);
    assert_eq!(pages.asked("setup").unwrap().name, "setup");
    assert_eq!(pages.asked("SETUP").unwrap().name, "Setup");
    assert_eq!(
        *pages.asked("other").unwrap_err().message(),
        "No such page."
    );
}

#[test]
fn the_nearest_frame_is_beside_the_page_then_at_the_top() {
    let pages = Sample::of(&["_Sidebar.md", "guides/_sidebar.md", "guides/a.md"]);
    let name = |page, frame| pages.frame(page, frame).map(|found| &*found.name);
    assert_eq!(name("guides/a", Frame::Sidebar), Some("guides/_sidebar"));
    assert_eq!(name("guides/deep/a", Frame::Sidebar), Some("_Sidebar"));
    assert_eq!(name("a", Frame::Sidebar), Some("_Sidebar"));
    assert_eq!(name("guides/a", Frame::Footer), None);
}
