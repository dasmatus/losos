use super::Page;

#[test]
fn the_view_says_nothing_was_sent_and_holds_the_whole_report() {
    let page = Page {
        title: "Installer: stopped",
        body: "The text.\n",
    };
    assert_eq!(page.file(), "# Installer: stopped\n\nThe text.\n");
    assert_eq!(
        page.view(),
        "This is the whole report the installer would send to GitHub, in public.\n\
         Nothing has been sent. Arrows and Page Up/Down scroll; hold Alt and press\n\
         F1 to go back, then R to send it.\n\n# Installer: stopped\n\nThe text.\n"
    );
}

#[test]
fn the_console_is_seven_unless_a_number_says_otherwise() {
    assert_eq!(Page::console(None), 7);
    assert_eq!(Page::console(Some("x")), 7);
    assert_eq!(Page::console(Some("9")), 9);
}
