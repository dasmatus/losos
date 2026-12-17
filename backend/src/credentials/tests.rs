use super::*;
use std::sync::Arc;

struct Shared(Arc<FakeSeal>);

impl Seal for Shared {
    fn seal(&self, name: &str, key: Key, value: &[u8], out: &Path) -> anyhow::Result<()> {
        self.0.seal(name, key, value, out)
    }
    fn open(&self, name: &str, path: &Path) -> anyhow::Result<Vec<u8>> {
        self.0.open(name, path)
    }
    fn restart(&self, units: &[String]) -> anyhow::Result<()> {
        self.0.restart(units)
    }
}

fn fixture() -> (tempfile::TempDir, Credentials, Arc<FakeSeal>) {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("credstore.encrypted");
    let run = dir.path().join("run");
    std::fs::create_dir_all(&store).unwrap();
    std::fs::create_dir_all(run.join("adopted")).unwrap();
    let registry = serde_json::json!({
        "store": store,
        "runtimeDir": run,
        "key": "host",
        "entries": [
            {
                "name": "authelia-session",
                "app": "login",
                "description": "Encrypts the sessions of LosOS Login.",
                "format": "hex-64",
                "services": ["authelia-losos"],
                "restart": [],
                "rotate": true,
                "pane": null
            },
            {
                "name": "authelia-storage",
                "app": "login",
                "description": "Encrypts what LosOS Login stores.",
                "format": "hex-64",
                "services": ["authelia-losos"],
                "rotate": false
            },
            {
                "name": "backup-bucket",
                "app": "backup",
                "description": "The bucket's keys.",
                "format": null,
                "pane": "/settings/backup"
            }
        ]
    });
    let path = dir.path().join("credentials.json");
    std::fs::write(&path, registry.to_string()).unwrap();
    std::fs::write(store.join("authelia-session"), b"old").unwrap();
    std::fs::write(run.join("adopted/authelia-session"), b"").unwrap();
    let fake = Arc::new(FakeSeal::default());
    let creds = Credentials::new(path, Box::new(Shared(fake.clone())));
    (dir, creds, fake)
}

#[test]
fn the_list_says_everything_but_the_value() {
    let (_dir, creds, _) = fixture();
    let list = creds.list().unwrap();
    assert_eq!(list.len(), 3);
    let session = &list[0];
    assert!(session.set);
    assert!(session.boot.adopted);
    assert_eq!(session.source, "box");
    assert_eq!(session.sealed_with, Key::Host);
    assert!(!list[1].set);
    assert_eq!(list[2].source, "owner");
    assert!(
        !list[2].rotate,
        "a value the owner gives is never made here"
    );
    let text = serde_json::to_string(&list).unwrap();
    assert!(!text.contains("old"), "the sealed bytes leaked: {text}");
}

#[test]
fn a_new_value_is_sealed_under_its_name_and_its_readers_restart() {
    let (_dir, creds, fake) = fixture();
    let row = creds.rotate("authelia-session").unwrap().unwrap();
    assert!(!row.boot.adopted, "the note about the old value is gone");
    let value = creds.get("authelia-session").unwrap().unwrap();
    assert_eq!(value.len(), 128);
    assert!(value.iter().all(u8::is_ascii_hexdigit));
    assert_eq!(*fake.restarted.lock().unwrap(), vec!["authelia-losos"]);
    let again = creds.rotate("authelia-session").unwrap().unwrap();
    assert!(again.set);
    assert_ne!(creds.get("authelia-session").unwrap().unwrap(), value);
}

#[test]
fn some_credentials_cannot_be_replaced_from_here() {
    let (_dir, creds, fake) = fixture();
    assert_eq!(
        creds.rotate("authelia-storage").unwrap(),
        Err(Refused::NotRotatable)
    );
    assert_eq!(
        creds.rotate("backup-bucket").unwrap(),
        Err(Refused::NotRotatable)
    );
    assert_eq!(creds.rotate("nope").unwrap(), Err(Refused::NotFound));
    assert!(fake.restarted.lock().unwrap().is_empty());
}

#[test]
fn a_value_the_owner_gives_round_trips_and_goes() {
    let (_dir, creds, _) = fixture();
    assert_eq!(creds.get("backup-bucket").unwrap(), None);
    creds
        .put("backup-bucket", b"AWS_SECRET_ACCESS_KEY=s\n")
        .unwrap()
        .unwrap();
    assert_eq!(
        creds.get("backup-bucket").unwrap().unwrap(),
        b"AWS_SECRET_ACCESS_KEY=s\n"
    );
    assert_eq!(
        creds
            .put("backup-bucket", &vec![b'a'; MAX_VALUE + 1])
            .unwrap(),
        Err(Refused::TooLarge)
    );
    creds.remove("backup-bucket").unwrap();
    assert_eq!(creds.get("backup-bucket").unwrap(), None);
    assert!(creds.get("not-ours").is_err());
}

#[test]
fn the_three_shapes() {
    assert_eq!(Format::Hex32.make().unwrap().len(), 64);
    assert_eq!(Format::Hex64.make().unwrap().len(), 128);
    assert_eq!(Format::Base64of24.make().unwrap().len(), 32);
    assert_eq!(unit_name("authelia-losos"), "authelia-losos.service");
    assert_eq!(unit_name("k3s.service"), "k3s.service");
}

#[test]
fn the_key_the_boot_unit_used_wins() {
    let (dir, creds, _) = fixture();
    assert_eq!(creds.key().unwrap(), Some(Key::Host));
    std::fs::write(dir.path().join("run/key"), "tpm2\n").unwrap();
    assert_eq!(creds.key().unwrap(), Some(Key::Tpm2));
    assert_eq!(creds.list().unwrap()[0].sealed_with, Key::Tpm2);
}

#[test]
fn no_registry_is_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    let creds = Credentials::new(dir.path().join("none.json"), Box::new(FakeSeal::default()));
    assert!(creds.list().unwrap().is_empty());
    assert!(creds.rotate("x").is_err());
}
