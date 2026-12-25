//! The mistakes a widget is read for.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use losos_widget::WidgetFile;

use crate::builder::Mistakes;

#[test]
fn the_checks_name_the_mistakes_a_small_model_makes_most() {
    let fine = vec![WidgetFile::entry(
        "<p id=\"t\"></p><script>var r = document.createElement('i'); r.id = 'x';\ndocument.getElementById(\"t\").textContent = losos.lang; document.getElementById('x'); losos.metric(\"storage.bytes\"); losos.resize();</script>",
    )];
    assert_eq!(Mistakes::of(&fine), Vec::<String>::new());

    let wrong = vec![
        WidgetFile::entry("<span id=\"up\"></span><script src=\"app.js\"></script>"),
        WidgetFile {
            name: "app.js".into(),
            content: "document.getElementById(\"apps\").textContent = 1;\ndocument.getElementById(\"apps\");\nlosos.theme.on('x'); losos.data(); document.resize();".into(),
        },
    ];
    let found = Mistakes::of(&wrong);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].contains("getElementById(\"apps\")"));
    assert!(found[1].contains("losos.data"));
    assert!(found[2].contains("losos.resize()"));
    // `myLosos.x` and `"losos.example"` in a string are not the bridge.
    let other = vec![WidgetFile::entry(
        "<script>var myLosos = {}; myLosos.x = 1;</script>",
    )];
    assert_eq!(Mistakes::of(&other), [] as [String; 0]);
}
