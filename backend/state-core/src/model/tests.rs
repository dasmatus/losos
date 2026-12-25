use super::*;
use alloc::string::ToString;

#[test]
fn mode_round_trips_and_rejects_junk() {
    assert_eq!(Mode::parse("local"), Some(Mode::Local));
    assert_eq!(Mode::parse("mesh"), Some(Mode::Mesh));
    assert_eq!(Mode::parse("Mesh"), None);
    assert_eq!(Mode::parse(""), None);
    assert_eq!(Mode::Mesh.as_str(), "mesh");
}

#[test]
fn default_state_is_local_not_sharing_no_rebuild() {
    let s = State::default();
    assert_eq!(s.mode(), Mode::Local);
    assert!(!s.sharing());
    assert!(s.rebuild().is_none());
}

#[test]
fn state_decode_falls_back_to_local_on_unknown_mode() {
    let s: State = serde_json::from_str(r#"{"mode":"wat","sharing":true}"#).unwrap();
    assert_eq!(s.mode(), Mode::Local);
    assert!(s.sharing());
}

#[test]
fn rebuild_decode_defaults_progress_and_message() {
    let r: Rebuild = serde_json::from_str(r#"{"job":"j","state":"building"}"#).unwrap();
    assert_eq!(r.progress(), 0);
    assert_eq!(*r.message(), "");
}

#[test]
fn settings_json_uses_camel_case_keys() {
    let out = Settings::default().to_json().to_string();
    for key in [
        "sharingMyStorage",
        "hostName",
        "gpuEnable",
        "proxyEnable",
        "clusterEnable",
        "shareCompute",
        "computeWindowStart",
        "computeWindowEnd",
        "hardeningMalloc",
        "hardeningNosmt",
        "hardeningUsbguard",
    ] {
        assert!(out.contains(key), "missing {key} in {out}");
    }
    // Legacy internal spellings must never leak onto the wire.
    assert!(!out.contains("aioApachePort"));
    assert!(!out.contains("hardeningApparmor"));
    assert!(!out.contains("aioInterfacePort"));
}
