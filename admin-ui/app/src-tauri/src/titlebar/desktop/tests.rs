use super::*;

#[test]
fn a_compositor_with_its_own_buttons_leaves_none() {
    let own = Compositor {
        buttons: false,
        ..Compositor::default()
    };
    assert_eq!(
        Desktop::allowed(":minimize,close", own),
        Titlebar::default()
    );
    let tiling = Compositor {
        minimize: false,
        ..Compositor::default()
    };
    let bar = Desktop::allowed("close:minimize,maximize", tiling);
    assert_eq!(
        (bar.left, bar.right),
        (vec!["close".into()], vec!["maximize".into()])
    );
}
