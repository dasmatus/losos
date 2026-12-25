use super::*;

#[test]
fn a_layout_is_read_as_the_desktop_writes_it() {
    let read = |layout: &str| {
        let bar = Titlebar::laid_out(layout);
        (bar.left.join(" "), bar.right.join(" "))
    };
    let pair = |left: &str, right: &str| (left.to_string(), right.to_string());
    assert_eq!(read("appmenu:close"), pair("", "close"));
    assert_eq!(
        read(":minimize,maximize,close"),
        pair("", "minimize maximize close")
    );
    assert_eq!(
        read("close,minimize, maximize:"),
        pair("close minimize maximize", "")
    );
    assert_eq!(read("close:maximize"), pair("close", "maximize"));
    assert_eq!(read("menu:"), pair("", ""));
    assert_eq!(read(""), pair("", ""));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_page_is_told_where_the_buttons_are() {
    let named = |layout: &str| Titlebar::laid_out(layout).controls().name();
    assert_eq!(named(":close"), "page");
    assert_eq!(named("close:"), "left");
    assert_eq!(named("close:maximize"), "both");
    assert_eq!(named(":"), "none");
}
