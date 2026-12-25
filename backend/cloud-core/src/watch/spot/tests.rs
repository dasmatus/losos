use super::*;

#[test]
fn a_change_means_what_its_folder_is() {
    assert_eq!(
        Spot::Root.hear("eva", true, true),
        Heard::Home("eva".into())
    );
    assert_eq!(Spot::Root.hear(".eva", true, true), Heard::Nothing);
    assert_eq!(Spot::Root.hear("eva", false, true), Heard::Nothing);
    let home = Spot::Home("eva".into());
    assert_eq!(home.clone().hear("trash", true, true), Heard::Nothing);
    assert_eq!(home.hear("files", true, true), Heard::Files("eva".into()));
    let trip = Spot::Files {
        owner: "eva".into(),
        path: "Trip".into(),
    };
    assert_eq!(
        trip.hear("a.txt", true, false),
        Heard::Changed {
            owner: "eva".into(),
            path: "Trip/a.txt".into(),
            folder: false
        }
    );
}

#[test]
fn the_folder_above_is_found_up_to_the_root() {
    assert_eq!(Spot::parent("a/b/c"), Some("a/b"));
    assert_eq!(Spot::parent("a"), Some(""));
    assert_eq!(Spot::parent(""), None);
    assert_eq!(Spot::join("", "a"), "a");
}
