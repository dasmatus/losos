use super::*;

/// A name of each network, right in length and letters.
enum Address {
    Onion,
    Garlic,
}

impl Address {
    fn text(&self) -> &'static str {
        match self {
            Self::Onion => "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvwx.onion",
            Self::Garlic => "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrst.b32.i2p",
        }
    }
}

#[test]
fn the_front_door_and_the_edge() {
    let onion = Address::Onion.text();
    let b32 = Address::Garlic.text();
    let own = format!(r#"{{"front":{{"tor":"{onion}","i2p":"{b32}"}}}}"#);
    let edge = format!(r#"{{"tor":"{onion}"}}"#);
    assert_eq!(
        view(Some(own.as_bytes()), Some(edge.as_bytes())),
        json!({
            "box": { "tor": onion, "i2p": b32 },
            "edge": { "tor": onion, "i2p": null },
        })
    );
}

#[test]
fn nothing_yet() {
    let none = json!({ "tor": null, "i2p": null });
    assert_eq!(view(None, None), json!({ "box": none, "edge": none }));
    assert_eq!(
        view(Some(b"{not json"), Some(br#"{"tor":"<script>.onion"}"#)),
        json!({ "box": none, "edge": none })
    );
}
