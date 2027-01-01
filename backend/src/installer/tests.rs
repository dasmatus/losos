use super::*;
use losos_install_core::{ClevisPolicy, Mountpoints, Removable};

mod carried;
mod drives;
mod edge_pin;
mod finding;
mod keyfile;
mod medium;
mod provisioning;
mod stages;
mod tang;
mod tpm;

fn opts() -> Options {
    Options {
        tpm: false,
        tang: Vec::new(),
        firmware: Firmware::Uefi,
        drives: None,
        no_install: false,
        disko_script: None,
        emit_target: None,
        flake_url: "https://github.com/dasmatus/losos.git".into(),
        flake_branch: Some("channel/daily".into()),
        flake_work: PathBuf::from("/tmp/losos-flake"),
        keyfile: PathBuf::from("/etc/keys/persist-keyfile"),
        target_rel: PathBuf::from("modules/install-target.nix"),
        emit_file: PathBuf::from("/tmp/losos-install-target.nix"),
        gpg_keys: Vec::new(),
        report_client_id: None,
        provision_stage: None,
        mesh_keys: Vec::new(),
        edgeless: false,
        official_edge: None,
        host_name: String::new(),
        carried: None,
    }
}

fn disk(name: &str, size: u64, children: Vec<BlockDev>) -> BlockDev {
    BlockDev {
        name: name.into(),
        size,
        rm: Removable(false),
        dev_type: "disk".into(),
        mountpoints: Mountpoints(vec![]),
        children,
    }
}

fn part(name: &str, mps: &[&str]) -> BlockDev {
    BlockDev {
        name: name.into(),
        size: gi(),
        rm: Removable(false),
        dev_type: "part".into(),
        mountpoints: Mountpoints(mps.iter().map(std::string::ToString::to_string).collect()),
        children: vec![],
    }
}

fn gi() -> u64 {
    1024 * 1024 * 1024
}

fn targets() -> Vec<BlockDev> {
    vec![
        disk("vda", 8 * gi(), vec![part("vda1", &["/"])]),
        disk("vdb", 2 * gi(), vec![]),
        disk("vdc", 2 * gi(), vec![]),
        disk("vdd", 2 * gi(), vec![]),
    ]
}

fn index_of(acts: &[Step<Extra>], pred: impl Fn(&Step<Extra>) -> bool) -> usize {
    acts.iter().position(pred).unwrap_or(acts.len())
}

fn home_tang() -> Tang {
    parse_tang("http://tang.lan:7500#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk").unwrap()
}
