use super::{Engine, Qemu};
use crate::paths::Paths;
use crate::spec::Spec;
use alloc::{format, string::String};

fn line(efi: bool, engine: Engine) -> String {
    line_of(efi, engine, r#","port":22201"#)
}

fn line_of(efi: bool, engine: Engine, port: &str) -> String {
    let text = format!(
        r#"{{"name":"vm-1","source":{{"http":"https://a.example/x"}},"cpus":2,"memory_mib":2048,"disk_gib":20,"efi":{efi}{port}}}"#
    );
    let spec = Spec::parse(&text).expect("a spec");
    let paths = Paths::in_container();
    Qemu {
        spec: &spec,
        paths: &paths,
        engine,
    }
    .program()
    .words()
    .join(" ")
}

#[test]
fn software_runs_only_a_machine_that_asked_for_it() {
    assert_eq!(Engine::of(true, false).expect("kvm"), Engine::Kvm);
    assert_eq!(Engine::of(true, true).expect("asked"), Engine::Software);
    assert_eq!(Engine::of(false, true).expect("asked"), Engine::Software);
    assert!(Engine::of(false, false).is_err());
}

#[test]
fn a_machine_has_its_size_its_disks_and_one_way_in() {
    let line = line(false, Engine::Kvm);
    for part in [
        "-machine q35,accel=kvm -cpu host -smp 2 -m 2048M",
        "format=qcow2,discard=ignore,file=/disk/root.qcow2",
        "readonly=on,file=/run/machine/seed.img",
        "user,id=net,ipv6=off,net=10.0.3.0/24,hostfwd=tcp:0.0.0.0:22201-:80",
        "spawn=deny",
    ] {
        assert!(line.contains(part), "{part} in {line}");
    }
    assert_eq!(line.matches("hostfwd").count(), 1);
    assert!(!line.contains("pflash"));
}

#[test]
fn a_machine_without_a_port_has_no_way_in() {
    let line = line_of(false, Engine::Kvm, "");
    assert!(!line.contains("hostfwd"), "{line}");
    assert!(
        line.contains("user,id=net,ipv6=off,net=10.0.3.0/24 -device"),
        "{line}"
    );
}

#[test]
fn only_a_machine_that_asks_has_a_disk_of_tools_and_cannot_write_it() {
    let with = line_of(false, Engine::Kvm, r#","tools":true"#);
    let last = "seed.img -drive if=virtio,format=raw,readonly=on,file=/run/tools.img -netdev";
    assert!(with.contains(last), "{with}");
    assert!(!line(false, Engine::Kvm).contains("tools"));
}

#[test]
fn a_uefi_machine_gets_firmware_it_cannot_write_and_settings_it_can() {
    let line = line(true, Engine::Software);
    assert!(line.contains("accel=tcg -cpu max"), "{line}");
    assert!(line.contains("file=/share/firmware/OVMF_CODE.fd,readonly=on"));
    assert!(line.contains("format=raw,file=/disk/efivars.fd -drive"));
}
