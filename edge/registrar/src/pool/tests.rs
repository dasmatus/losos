use std::path::PathBuf;

use serde_json::{json, Value};

use super::{Listing, Member, Pool};
use crate::error::RegistryError;

struct Here(Pool, PathBuf);

impl Drop for Here {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.1).ok();
    }
}

impl Here {
    fn new() -> Self {
        let name = Pool::fresh_id().expect("a name");
        let dir = std::env::temp_dir().join(format!("losos-pool-{name}"));
        std::fs::create_dir(&dir).expect("a folder");
        Self(Pool::beside(&dir.join("registry.json")), dir)
    }

    fn file(&self) -> PathBuf {
        self.1.join("pool.json")
    }

    fn member(name: &str, key: &str) -> Member {
        let told = json!({ "name": format!("{name}.local"), "port": 4791, "key": key.repeat(32) });
        serde_json::from_value(told).expect("a member")
    }

    async fn join(&self, name: &str, key: &str) -> Result<Listing, RegistryError> {
        let member = Some(Self::member(name, key));
        self.0.list(name, member, &[]).await
    }

    fn kept(&self) -> Value {
        let text = std::fs::read(self.file()).expect("the file");
        serde_json::from_slice(&text).expect("JSON")
    }
}

#[tokio::test]
async fn every_box_gets_the_same_list() {
    let here = Here::new();
    let first = here.join("one", "aa").await.expect("listed");
    assert_eq!(first.boxes.len(), 1);
    let both = here.join("two", "bb").await.expect("listed");
    assert_eq!(both.boxes.len(), 2);
    assert_eq!((both.id.len(), &both.id), (32, &first.id));
    assert_eq!(here.join("one", "aa").await.expect("again"), both);
    let left = here.0.list("two", None, &[]).await.expect("left");
    assert_eq!(left.boxes, [], "it is told of nobody any more");
    assert_eq!(here.join("one", "aa").await.expect("again"), first);
}

#[tokio::test]
async fn a_name_and_a_key_are_one_boxs() {
    let here = Here::new();
    here.join("one", "aa").await.expect("listed");
    let twice = here.join("two", "aa").await;
    assert!(matches!(twice, Err(RegistryError::HostnameTaken { .. })));
    let member = Some(Here::member("one", "cc"));
    let other = here.0.list("sly", member, &[]).await;
    assert!(matches!(other, Err(RegistryError::HostnameTaken { .. })));
    // The box itself may come back with a new key.
    let again = here.join("one", "cc").await.expect("listed");
    assert_eq!(again.boxes, [Here::member("one", "cc")]);
}

#[tokio::test]
async fn the_file_is_written_once_a_day_and_forgets_the_silent() {
    let here = Here::new();
    here.join("one", "aa").await.expect("listed");
    here.join("two", "bb").await.expect("listed");
    let mut kept = here.kept();
    let now = Pool::now();
    kept["boxes"]["one"]["seen"] = json!(now - 3600);
    kept["boxes"]["two"]["seen"] = json!(now - 31 * 86_400);
    std::fs::write(here.file(), kept.to_string()).expect("written");
    let left = here.join("one", "aa").await.expect("listed");
    assert_eq!(left.boxes.len(), 1, "two was silent for a month");
    assert_eq!(here.kept()["boxes"]["one"]["seen"], json!(now - 3600));

    kept["boxes"]["one"]["seen"] = json!(now - 2 * 86_400);
    std::fs::write(here.file(), kept.to_string()).expect("written");
    here.join("one", "aa").await.expect("listed");
    let seen = here.kept()["boxes"]["one"]["seen"].as_u64();
    assert!(seen.is_some_and(|seen| seen >= now));
}

#[tokio::test]
async fn a_full_list_takes_nobody_and_a_gone_box_makes_room() {
    let here = Here::new();
    for at in 0..64_u8 {
        let (name, key) = (format!("box{at}"), format!("{at:02x}"));
        here.join(&name, &key).await.expect("listed");
    }
    let late = here.join("late", "ee").await.expect("answered");
    assert_eq!(late.boxes, []);
    let member = Some(Here::member("late", "ee"));
    let gone = ["box7".to_string()];
    let late = here.0.list("late", member, &gone).await.expect("listed");
    assert_eq!(late.boxes.len(), 64);
}

#[test]
fn a_box_names_only_itself_on_its_network() {
    let key = "ab".repeat(32);
    let of = |name: &str, port: u32, key: &str| {
        serde_json::from_value::<Member>(json!({ "name": name, "port": port, "key": key }))
    };
    assert!(of("kitchen.local", 4791, &key).is_ok());
    for name in [
        "kitchen",
        "evil.example",
        "a.b.local",
        ".local",
        "x/y.local",
    ] {
        assert!(of(name, 4791, &key).is_err(), "{name}");
    }
    assert!(of("kitchen.local", 0, &key).is_err());
    assert!(of("kitchen.local", 4791, "abc").is_err());
    assert!(of("kitchen.local", 4791, &"zz".repeat(32)).is_err());
    assert!(of("kitchen.local", 4791, &"ab".repeat(9000)).is_err());
}
