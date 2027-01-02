use super::CanvasPictures;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const fn canvas() -> &'static str {
    concat!(
        r#"{"nodes":["#,
        r#"{"id":"a","type":"file","file":"Photos/cat.png","x":0,"mine":{"z":1,"a":2}},"#,
        r#"{"id":"b","type":"file","file":"Notes/Home.md"},"#,
        r#"{"id":"c","type":"file","file":"media/dog.JPG"},"#,
        r#"{"id":"d","type":"group","background":"Photos/sky.webp"},"#,
        r#"{"id":"e","type":"text","text":"Photos/cat.png"},"#,
        r#"{"id":"f","type":"file","file":"Photos/cat.png"},"#,
        r#"{"id":"g","type":"file","file":"../up.png"},"#,
        r#"{"id":"h","type":"file","file":"https://example.org/x.png"}"#,
        r#"],"edges":[]}"#
    )
}

#[test]
fn pictures_already_packed_come_first() {
    assert_eq!(
        CanvasPictures::collect(canvas()),
        ["media/dog.JPG", "Photos/cat.png", "Photos/sky.webp"]
    );
    assert_eq!(
        CanvasPictures::collect("# not a canvas"),
        Vec::<String>::new()
    );
}

#[test]
fn only_the_pictures_taken_in_are_renamed() {
    let map: BTreeMap<_, _> = [("Photos/cat.png".to_string(), "cat-2.png".to_string())].into();
    let text = CanvasPictures::rewrite(canvas(), &map);
    let read: serde_json::Value = serde_json::from_str(&text).unwrap();
    let named: Vec<_> = read["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|node| node["file"].as_str().or(node["background"].as_str()))
        .collect();
    assert_eq!(
        named,
        [
            "media/cat-2.png",
            "Notes/Home.md",
            "media/dog.JPG",
            "Photos/sky.webp",
            "media/cat-2.png",
            "../up.png",
            "https://example.org/x.png",
        ]
    );
    assert_eq!(read["nodes"][4]["text"], "Photos/cat.png");
    // Keys of other apps stay, in their order.
    assert!(text.find("\"z\"").unwrap() < text.find("\"a\": 2").unwrap());
}

#[test]
fn a_canvas_with_nothing_to_rename_keeps_its_bytes() {
    let map: BTreeMap<_, _> = [("media/dog.JPG".to_string(), "dog.JPG".to_string())].into();
    assert_eq!(CanvasPictures::rewrite(canvas(), &map), canvas());
}
