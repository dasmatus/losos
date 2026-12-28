use super::{json, Remote};
use crate::error::{Error, Result};
use serde_json::Value;

#[test]
fn remote_words_become_plain_text() {
    assert_eq!(
        Remote::text_of(
            "<p>Hi <a href=\"x\">@eva</a></p><p>a &lt;b&gt; &amp; c<script>x</script></p>"
        ),
        "Hi @eva\n\na &lt;b> & cx"
    );
    assert_eq!(
        Remote::handle_of(
            &json!({"id": "https://social.example/users/ana", "preferredUsername": "ana"})
        ),
        "@ana@social.example"
    );
}

/// zoe's server, with `change` made to what her address answers.
fn asked(key_id: &str, change: impl Fn(&mut Value)) -> Result<(alloc::string::String, Value)> {
    let zoe = "https://social.example/users/zoe";
    Remote::key_of(
        |url| {
            if url.split('#').next() != Some(zoe) {
                return Err(Error::NotFound);
            }
            let mut doc = json!({
                "id": zoe,
                "publicKey": { "id": "https://social.example/users/zoe#main-key", "owner": zoe, "publicKeyPem": "PEM" },
            });
            change(&mut doc);
            Ok(doc)
        },
        key_id,
    )
}

#[test]
fn a_key_is_the_one_its_owner_lists() {
    let key_id = "https://social.example/users/zoe#main-key";
    let (pem, actor) = asked(key_id, |_| {}).unwrap();
    assert_eq!(pem, "PEM");
    assert_eq!(actor["id"], "https://social.example/users/zoe");
    assert_eq!(
        asked("https://evil.example/k", |_| {}),
        Err(Error::NotFound)
    );
    assert!(asked("https://social.example/users/zoe#other", |_| {}).is_err());
    assert!(asked(key_id, |doc| doc["id"] =
        json!("https://social.example/users/eve"))
    .is_err());
    let elsewhere = asked(key_id, |doc| {
        doc["publicKey"]["owner"] = json!("https://evil.example/users/zoe");
    });
    assert_eq!(
        elsewhere,
        Err(Error::Invalid(
            "the key and its owner are on different servers".into()
        ))
    );
}
