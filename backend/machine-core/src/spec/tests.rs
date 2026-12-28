use super::{Source, Spec};
use alloc::{format, string::String};

fn with(name: &str, source: &str) -> String {
    format!(
        r#"{{"name":"{name}","source":{source},"cpus":1,"memory_mib":2048,"disk_gib":20,"port":22200}}"#
    )
}

#[test]
fn a_spec_is_read_and_its_defaults_are_the_safe_ones() {
    let spec = Spec::parse(&with("vm-1", r#"{"http":"https://a.example/x.qcow2"}"#));
    let spec = spec.expect("a spec");
    assert_eq!(
        spec.source,
        Source::Http("https://a.example/x.qcow2".into())
    );
    assert!(!spec.efi && !spec.emulate && !spec.tools);
    assert_eq!(spec.port, Some(22200));
}

#[test]
fn a_port_may_be_left_out_and_is_never_zero() {
    let whole = with("vm-1", r#"{"http":"https://a.example/x"}"#);
    let without = whole.replace(r#","port":22200"#, "");
    assert_eq!(Spec::parse(&without).expect("a spec").port, None);
    assert!(Spec::parse(&whole.replace("22200", "0")).is_err());
}

#[test]
fn a_name_or_an_address_that_could_be_an_option_is_refused() {
    for (name, source) in [
        ("vm,x=1", r#"{"http":"https://a.example/x"}"#),
        ("vm-1", r#"{"http":"file:///etc/shadow"}"#),
        ("vm-1", r#"{"registry":"dir:/run/secrets"}"#),
    ] {
        assert!(Spec::parse(&with(name, source)).is_err(), "{name} {source}");
    }
}
