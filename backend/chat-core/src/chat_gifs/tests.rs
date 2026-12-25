use super::{ChatGifs, Rating};
use serde_json::json;

#[test]
fn nothing_set_offers_nothing() {
    let gifs = ChatGifs::from_values("", "", "");
    assert_eq!(gifs.giphy, None);
    assert!(!gifs.tenor);
}

#[test]
fn a_key_with_a_rating_is_giphy() {
    let gifs = ChatGifs::from_values(" abcDEF123 ", "pg-13", "1");
    let giphy = gifs.giphy.clone().expect("giphy");
    assert_eq!(giphy.key, "abcDEF123");
    assert_eq!(giphy.rating, Rating::ParentsCautioned);
    assert!(gifs.tenor);
}

#[test]
fn a_key_that_is_not_one_is_dropped() {
    assert_eq!(
        ChatGifs::from_values("abc\" onload=x", "g", "0").giphy,
        None
    );
}

#[test]
fn an_unknown_rating_is_the_mildest() {
    assert_eq!(Rating::parse("nc-17"), Rating::General);
}

#[test]
fn the_view_carries_them() {
    let view = ChatGifs::from_values("k1", "r", "0").joined_to(json!({ "available": true }));
    assert_eq!(
        view,
        json!({
            "available": true,
            "gifs": { "giphy": { "key": "k1", "rating": "r" }, "tenor": false },
        })
    );
}
