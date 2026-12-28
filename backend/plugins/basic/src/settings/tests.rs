use super::*;
use alloc::vec;
use serde_json::json;

fn settings() -> Value {
    json!({
        "sharingMyStorage": false, "hostName": "losos", "gpuEnable": false,
        "proxyEnable": true, "clusterEnable": false, "shareCompute": false,
        "computeWindowStart": "23:00", "computeWindowEnd": "07:00",
        "hardeningMalloc": false,
        "hardeningNosmt": false, "hardeningUsbguard": true
    })
}

#[test]
fn the_file_reads_like_the_script_pages_file() {
    let extras = NixText::extras_of(&json!({
        "options": [
            {"name": "hostName", "set": "\"x\""},
            {"name": "cloud.trashDays", "set": "30"},
            {"name": "git.enable", "set": null}
        ],
        "stray": [{"key": "old.thing", "value": "true"}]
    }));
    assert_eq!(
        extras,
        vec![
            ("cloud.trashDays".into(), "30".into()),
            ("old.thing".into(), "true".into())
        ]
    );
    let nix = NixText::overrides_nix(&settings(), &extras);
    assert!(nix.starts_with(
        "{ ... }:\n{\n  losos.sharingMyStorage = false;\n  losos.hostName = \"losos\";\n"
    ));
    assert!(nix.contains("  losos.hardening.usbguard = true;\n  losos.cloud.trashDays = 30;\n  losos.old.thing = true;\n}\n"));
    assert_eq!(NixText::nix_string("a\"b${c}\\"), "\"a\\\"b\\${c}\\\\\"");
}

#[test]
fn only_what_was_changed_is_sent() {
    let form = crate::web::form(b"was.gpuEnable=off&gpuEnable=on&was.hardeningMalloc=on&was.hardeningNosmt=off&was.hostName=losos&hostName=losos+");
    let c = changes(
        &form,
        &["gpuEnable", "hardeningMalloc", "hardeningNosmt"],
        &["hostName"],
    );
    assert_eq!(
        c,
        vec![
            Change {
                key: "gpuEnable",
                value: json!(true)
            },
            Change {
                key: "hardeningMalloc",
                value: json!(false)
            },
        ]
    );
}

#[test]
fn host_names_have_the_script_pages_shape() {
    assert!(host_name_ok("losos-2"));
    for bad in ["", "-a", "a-", "a b", "a.b", &"a".repeat(64)] {
        assert!(!host_name_ok(bad), "{bad}");
    }
}

#[test]
fn a_rebuild_is_ours_by_its_job() {
    let mine = Mine::parse("j-1.100").unwrap();
    assert_eq!(
        Mine::parse(mine.cookie()[16..].split(';').next().unwrap()),
        Some(mine.clone())
    );
    assert!(Mine::parse("a;b.1").is_none());
    let s = |state: &str, job: &str| Status {
        state: losos_states::State::read(state),
        message: "m".into(),
        job: Some(job.into()),
    };
    assert_eq!(
        watch(&s("building", "j-1"), Some(&mine), 101),
        Watch::Building {
            ours: true,
            message: "m".into()
        }
    );
    assert_eq!(
        watch(&s("building", "other"), None, 0),
        Watch::Building {
            ours: false,
            message: "m".into()
        }
    );
    assert_eq!(watch(&s("done", "j-0"), Some(&mine), 105), Watch::Starting);
    assert_eq!(watch(&s("done", "j-0"), Some(&mine), 200), Watch::Idle);
    assert_eq!(
        watch(&s("failed", "j-1"), Some(&mine), 900),
        Watch::Ended {
            done: false,
            message: "m".into()
        }
    );
}
