use super::DiskPlan;
use crate::paths::Paths;
use crate::spec::Spec;
use serde_json::json;

#[test]
fn only_a_disk_that_stands_alone_and_fits_is_taken() {
    let plain = json!({ "format": "qcow2", "virtual-size": 100 });
    assert_eq!(DiskPlan::accept(&plain, 100).expect("fits"), "qcow2");
    assert!(DiskPlan::accept(&plain, 99).is_err());
    for bad in [
        json!({ "format": "qcow2", "virtual-size": 1, "backing-filename": "/run/secrets/user-data" }),
        json!({ "format": "qcow2", "virtual-size": 1, "format-specific": { "data": { "data-file": "/etc/passwd" } } }),
        json!({ "format": "vmdk", "virtual-size": 1 }),
        json!({ "format": "raw" }),
    ] {
        assert!(DiskPlan::accept(&bad, 1 << 40).is_err(), "{bad}");
    }
}

#[test]
fn a_disk_is_copied_whole_and_grown_to_what_was_sold() {
    let spec = r#"{"name":"vm-1","source":{"http":"https://a.example/x"},"cpus":1,"memory_mib":1,"disk_gib":1,"port":1}"#;
    let spec = Spec::parse(spec).expect("a spec");
    let paths = Paths::in_container();
    let plan = DiskPlan {
        spec: &spec,
        paths: &paths,
    };
    assert_eq!(plan.room(), 1_091_567_616);
    assert_eq!(plan.held().whole(), 2 * plan.room());
    assert_eq!(
        plan.convert("raw").words().join(" "),
        "convert -f raw -O qcow2 -o preallocation=falloc /disk/fetched.img /disk/root.part"
    );
    assert_eq!(
        plan.grow().words().join(" "),
        "resize -f qcow2 --preallocation=falloc /disk/root.part 1073741824"
    );
}
