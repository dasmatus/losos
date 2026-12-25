//! QEMU's command line for one machine.

use alloc::format;
use alloc::string::{String, ToString as _};

use anyhow::bail;

use crate::paths::Paths;
use crate::program::Program;
use crate::spec::Spec;

/// How the guest's processor runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Kvm,
    Software,
}

impl Engine {
    /// KVM where this task can open it, software only when asked for.
    ///
    /// # Errors
    /// There is no KVM and the machine may not run without it.
    pub fn of(kvm: bool, emulate: bool) -> anyhow::Result<Self> {
        match (kvm, emulate) {
            (_, true) => Ok(Self::Software),
            (true, false) => Ok(Self::Kvm),
            (false, false) => bail!("this box has no KVM, so it cannot run the machine"),
        }
    }
}

/// One machine, ready to start.
pub struct Qemu<'a> {
    pub spec: &'a Spec,
    pub paths: &'a Paths,
    pub engine: Engine,
}

impl Qemu<'_> {
    /// The whole command. No default device, no display, no way to start
    /// another program; the network is QEMU's own, IPv4, with one way in at most.
    #[must_use]
    pub fn program(&self) -> Program {
        let mut qemu = Program::new(
            "qemu-system-x86_64",
            &[
                "-nodefaults",
                "-no-user-config",
                "-display",
                "none",
                "-serial",
                "stdio",
                "-sandbox",
                "on,obsolete=deny,elevateprivileges=deny,spawn=deny,resourcecontrol=deny",
                "-device",
                "virtio-rng-pci",
            ],
        );
        let mut add = |words: [String; 2]| qemu.words.extend(words);
        let (accel, cpu) = match self.engine {
            Engine::Kvm => ("kvm", "host"),
            Engine::Software => ("tcg", "max"),
        };
        add(["-name".into(), self.spec.name.clone()]);
        add(["-machine".into(), format!("q35,accel={accel}")]);
        add(["-cpu".into(), cpu.into()]);
        add(["-smp".into(), self.spec.cpus.to_string()]);
        add(["-m".into(), format!("{}M", self.spec.memory_mib)]);
        if self.spec.efi {
            let code = self.paths.efi_code();
            let vars = self.paths.efi_vars();
            for (file, only) in [(code, ",readonly=on"), (vars, "")] {
                let drive = format!("if=pflash,format=raw,file={file}{only}");
                add(["-drive".into(), drive]);
            }
        }
        let root = self.paths.root_disk();
        // Room the guest frees stays taken: it was reserved for this machine.
        let drive = format!("if=virtio,format=qcow2,discard=ignore,file={root}");
        add(["-drive".into(), drive]);
        let seed = self.paths.seed();
        let drive = format!("if=virtio,format=raw,readonly=on,file={seed}");
        add(["-drive".into(), drive]);
        if self.spec.tools() {
            // The third, so /dev/vdc in the guest. As a `-device` it would
            // come first, and the firmware would try to boot from it.
            let file = self.paths.tools();
            let drive = format!("if=virtio,format=raw,readonly=on,file={file}");
            add(["-drive".into(), drive]);
        }
        // On every address of docker-mesh's namespace: pasta cannot reach a
        // port bound to loopback there. The box's firewall drops it from the
        // LAN, so only the box's own tunnel gets through.
        // The guest's network is not QEMU's usual 10.0.2.0/24: that is pasta's,
        // and a guest would look for whoever calls from there beside itself.
        let way_in = self.spec.port().map_or_else(String::new, |port| {
            format!(",hostfwd=tcp:0.0.0.0:{port}-:80")
        });
        let net = format!("user,id=net,ipv6=off,net=10.0.3.0/24{way_in}");
        add(["-netdev".into(), net]);
        add(["-device".into(), "virtio-net-pci,netdev=net".into()]);
        let monitor = self.paths.monitor();
        let monitor = format!("unix:{monitor},server=on,wait=off");
        add(["-qmp".into(), monitor]);
        qemu
    }
}

#[cfg(test)]
mod tests {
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
        .words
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
}
