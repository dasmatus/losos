//! The apps section's own way to change its settings, and the option
//! documents these tests gate an Apply with.

use super::*;
use crate::options::OptionsDoc;
use crate::site::Scope;

/// Option documents for a [`FakeLosos`].
pub(super) struct Doc;

impl Doc {
    /// `fake` with the small document losos-state-core tests with.
    pub(super) fn sampled(fake: FakeLosos) -> FakeLosos {
        let text = include_str!("../../../state-core/src/options/tests/sample.json");
        fake.with_options_doc(Some(OptionsDoc::parse(text).unwrap()))
    }

    /// A document declaring every line of the committed overrides, plus two
    /// settings of the apps, so an apply of the default file passes the gate.
    fn site() -> OptionsDoc {
        Self::declaring(vec![
            json!({ "name": "cloud.trashDays", "group": "cloud",
                "editor": { "kind": "int", "min": 1 }, "nixType": "int" }),
            json!({ "name": "repos.site.defaultPrivate", "group": "repos",
                "editor": { "kind": "enum", "values": ["last", "public"] }, "nixType": "enum" }),
        ])
    }

    /// Every line of the committed overrides, and `more`, which wins.
    pub(super) fn declaring(more: Vec<Value>) -> OptionsDoc {
        let mut options: Vec<Value> = Overrides::new(Overrides::shipped())
            .assignments()
            .into_iter()
            .filter(|(key, _)| more.iter().all(|option| option["name"] != **key))
            .map(|(key, raw)| {
                let editor = match raw.as_str() {
                    "true" | "false" => json!({ "kind": "bool" }),
                    _ if raw.parse::<i64>().is_ok() => json!({ "kind": "int" }),
                    _ => json!({ "kind": "str" }),
                };
                json!({ "name": key, "group": "general", "editor": editor, "nixType": "x" })
            })
            .collect();
        options.extend(more);
        serde_json::from_value(json!({ "version": 1, "options": options })).unwrap()
    }
}

#[test]
fn the_apps_settings_change_alone_and_rebuild() {
    let mut f = FakeLosos::new().with_options_doc(Some(Doc::site()));
    let view = cmd_site(&mut f, Scope::Apps).unwrap();
    let names: Vec<&str> = view["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["cloud.trashDays", "repos.site.defaultPrivate"]);

    let out = cmd_site_set(
        &mut f,
        &[
            ("cloud.trashDays".into(), Some("30".into())),
            (
                "repos.site.defaultPrivate".into(),
                Some("\"public\"".into()),
            ),
        ],
        Scope::Apps,
    )
    .unwrap();
    assert!(out["job"].is_string());
    let body = f.read_overrides().unwrap();
    assert_eq!(
        Overrides::new(&body).lookup("cloud.trashDays").as_deref(),
        Some("30")
    );
    assert_eq!(
        Overrides::new(&body).lookup("hostName").as_deref(),
        Some("\"losos\"")
    );
    assert!(f.commits().last().unwrap().subject().contains("trashDays"));

    // Anything else is refused by name, and nothing is written.
    for (name, raw) in [
        ("hostName", Some("\"evil\"")),
        ("sharingMyStorage", Some("false")),
        ("cloud.trashDays", Some("0")),
        ("cloud.trashDays", Some("30;\n  losos.hostName = \"x\"")),
    ] {
        let e = cmd_site_set(
            &mut f,
            &[(name.into(), raw.map(str::to_string))],
            Scope::Apps,
        )
        .unwrap_err();
        assert!(
            e.downcast_ref::<crate::options::Rejected>().is_some(),
            "{name}: {e}"
        );
        assert_eq!(f.read_overrides().unwrap(), body);
    }

    cmd_site_set(&mut f, &[("cloud.trashDays".into(), None)], Scope::Apps).unwrap();
    assert_eq!(
        Overrides::new(&f.read_overrides().unwrap()).lookup("cloud.trashDays"),
        None
    );
}
