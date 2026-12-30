use super::*;
use alloc::{vec, vec::Vec};

/// The list in memory.
#[derive(Default)]
struct Mem(Pins);

impl Store for Mem {
    fn load(&mut self) -> Pins {
        self.0.clone()
    }
    fn save(&mut self, pins: &Pins) -> anyhow::Result<()> {
        self.0 = pins.clone();
        Ok(())
    }
}

fn file(id: u64, path: &str) -> Pin {
    Pin::File {
        id,
        path: path.into(),
        folder: false,
    }
}

#[test]
fn a_list_round_trips_in_the_owners_order() {
    let mut s = Mem::default();
    let pins = vec![
        Pin::Repo {
            owner: "notshared".into(),
            name: "site".into(),
        },
        Pin::Tile {
            app: "calendar".into(),
        },
        file(42, "/Documents/plan.pdf"),
        Pin::App {
            release: "jellyfin".into(),
        },
        Pin::Issue {
            key: "LOS-12".into(),
        },
        Pin::Project { key: "LOS".into() },
        Pin::Service {
            install: "ins-0123456789abcdef".into(),
        },
    ];
    let out = cmd_put_pins(&mut s, &pins).unwrap();
    assert_eq!(out["limit"], MAX_PINS);
    assert_eq!(out["pins"][0]["kind"], "repo");
    assert_eq!(
        out["pins"][2],
        json!({"kind":"file","id":42,"path":"/Documents/plan.pdf","folder":false})
    );
    assert_eq!(out["pins"][4], json!({"kind":"issue","key":"LOS-12"}));
    assert_eq!(out["pins"][5], json!({"kind":"project","key":"LOS"}));
    assert_eq!(
        out["pins"][6],
        json!({"kind":"service","install":"ins-0123456789abcdef"})
    );
    assert_eq!(cmd_pins(&mut s), out);
    assert_eq!(parse_pins(&out).unwrap(), pins);
}

#[test]
fn duplicates_bad_fields_and_too_many_are_refused_and_nothing_is_written() {
    let mut s = Mem::default();
    let refuse = |s: &mut Mem, pins: &[Pin]| {
        let e = cmd_put_pins(s, pins).unwrap_err();
        assert!(e.downcast_ref::<Invalid>().is_some(), "untyped: {e}");
    };
    refuse(&mut s, &[file(1, "/a"), file(1, "/b")]);
    refuse(&mut s, &[file(0, "/a")]);
    refuse(&mut s, &[file(1, "/")]);
    refuse(&mut s, &[file(1, "/a/../etc")]);
    refuse(&mut s, &[file(1, "relative")]);
    refuse(
        &mut s,
        &[Pin::Tile {
            app: "Files".into(),
        }],
    );
    refuse(
        &mut s,
        &[Pin::App {
            release: "Bad Name".into(),
        }],
    );
    refuse(
        &mut s,
        &[Pin::App {
            release: "trailing-".into(),
        }],
    );
    refuse(
        &mut s,
        &[Pin::Repo {
            owner: "..".into(),
            name: "x".into(),
        }],
    );
    let issue = |key: &str| Pin::Issue { key: key.into() };
    for bad in [
        "LOS",
        "LOS-0",
        "LOS-012",
        "los-1",
        "L-1",
        "LOSOSOS-1",
        "LOS-1-2",
        "LOS-+1",
        "-1",
    ] {
        refuse(&mut s, &[issue(bad)]);
    }
    refuse(&mut s, &[issue("LOS-1"), issue("LOS-1")]);
    for bad in ["L", "los", "1OS", "LOS-1", "LOSOSOS"] {
        refuse(&mut s, &[Pin::Project { key: bad.into() }]);
    }
    for bad in ["", "ins-", "ins-0123456789ABCDEF", "ins-0123456789abcde/"] {
        let install = bad.into();
        refuse(&mut s, &[Pin::Service { install }]);
    }
    let many: Vec<Pin> = (1..=(MAX_PINS as u64 + 1)).map(|i| file(i, "/a")).collect();
    refuse(&mut s, &many);
    assert_eq!(
        cmd_pins(&mut s)["pins"].as_array().unwrap().as_slice(),
        [] as [serde_json::Value; 0]
    );
}

#[test]
fn a_pin_with_a_field_of_its_own_choosing_is_not_a_pin() {
    // No href, no label: a stored pin cannot carry an address.
    let doc = json!({"pins": [{"kind": "repo", "owner": "a", "name": "b", "href": "https://x"}]});
    assert!(parse_pins(&doc).is_err());
    assert!(parse_pins(&json!({"pins": [{"kind": "link"}]})).is_err());
    assert!(parse_pins(&json!({})).is_err());
}

#[test]
fn a_list_read_back_through_graphql_is_taken() {
    // Its keys of every other kind are null.
    let mut tile = json!({"kind": "tile", "app": "calendar"});
    for key in ["release", "id", "path", "folder", "owner", "name", "key"] {
        tile[key] = json!(null);
    }
    let pins = parse_pins(&json!({"pins": [tile]})).unwrap();
    assert_eq!(
        pins,
        [Pin::Tile {
            app: "calendar".into()
        }]
    );
    assert!(parse_pins(&json!({"pins": [{"kind": "tile", "app": null}]})).is_err());
}
