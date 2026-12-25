//! `losos-ctl install`, the unattended installer: it repartitions every
//! fixed disk it finds. The planner, drive detection, key file and unlock
//! are losos-project/common's `losos-install-core` (its documentation says
//! why each load-bearing step is there); LosOS's own steps are [`Extra`],
//! run with the medium's console by `installer_io.rs`.

// What stays here is LosOS's own: `install-target.nix` (`TargetFile`
// in losos-installer-core, in `losos.*` option names), `--edgeless`, the seeded GPG keys, the
// problem report's client ID handed to the box, the mesh's configuration
// laid into the clone and the box recorded on the mirror, the box's name,
// and `--tang-edge`: the box's edge as a Tang server only this box can
// name the owner of (edge/registrar/src/tang.rs), a pin of its own in the
// Clevis policy, whose claim secret the plan carries into `/persist`
// beside the keyfile.

use losos_install_core::{
    Committer, Config, Drives, Format, Lsblk, Note, Paths, Refusal, System, Target, Unlock,
    UnlockKind, Until,
};
use losos_installer_core::edge::EdgeChoice;
use std::path::{Path, PathBuf};

pub use losos_install_core::{BlockDev, Plan, Step, Tang};
pub use losos_installer_core::target_file::{EdgeKey, Firmware, GpgKey, TangServer, TargetFile};

/// Smallest disk worth installing onto (1 GB).
pub const MIN_BYTES: u64 = 1_000_000_000;

/// The block device carrying the LUKS header: the `persist` logical volume of
/// the `persist-vg` volume group modules/disko.nix declares. The TPM2 token is
/// enrolled here, not on the opened mapping.
pub const LUKS_HEADER_DEVICE: &str = "/dev/persist-vg/persist";

/// Refused: an edgeless box would need the edge at every boot.
pub const EDGELESS_TANG_EDGE: &str =
    "--edgeless and --tang-edge contradict each other: an edgeless box cannot seal its disk to an edge";

/// Parse `--tang URL#THUMBPRINT`, in the shapes `losos.tpm.tang` accepts,
/// so a typo stops the install before any disk is touched.
///
/// # Errors
/// The argument is not a usable Tang server.
pub fn parse_tang(arg: &str) -> Result<Tang, String> {
    Tang::parse(arg).map_err(|e| format!("--tang {e}"))
}

// The edge is required on its own: as one of "any one will do" it would
// answer anywhere and make the home servers pointless.
/// The Tang server the edge at `base` answered with, checked for shape
/// since it goes into install-target.nix.
///
/// # Errors
/// The answer is not the edge's id and thumbprint.
pub fn edge_tang(base: &str, answer: &str) -> Result<Tang, String> {
    let tang = parse_tang(&EdgeKey::parse(answer)?.server(base))?;
    Ok(Tang {
        required: true,
        ..tang
    })
}

// ── Options and the plan ─────────────────────────────────────────────────────

/// Everything the planner needs. The path and URL fields are environment
/// overridable and filled in by the CLI layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub tpm: bool,
    /// Tang servers the TPM2 shares the key with. Empty: the TPM2 alone.
    pub tang: Vec<Tang>,
    /// Install for legacy BIOS (GRUB) rather than UEFI (systemd-boot). Resolved
    /// by the CLI layer from the running firmware unless forced.
    pub firmware: Firmware,
    pub drives: Option<Vec<String>>,
    pub no_install: bool,
    pub disko_script: Option<PathBuf>,
    pub emit_target: Option<PathBuf>,
    pub flake_url: String,
    /// The branch to clone: the release channel the box will follow
    /// (`losos.configRepo.upstream.branch`), so a new box starts on the
    /// version its first nightly update would take. `None` is the
    /// repository's default branch.
    pub flake_branch: Option<String>,
    pub flake_work: PathBuf,
    pub keyfile: PathBuf,
    pub target_rel: PathBuf,
    pub emit_file: PathBuf,
    /// The owner's GPG public keys, armoured, for terminal access
    /// (`losos.access.gpgKeys`). Checked by the CLI layer before they get
    /// here; empty on a stock medium.
    pub gpg_keys: Vec<String>,
    /// The GitHub App problem reports sign in with, from the medium's own
    /// credential (`report-client-id`), handed to the installed box. None
    /// on a medium built without one.
    pub report_client_id: Option<String>,
    /// The stage `losos-ctl provision` laid the mesh's configuration into.
    /// `Some` makes the plan chasing the provision variant: the staged
    /// overrides are laid into the clone, and the finished box is recorded on
    /// the mirror the install came from. The CLI is what guarantees the pair
    /// (stage, mirror, name) is complete; the planner re-checks it.
    pub provision_stage: Option<PathBuf>,
    /// The mirror the provision came from (`crate::autoprovision::MirrorPath::Branch`).
    pub mirror: Option<String>,
    /// The name this provisioned box takes on the mirror.
    pub box_name: Option<String>,
    /// Install the box with no edge (`--edgeless`, `losos.edgeless`,
    /// modules/edgeless.nix): written into install-target.nix so every later
    /// rebuild of `#install` keeps it. Never with an edge's Tang key.
    pub edgeless: bool,
    /// The edge the medium names for the box (`crate::install_edge`).
    pub official_edge: Option<String>,
    /// What the box is called (`losos.hostName`), written into the clone's
    /// `modules/overrides.nix` so the first boot already answers to it. Empty:
    /// the clone's own, which the plan leaves alone.
    pub host_name: String,
}

/// Where the installer leaves the report client ID for the installed box:
/// a `legacy` path of its credential (modules/problems.nix), so the box's
/// first boot seals it into /etc/credstore.encrypted and deletes this copy.
pub const REPORT_CLIENT_ID_HANDOVER: &str = "/mnt/persist/var/lib/losos/report-client-id";

/// LosOS's own steps in the plan, run by `install_console.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Extra {
    /// A line on the console.
    Log(String),
    /// Put the mesh's staged configuration into the clone: `stage`'s
    /// `overrides.nix` becomes the clone's own [`crate::autoprovision::MirrorPath::Overrides`],
    /// ahead of a `nixos-install` evaluation that builds it. Source
    /// directory, clone.
    LayProvision(PathBuf, PathBuf),
    /// Name the box: set `losos.hostName` in the clone's overrides (clone,
    /// name), after any mesh configuration was laid there.
    NameBox(PathBuf, String),
    /// Hand a file to the installed box: the report client ID.
    HandOver(PathBuf, String),
    /// Record the box on the mirror: stage, work dir, mirror, name. The
    /// clone already has the configuration to record; the push never makes
    /// an install fail.
    RegisterProvision(PathBuf, PathBuf, String, String),
}

/// What a keyfile install costs, in one line the owner sees on the console. The
/// handbook page says the rest; the admin pages and the box's own screen say
/// the same thing after the first boot.
pub const NO_TPM_WARNING: &str = "losos-install: warning: no TPM, so the disk key is on the unencrypted boot partition and anyone with this disk can read it. See https://losos.dasmat.us/reference/tpm";

// Neither flag means "use the chip if there is one": TPM2 is the default
// wherever it exists, the keyfile is what a box without one gets. `--tpm` on
// a machine with no chip is an error rather than a silent keyfile install,
// because the owner asked for a property the result would not have.
/// `--tpm` / `--no-tpm` against what the installer medium can see.
///
/// # Errors
/// `--tpm` was given and no chip is visible.
pub fn resolve_tpm(explicit: Option<bool>, present: bool) -> Result<bool, String> {
    Unlock::resolve(explicit, present)
        .map(|u| u == Unlock::Tpm)
        .map_err(|_| {
            "--tpm given but no TPM2 device (/dev/tpmrm0 or /dev/tpm0) is visible; enable the TPM in the firmware or install with --no-tpm"
                .to_string()
        })
}

// Three flows, in the order the flags are checked: `--emit-target` (write the
// file and stop), `--disko-script` (format and mount with a prebuilt script,
// used by the VM test), and the real install.
/// Turn options plus detected devices into an ordered plan.
///
/// # Errors
/// The options contradict each other or no drive can be used.
pub fn plan_install(opts: &Options, devs: &[BlockDev]) -> Result<Plan<Extra>, String> {
    opts.check()?;
    let lsblk = Lsblk {
        blockdevices: devs.to_vec(),
    };
    let drives = opts
        .drives()
        .resolve(&lsblk)
        .map_err(|r| Options::refusal(&r))?;
    let target = EdgeChoice::of(opts.edgeless, opts.official_edge.as_deref())?
        .mark(&opts.target_file(&drives).render());
    if let Some(f) = &opts.emit_target {
        return Ok(Plan(vec![
            Step::Note(Note::Drives(drives)),
            Step::WriteFile(f.clone(), target),
            Step::Custom(Extra::Log(format!("losos-install: wrote {}", f.display()))),
        ]));
    }
    opts.core(target)
        .plan(&lsblk)
        .map_err(|r| Options::refusal(&r))
}

impl Options {
    /// `install-target.nix` for this install on `drives`.
    fn target_file<'a>(&'a self, drives: &'a [String]) -> TargetFile<'a> {
        TargetFile {
            drives,
            tpm: self.tpm,
            tang: self
                .tang
                .iter()
                .map(|server| TangServer {
                    url: &server.url,
                    thumbprint: &server.thumbprint,
                    required: server.required,
                })
                .collect(),
            firmware: self.firmware,
            gpg_keys: &self.gpg_keys,
        }
    }

    /// The refusals that are LosOS's alone, before anything is planned.
    fn check(&self) -> Result<(), String> {
        if self.tang.iter().filter(|t| t.required).count() > 1 {
            return Err("--tang-edge names one edge".to_string());
        }
        if !self.tang.is_empty() && !self.tpm {
            return Err(
                "--tang needs the TPM2: the disk key is sealed to the chip AND a Tang server"
                    .to_string(),
            );
        }
        if self.provision_stage.is_some() {
            // The CLI is what assembles the trio the plan needs; this keeps
            // the planner honest against a caller that skipped its half.
            if self.mirror.is_none() || self.box_name.as_deref().is_none_or(str::is_empty) {
                return Err("a provision needs --mirror and a name".to_string());
            }
            if self.disko_script.is_some() {
                // The script flow formats from a fixed file and stops: there
                // is no clone to lay the mesh's configuration into, and a
                // half provision would lie about a box that is not there.
                return Err(
                    "provision runs a full install; it does not combine with a prebuilt disko script"
                        .to_string(),
                );
            }
            if self.emit_target.is_some() {
                return Err("provision cannot write a target file and stop; it installs the mesh's configuration".to_string());
            }
        }
        if self.edgeless && self.tang.iter().any(|t| t.required) {
            return Err(EDGELESS_TANG_EDGE.to_string());
        }
        Ok(())
    }

    /// The explicit drive list, or auto-detection over [`MIN_BYTES`].
    fn drives(&self) -> Drives {
        match &self.drives {
            Some(ds) => Drives::Named(ds.clone()),
            None => Drives::Detect {
                min_bytes: MIN_BYTES,
            },
        }
    }

    /// A refusal in the words of LosOS's flags.
    fn refusal(r: &Refusal) -> String {
        match r {
            Refusal::NoDrives => "--drives given but empty".to_string(),
            Refusal::NoCandidates => "no candidate fixed disks found (whole disks, non-removable, >1GB, not mounted); pass --drives to override".to_string(),
            other => other.to_string(),
        }
    }

    /// How the volume opens: the TPM2 with the Tang servers as Clevis pins,
    /// the TPM2 alone, or the key file in the initrd.
    fn unlock(&self) -> Unlock {
        match (self.tpm, self.tang.is_empty()) {
            (true, false) => Unlock::Clevis(self.tang.clone()),
            (true, true) => Unlock::Tpm,
            (false, _) => Unlock::Keyfile,
        }
    }

    /// common's options for this install: LosOS's paths, the `#install`
    /// configuration, the GHCR cache proxy as the substituter, and LosOS's
    /// own steps around the format and after the install.
    fn core(&self, target: String) -> losos_install_core::Options<Extra> {
        let script = self.disko_script.clone();
        let work = self.flake_work.clone();
        let mut before = Vec::new();
        let mut after = Vec::new();
        if script.is_none() {
            if let Some(stage) = &self.provision_stage {
                let (mirror, name) = (
                    self.mirror.clone().unwrap_or_default(),
                    self.box_name.clone().unwrap_or_default(),
                );
                before.push(Extra::Log(format!(
                    "autoprovision: installing the mesh's configuration ({mirror}) as {name}"
                )));
                before.push(Extra::LayProvision(stage.clone(), work.clone()));
                // After the configuration is on the disk, so the record the
                // mirror gains is one of a box that exists.
                after.push(Extra::RegisterProvision(
                    stage.clone(),
                    work.clone(),
                    mirror,
                    name,
                ));
            }
            if !self.host_name.is_empty() {
                before.push(Extra::Log(format!(
                    "losos-install: this box is called {} ({0}.local)",
                    self.host_name
                )));
                before.push(Extra::NameBox(work.clone(), self.host_name.clone()));
            }
        }
        if let Some(id) = &self.report_client_id {
            after.insert(
                0,
                Extra::HandOver(PathBuf::from(REPORT_CLIENT_ID_HANDOVER), id.clone()),
            );
        }
        losos_install_core::Options {
            drives: self.drives(),
            unlock: self.unlock(),
            paths: Paths::impermanent(
                Path::new("/mnt"),
                "persist",
                &self.keyfile,
                Path::new(LUKS_HEADER_DEVICE),
            ),
            config: script.is_none().then(|| Config::Clone {
                url: self.flake_url.clone(),
                branch: self.flake_branch.clone(),
            }),
            target: Some(Target {
                path: match &script {
                    Some(_) => self.emit_file.clone(),
                    None => self.target_rel.clone(),
                },
                text: target,
            }),
            format: script.map_or_else(|| Format::Flake("install".into()), Format::Script),
            system: System::Flake("install".into(), Options::substituters()),
            until: match (&self.disko_script, self.no_install) {
                (Some(_), _) => Until::Formatted,
                (None, true) => Until::Mounted,
                (None, false) => Until::Installed,
            },
            persist_secrets: self
                .tang
                .iter()
                .any(|t| t.required)
                .then(|| staged_claim(&self.keyfile))
                .into_iter()
                .collect(),
            work,
            before_format: before,
            after_install: after,
        }
    }

    /// The GHCR cache proxy serves signed on-demand artifacts. Passed
    /// explicitly so nixos-install uses it even when the invocation overrides
    /// options; the running medium's modules/cache.nix sets the same list, so
    /// a nix.conf override on the target cannot skip the proxy.
    fn substituters() -> Vec<(String, String)> {
        [
            ("extra-substituters", "http://127.0.0.1:8787"),
            ("fallback", "false"),
            ("always-allow-substitutes", "true"),
        ]
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
    }

    /// Who commits the configuration laid on the box.
    #[must_use]
    pub fn committer() -> Committer {
        Committer {
            name: "losos-install".into(),
            email: "losos@local".into(),
            message: "losos install".into(),
        }
    }

    /// What the console says for a note of the plan.
    #[must_use]
    pub fn note_text(&self, note: &Note) -> String {
        match note {
            Note::Drives(ds) => format!("losos-install: target drives: {}", ds.join(" ")),
            Note::Unlock(UnlockKind::Clevis) => format!(
                "losos-install: unlock: TPM2 and a Tang server on this network ({}); recovery key kept inside /persist",
                self.tang.iter().map(|t| t.url.as_str()).collect::<Vec<_>>().join(", ")
            ),
            Note::Unlock(UnlockKind::Tpm) => "losos-install: unlock: TPM2 (disk key sealed to the chip; recovery key kept inside /persist)".to_string(),
            Note::Unlock(UnlockKind::Keyfile) => "losos-install: unlock: keyfile in the initrd (no TPM2 chip, or --no-tpm)".to_string(),
            Note::KeyOnBootPartition => NO_TPM_WARNING.to_string(),
            Note::Stopped(Until::Formatted) => "losos-install: format+mount complete (test mode, no install).".to_string(),
            Note::Stopped(Until::Mounted) => "losos-install: --no-install set; stopping after disko. /mnt is ready.".to_string(),
            Note::Stopped(Until::Installed) | Note::Done => "losos-install: done. Remove the install medium and reboot into the installed system.".to_string(),
        }
    }
}

/// Where the box's key on its edge is staged, `{"url", "claim"}`: the
/// address and the secret that names this box's owner to it. Beside the
/// keyfile, and kept beside it inside `/persist`, where
/// `losos-tang-edge-owner` (modules/network-unlock.nix) reads it.
#[must_use]
pub fn staged_claim(keyfile: &Path) -> PathBuf {
    keyfile.with_file_name("tang-edge.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use losos_install_core::{ClevisPolicy, Mountpoints, Removable};

    /// What the plan says on the console, in order.
    fn logs(o: &Options, acts: &[Step<Extra>]) -> Vec<String> {
        acts.iter()
            .filter_map(|a| match a {
                Step::Note(n) => Some(o.note_text(n)),
                Step::Custom(Extra::Log(t)) => Some(t.clone()),
                _ => None,
            })
            .collect()
    }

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
            mirror: None,
            box_name: None,
            edgeless: false,
            official_edge: None,
            host_name: String::new(),
        }
    }

    #[test]
    fn an_edgeless_install_writes_the_switch_and_a_stock_one_does_not() {
        let stock = plan_install(&opts(), &targets()).unwrap().0;
        let o = Options {
            edgeless: true,
            ..opts()
        };
        let edgeless = plan_install(&o, &targets()).unwrap().0;
        let target = |acts: &[Step<Extra>]| {
            acts.iter()
                .find_map(|a| match a {
                    Step::WriteFile(p, body) if p.ends_with("install-target.nix") => {
                        Some(body.clone())
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert!(!target(&stock).contains("edgeless"));
        let t = target(&edgeless);
        assert!(t.ends_with("  losos.edgeless = true;\n}\n"), "{t}");
        assert_eq!(t.matches('{').count(), t.matches('}').count());
    }

    #[test]
    fn a_mediums_edge_is_written_or_refused_before_any_disk() {
        let named = |url: &str, edgeless| {
            let o = Options {
                official_edge: Some(url.into()),
                emit_target: Some(PathBuf::from("/t")),
                edgeless,
                ..opts()
            };
            plan_install(&o, &targets()).map(|p| format!("{:?}", p.0))
        };
        let plan = named("https://edge.test", false).unwrap();
        assert!(plan.contains("registrarUrl = lib.mkDefault"), "{plan}");
        let typed = named("https://edge.test", true).unwrap();
        assert!(typed.contains("losos.edgeless = true;") && !typed.contains("registrarUrl"));
        assert!(named("edge.test", false).is_err());
    }

    #[test]
    fn an_edgeless_install_refuses_an_edge_tang_key() {
        let o = Options {
            edgeless: true,
            tpm: true,
            tang: vec![Tang {
                url: "https://register.example/tang/box".into(),
                thumbprint: "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk".into(),
                required: true,
            }],
            ..opts()
        };
        assert_eq!(
            plan_install(&o, &targets()).unwrap_err(),
            EDGELESS_TANG_EDGE
        );
    }

    #[test]
    fn the_report_client_id_goes_to_the_box_only_when_the_medium_has_one() {
        let handover = |a: &Step<Extra>| matches!(a, Step::Custom(Extra::HandOver(p, _)) if p == Path::new(REPORT_CLIENT_ID_HANDOVER));
        let acts = plan_install(&opts(), &targets()).unwrap().0;
        assert!(!acts.iter().any(handover));

        let o = Options {
            report_client_id: Some("Iv23test".into()),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let at = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
        let written = at(&handover);
        // Into /persist once nixos-install has made the tree, never onto
        // the throwaway /mnt tmpfs.
        assert!(at(&|a| matches!(a, Step::Install(..))) < written);
        assert!(matches!(&acts[written], Step::Custom(Extra::HandOver(_, id)) if id == "Iv23test"));
        assert!(REPORT_CLIENT_ID_HANDOVER.starts_with("/mnt/persist/"));
    }

    #[test]
    fn the_box_is_named_in_the_clone_before_anything_builds_it() {
        let unnamed = plan_install(&opts(), &targets()).unwrap().0;
        assert!(!unnamed
            .iter()
            .any(|a| matches!(a, Step::Custom(Extra::NameBox(..)))));
        let o = Options {
            host_name: "calm-losos".into(),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let at = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
        let named = at(
            &|a| matches!(a, Step::Custom(Extra::NameBox(w, n)) if *w == o.flake_work && n == "calm-losos"),
        );
        assert!(at(&|a| matches!(a, Step::FetchConfig(..))) < named);
        assert!(named < at(&|a| matches!(a, Step::Format(Format::Flake(_), _))));
        assert!(named < at(&|a| matches!(a, Step::Install(..))));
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
            size: GI,
            rm: Removable(false),
            dev_type: "part".into(),
            mountpoints: Mountpoints(mps.iter().map(std::string::ToString::to_string).collect()),
            children: vec![],
        }
    }

    const GI: u64 = 1024 * 1024 * 1024;

    fn targets() -> Vec<BlockDev> {
        vec![
            disk("vda", 8 * GI, vec![part("vda1", &["/"])]),
            disk("vdb", 2 * GI, vec![]),
            disk("vdc", 2 * GI, vec![]),
            disk("vdd", 2 * GI, vec![]),
        ]
    }

    fn index_of(acts: &[Step<Extra>], pred: impl Fn(&Step<Extra>) -> bool) -> usize {
        acts.iter().position(pred).unwrap_or(acts.len())
    }

    #[test]
    fn finds_the_empty_disks_and_skips_the_mounted_root() {
        assert_eq!(
            Lsblk {
                blockdevices: targets()
            }
            .candidates(MIN_BYTES),
            vec!["/dev/vdb", "/dev/vdc", "/dev/vdd"]
        );
    }

    #[test]
    fn excludes_removable_tiny_and_non_disk_devices() {
        let mut removable = disk("sda", 2 * GI, vec![]);
        removable.rm = Removable(true);
        let tiny = disk("sdb", 500 * 1024 * 1024, vec![]);
        let mut loop0 = disk("loop0", 4 * GI, vec![]);
        loop0.dev_type = "loop".into();

        let mut devs = targets();
        devs.extend([removable, tiny, loop0]);
        assert_eq!(
            Lsblk { blockdevices: devs }.candidates(MIN_BYTES),
            vec!["/dev/vdb", "/dev/vdc", "/dev/vdd"]
        );
    }

    #[test]
    fn accepts_boolean_rm_from_modern_lsblk() {
        let json = r#"{"blockdevices":[
            {"name":"loop0","size":1876725760,"rm":false,"type":"loop","mountpoints":["/nix/.ro-store"]},
            {"name":"nvme0n1","size":512110190592,"rm":false,"type":"disk","mountpoints":[],"children":[
              {"name":"nvme0n1p1","size":512110190592,"rm":false,"type":"part","mountpoints":["/"]}]},
            {"name":"sdb","size":2000398934016,"rm":false,"type":"disk","mountpoints":[]},
            {"name":"sdc","size":2000398934016,"rm":true,"type":"disk","mountpoints":[]}]}"#;
        let out = Lsblk::parse(json).unwrap();
        assert_eq!(out.candidates(MIN_BYTES), vec!["/dev/sdb"]);
    }

    #[test]
    fn accepts_legacy_integer_rm() {
        let json = r#"{"blockdevices":[
            {"name":"sdb","size":2000398934016,"rm":0,"type":"disk","mountpoints":[]},
            {"name":"sdc","size":2000398934016,"rm":1,"type":"disk","mountpoints":[]}]}"#;
        let out = Lsblk::parse(json).unwrap();
        assert_eq!(out.candidates(MIN_BYTES), vec!["/dev/sdb"]);
    }

    #[test]
    fn tolerates_null_mountpoints_and_the_legacy_singular_key() {
        let json = r#"{"blockdevices":[
            {"name":"sdb","size":2000398934016,"rm":0,"type":"disk","mountpoints":[null]},
            {"name":"sdc","size":2000398934016,"rm":0,"type":"disk","mountpoint":"/boot"}]}"#;
        let out = Lsblk::parse(json).unwrap();
        // sdb's null mountpoint means "unmounted"; sdc really is mounted.
        assert_eq!(out.candidates(MIN_BYTES), vec!["/dev/sdb"]);
    }

    #[test]
    fn emit_target_writes_and_stops_before_touching_disks() {
        let o = Options {
            emit_target: Some(PathBuf::from("/tmp/detected.nix")),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        assert!(acts.iter().any(|a| matches!(a, Step::WriteFile(..))));
        for bad in &acts {
            assert!(!matches!(
                bad,
                Step::Format(Format::Flake(_) | Format::Script(_), _)
                    | Step::FetchConfig(..)
                    | Step::Install(..)
            ));
        }
    }

    #[test]
    fn disko_script_ensures_the_keyfile_and_skips_the_install() {
        let o = Options {
            disko_script: Some(PathBuf::from("/etc/losos/disko-script")),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        assert!(acts.iter().any(|a| matches!(a, Step::EnsureKeyfile(_))));
        assert!(acts
            .iter()
            .any(|a| matches!(a, Step::Format(Format::Script(_), _))));
        assert!(!acts.iter().any(|a| matches!(a, Step::Install(..))));
    }

    #[test]
    fn tpm_mode_keeps_the_keyfile_off_the_esp_and_enrols_before_installing() {
        let o = Options {
            tpm: true,
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        // Both modes format from the same random keyfile, unattended.
        assert!(acts.iter().any(|a| matches!(a, Step::EnsureKeyfile(_))));
        // The chroot copy is the one the bootloader install bakes into the
        // initrd on the ESP; it must not exist on the TPM path.
        let copies: Vec<&PathBuf> = acts
            .iter()
            .filter_map(|a| match a {
                Step::CopySecret(_, dst) => Some(dst),
                _ => None,
            })
            .collect();
        assert_eq!(
            copies,
            vec![&PathBuf::from("/mnt/persist/etc/keys/persist-keyfile")]
        );
        // The token is sealed from that keyfile, on the header device, after
        // the format and before the slow install.
        let pos = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
        let disko = pos(&|a| matches!(a, Step::Format(Format::Flake(_), _)));
        let enrol = pos(&|a| matches!(a, Step::EnrollTpm(..)));
        let install = pos(&|a| matches!(a, Step::Install(..)));
        assert!(disko < enrol && enrol < install, "{acts:?}");
        assert_eq!(
            acts[enrol],
            Step::EnrollTpm(
                PathBuf::from(LUKS_HEADER_DEVICE),
                PathBuf::from("/etc/keys/persist-keyfile")
            )
        );
        // ...and the store still has to be bound through /persist.
        assert!(acts.iter().any(|a| matches!(a, Step::BindMount(..))));
    }

    fn home_tang() -> Tang {
        parse_tang("http://tang.lan:7500#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk").unwrap()
    }

    #[test]
    fn tang_mode_binds_with_clevis_instead_of_a_token_and_stages_the_jwe() {
        let o = Options {
            tpm: true,
            tang: vec![home_tang()],
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        // No systemd TPM2 token: disko.nix leaves tpm2-device= off crypttab
        // in this mode, and a token nobody reads is one more way in.
        assert!(!acts.iter().any(|a| matches!(a, Step::EnrollTpm(..))));
        let pos = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
        let disko = pos(&|a| matches!(a, Step::Format(Format::Flake(_), _)));
        let bind = pos(&|a| matches!(a, Step::SealClevis(..)));
        let install = pos(&|a| matches!(a, Step::Install(..)));
        assert!(disko < bind && bind < install, "{acts:?}");
        let Step::SealClevis(key, jwe, ClevisPolicy(policy)) = &acts[bind] else {
            unreachable!()
        };
        assert_eq!(key, &PathBuf::from("/etc/keys/persist-keyfile"));
        assert_eq!(jwe, &PathBuf::from("/etc/keys/persist.jwe"));
        let policy: serde_json::Value = serde_json::from_str(policy).unwrap();
        assert_eq!(policy["t"], 2);
        assert_eq!(policy["pins"]["tpm2"], serde_json::json!({}));
        assert_eq!(policy["pins"]["sss"]["t"], 1);
        assert_eq!(
            policy["pins"]["sss"]["pins"]["tang"][0]["url"],
            "http://tang.lan:7500"
        );
        // The keyfile stays only inside /persist; the JWE goes to both places,
        // the chroot copy before nixos-install bakes it into the initrd.
        let copies: Vec<(usize, &PathBuf)> = acts
            .iter()
            .enumerate()
            .filter_map(|(i, a)| match a {
                Step::CopySecret(_, dst) => Some((i, dst)),
                _ => None,
            })
            .collect();
        let dsts: Vec<&PathBuf> = copies.iter().map(|(_, d)| *d).collect();
        assert_eq!(
            dsts,
            vec![
                &PathBuf::from("/mnt/etc/keys/persist.jwe"),
                &PathBuf::from("/mnt/persist/etc/keys/persist-keyfile"),
                &PathBuf::from("/mnt/persist/etc/keys/persist.jwe"),
            ]
        );
        assert!(copies.iter().all(|(i, _)| *i < install));
        // The target file names the server, so rebuilds keep the mode.
        let target = acts
            .iter()
            .find_map(|a| match a {
                Step::WriteFile(_, t) => Some(t.clone()),
                _ => None,
            })
            .unwrap();
        assert!(target.contains(
            "  losos.tpm.tang = [\n    { url = \"http://tang.lan:7500\"; thumbprint = \"x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk\"; }\n  ];\n"
        ));
    }

    #[test]
    fn tang_without_the_tpm_is_refused_before_any_disk_is_touched() {
        let o = Options {
            tpm: false,
            tang: vec![home_tang()],
            ..opts()
        };
        assert!(plan_install(&o, &targets()).unwrap_err().contains("TPM2"));
    }

    const EDGE_ANSWER: &str = r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs"}"#;

    #[test]
    fn the_edge_is_a_pin_of_its_own_and_its_claim_goes_into_persist() {
        let edge = edge_tang(
            &EdgeKey::address("https://register.example/").unwrap(),
            EDGE_ANSWER,
        )
        .unwrap();
        assert!(edge.required);
        assert_eq!(
            edge.url,
            "https://register.example/tang/0123456789abcdef0123456789abcdef"
        );
        // The edge alone: the TPM2 AND the edge.
        let policy: serde_json::Value =
            serde_json::from_str(&ClevisPolicy::new(std::slice::from_ref(&edge)).0).unwrap();
        assert_eq!(policy["t"], 2);
        assert_eq!(policy["pins"]["tang"][0]["url"], edge.url.as_str());
        assert!(policy["pins"].get("sss").is_none());
        // With a home server too, all three: a box carried away fails the
        // home server, and a box reported stolen fails the edge.
        let both = vec![home_tang(), edge.clone()];
        let policy: serde_json::Value = serde_json::from_str(&ClevisPolicy::new(&both).0).unwrap();
        assert_eq!(policy["t"], 3);
        assert_eq!(policy["pins"]["sss"]["t"], 1);
        assert_eq!(
            policy["pins"]["sss"]["pins"]["tang"][0]["url"],
            "http://tang.lan:7500"
        );
        assert_eq!(policy["pins"]["tang"].as_array().unwrap().len(), 1);

        let o = Options {
            tpm: true,
            tang: both,
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let install = acts
            .iter()
            .position(|a| matches!(a, Step::Install(..)))
            .unwrap();
        let claim = acts
            .iter()
            .position(|a| {
                matches!(a, Step::CopySecret(src, dst)
                    if src == &PathBuf::from("/etc/keys/tang-edge.json")
                        && dst == &PathBuf::from("/mnt/persist/etc/keys/tang-edge.json"))
            })
            .unwrap();
        assert!(claim < install);
        let target = acts
            .iter()
            .find_map(|a| match a {
                Step::WriteFile(_, t) => Some(t.clone()),
                _ => None,
            })
            .unwrap();
        assert!(target.contains(
            "    { url = \"https://register.example/tang/0123456789abcdef0123456789abcdef\"; thumbprint = \"0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs\"; edge = true; }\n"
        ));
        // A box without the edge carries no claim.
        let o = Options {
            tpm: true,
            tang: vec![home_tang()],
            ..opts()
        };
        assert!(!plan_install(&o, &targets())
            .unwrap()
            .0
            .iter()
            .any(|a| matches!(a, Step::CopySecret(src, _) if src.ends_with("tang-edge.json"))));
        // One edge.
        let o = Options {
            tpm: true,
            tang: vec![edge.clone(), edge],
            ..opts()
        };
        assert!(plan_install(&o, &targets()).is_err());
    }

    #[test]
    fn an_edge_answer_that_could_end_a_string_is_refused() {
        for bad in [
            r#"{"id":"../../x","thumbprint":"0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs"}"#,
            r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"short"}"#,
            r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"0_JX_0smhrUKXWw8gE19kBbQBY\"; x"}"#,
            "not json",
        ] {
            assert!(edge_tang("https://r.example", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn tang_arguments_are_checked_like_the_option() {
        assert_eq!(home_tang().url, "http://tang.lan:7500");
        for bad in [
            "http://tang.lan:7500",
            "tang.lan#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
            "http://#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
            "http://tang.lan\"; x = 1;#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
            "http://tang.lan/${x}#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
            "http://tang.lan#short",
            "http://tang.lan#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7Xy\"",
        ] {
            assert!(parse_tang(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn keyfile_mode_bakes_the_key_into_the_initrd_and_never_touches_the_tpm() {
        let acts = plan_install(&opts(), &targets()).unwrap().0;
        assert!(!acts.iter().any(|a| matches!(a, Step::EnrollTpm(..))));
        let copies: Vec<&PathBuf> = acts
            .iter()
            .filter_map(|a| match a {
                Step::CopySecret(_, dst) => Some(dst),
                _ => None,
            })
            .collect();
        assert_eq!(
            copies,
            vec![
                &PathBuf::from("/mnt/etc/keys/persist-keyfile"),
                &PathBuf::from("/mnt/persist/etc/keys/persist-keyfile")
            ]
        );
        // Both copies precede nixos-install: the chroot one is read by the
        // bootloader install.
        let install = acts
            .iter()
            .position(|a| matches!(a, Step::Install(..)))
            .unwrap();
        assert!(acts[..install]
            .iter()
            .any(|a| matches!(a, Step::CopySecret(..))));
    }

    #[test]
    fn disko_script_mode_enrols_the_tpm_too() {
        // nix/tests/tpm.nix drives this seam with swtpm, so the test-mode flow
        // has to seal the token just like the real one, right after the
        // prebuilt script formats.
        let o = Options {
            tpm: true,
            disko_script: Some(PathBuf::from("/etc/losos/disko-script")),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let script = acts
            .iter()
            .position(|a| matches!(a, Step::Format(Format::Script(_), _)))
            .unwrap();
        // The "sealing" line is the console's now, said as the step runs.
        assert!(matches!(acts[script + 1], Step::EnrollTpm(..)));
        assert!(!acts.iter().any(|a| matches!(a, Step::Install(..))));
    }

    #[test]
    fn tpm_is_the_default_where_a_chip_exists_and_an_error_where_it_is_forced_without_one() {
        assert_eq!(resolve_tpm(None, true), Ok(true));
        assert_eq!(resolve_tpm(None, false), Ok(false));
        assert_eq!(resolve_tpm(Some(false), true), Ok(false));
        assert_eq!(resolve_tpm(Some(true), true), Ok(true));
        assert!(resolve_tpm(Some(true), false)
            .unwrap_err()
            .contains("--no-tpm"));
    }

    #[test]
    fn the_clone_is_the_channel_the_box_will_follow() {
        let acts = plan_install(&opts(), &targets()).unwrap().0;
        let clone = acts
            .iter()
            .find_map(|a| match a {
                Step::FetchConfig(Config::Clone { url, branch }, _) => {
                    Some((url.as_str(), branch.as_deref()))
                }
                _ => None,
            })
            .expect("the plan clones the flake");
        assert_eq!(
            clone,
            (
                "https://github.com/dasmatus/losos.git",
                Some("channel/daily")
            )
        );
    }

    /// A provision lays the mesh's staged configuration into the clone
    /// before disko formats, and records the box on the mirror only after
    /// the tree is on the disk.
    #[test]
    fn a_provision_installs_the_mesh_config_and_registers_the_box_last() {
        let o = Options {
            provision_stage: Some(PathBuf::from("/run/losos-provision")),
            mirror: Some("https://mirror.example.org/mesh.git".into()),
            box_name: Some("box-1".into()),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let write_target = index_of(&acts, |a| matches!(a, Step::WriteFile(..)));
        let lay = index_of(&acts, |a| {
            matches!(a, Step::Custom(Extra::LayProvision(..)))
        });
        let disko = index_of(&acts, |a| matches!(a, Step::Format(Format::Flake(_), _)));
        let lay_flake = index_of(&acts, |a| matches!(a, Step::LayConfig(..)));
        let register = index_of(&acts, |a| {
            matches!(a, Step::Custom(Extra::RegisterProvision(..)))
        });

        assert!(acts
            .iter()
            .any(|a| matches!(a, Step::Custom(Extra::Log(t)) if t.contains("box-1"))));
        assert!(
            write_target < lay && lay < disko,
            "the mesh's overrides must ride the clone disko formats from"
        );
        assert!(
            disko < register,
            "the registration comes after destructive work, never before"
        );
        assert!(
            lay_flake < register,
            "the tree is on the disk when it is recorded"
        );
        match &acts[register] {
            Step::Custom(Extra::RegisterProvision(stage, _, mirror, name)) => {
                assert_eq!(stage.as_os_str(), "/run/losos-provision");
                assert_eq!(mirror.as_str(), "https://mirror.example.org/mesh.git");
                assert_eq!(name.as_str(), "box-1");
            }
            other => panic!("expected the registration, got {other:?}"),
        }
    }

    /// The stock plan carries no provision actions; the trio is complete or
    /// the plan refuses at all.
    #[test]
    fn a_provision_needs_its_mirror_its_name_and_a_full_install() {
        let stage = PathBuf::from("/run/losos-provision");
        let stage_opts = |m: Option<&str>, n: Option<&str>| Options {
            provision_stage: Some(stage.clone()),
            mirror: m.map(Into::into),
            box_name: n.map(Into::into),
            ..opts()
        };
        assert_eq!(
            plan_install(&stage_opts(None, Some("box-1")), &targets()),
            Err("a provision needs --mirror and a name".to_string())
        );
        assert_eq!(
            plan_install(&stage_opts(Some("https://mirror/x"), None), &targets()),
            Err("a provision needs --mirror and a name".to_string())
        );
        let script = PathBuf::from("/tmp/disko.json");
        let o = Options {
            disko_script: Some(script.clone()),
            ..stage_opts(Some("https://mirror/x"), Some("box-1"))
        };
        assert!(plan_install(&o, &targets())
            .unwrap_err()
            .contains("full install"));
        let o = Options {
            emit_target: Some(PathBuf::from("/tmp/target.nix")),
            ..stage_opts(Some("https://mirror/x"), Some("box-1"))
        };
        assert!(plan_install(&o, &targets())
            .unwrap_err()
            .contains("target file"));
        // No stage set: the plan never behaves as a provision.
        let acts = plan_install(&opts(), &targets()).unwrap().0;
        assert!(!acts
            .iter()
            .any(|a| matches!(a, Step::Custom(Extra::LayProvision(..)))));
        assert!(!acts
            .iter()
            .any(|a| matches!(a, Step::Custom(Extra::RegisterProvision(..)))),);
    }

    #[test]
    fn full_path_runs_every_stage() {
        let acts = plan_install(&opts(), &targets()).unwrap().0;
        for want in [
            matches!(acts[0], Step::Note(_)),
            acts.iter().any(|a| matches!(a, Step::EnsureKeyfile(_))),
            acts.iter().any(|a| matches!(a, Step::FetchConfig(..))),
            acts.iter()
                .any(|a| matches!(a, Step::Format(Format::Flake(_), _))),
            acts.iter().any(|a| matches!(a, Step::Install(..))),
            acts.iter().any(|a| matches!(a, Step::LayConfig(..))),
            acts.iter().any(|a| matches!(a, Step::CopySecret(..))),
        ] {
            assert!(want);
        }
    }

    /// The ordering guarantees. These are the assertions that would have caught
    /// the "empty store on first boot" and "bootloader install fails" bugs.
    #[test]
    fn staging_precedes_nixos_install() {
        let acts = plan_install(&opts(), &targets()).unwrap().0;
        let install = index_of(&acts, |a| matches!(a, Step::Install(..)));
        let bind = index_of(&acts, |a| matches!(a, Step::BindMount(..)));
        let disko = index_of(&acts, |a| matches!(a, Step::Format(Format::Flake(_), _)));
        let lay = index_of(&acts, |a| matches!(a, Step::LayConfig(..)));

        assert!(acts.contains(&Step::BindMount(
            PathBuf::from("/mnt/persist/nix"),
            PathBuf::from("/mnt/nix")
        )));
        assert!(disko < bind, "the bind needs /mnt/persist mounted first");
        assert!(
            bind < install,
            "the store must be bound before it is filled"
        );
        assert!(install < lay);

        let chroot_key = index_of(
            &acts,
            |a| matches!(a, Step::CopySecret(_, d) if d == Path::new("/mnt/etc/keys/persist-keyfile")),
        );
        let persist_key = index_of(
            &acts,
            |a| matches!(a, Step::CopySecret(_, d) if d == Path::new("/mnt/persist/etc/keys/persist-keyfile")),
        );
        assert!(
            chroot_key < install,
            "the chrooted bootloader install reads this path"
        );
        assert!(persist_key < install);
    }

    #[test]
    fn no_install_still_binds_so_mnt_is_really_ready() {
        let o = Options {
            no_install: true,
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        assert!(acts
            .iter()
            .any(|a| matches!(a, Step::Format(Format::Flake(_), _))));
        assert!(acts.iter().any(|a| matches!(a, Step::BindMount(..))));
        assert!(!acts.iter().any(|a| matches!(a, Step::Install(..))));
        assert!(!acts.iter().any(|a| matches!(a, Step::LayConfig(..))));
    }

    #[test]
    fn no_run_ends_with_a_manual_enrolment_hint() {
        // The old TPM path told the owner to run systemd-cryptenroll by hand
        // after the first boot, on a box with no shell. Nothing may say that
        // any more: enrolment is an action in the plan, not a chore.
        for tpm in [false, true] {
            let o = Options { tpm, ..opts() };
            let acts = plan_install(&o, &targets()).unwrap().0;
            let logs = logs(&o, &acts);
            assert!(logs.iter().any(|l| l.contains("done")));
            assert!(!logs.iter().any(|l| l.contains("passphrase")), "{logs:?}");
            assert_eq!(
                logs.iter().any(|l| l.contains("unlock: TPM2")),
                tpm,
                "{logs:?}"
            );
        }
    }

    #[test]
    fn a_keyfile_install_warns_and_the_warning_is_the_last_line_before_done() {
        for tpm in [false, true] {
            let o = Options { tpm, ..opts() };
            let acts = plan_install(&o, &targets()).unwrap().0;
            let logs = logs(&o, &acts);
            let warned = logs.iter().filter(|l| l.as_str() == NO_TPM_WARNING).count();
            assert_eq!(warned, if tpm { 0 } else { 2 }, "{logs:?}");
            if !tpm {
                let n = logs.len();
                assert_eq!(logs[n - 2].as_str(), NO_TPM_WARNING, "{logs:?}");
                assert!(logs[n - 1].contains("done"), "{logs:?}");
            }
        }
    }

    #[test]
    fn no_candidates_is_an_error_not_an_empty_wipe() {
        let mounted = vec![disk("vda", 8 * GI, vec![part("vda1", &["/"])])];
        assert!(plan_install(&opts(), &mounted).is_err());
    }

    #[test]
    fn explicit_drives_bypass_detection() {
        let o = Options {
            drives: Some(vec!["/dev/nvme0n1".into()]),
            ..opts()
        };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let rendered = acts.iter().find_map(|a| match a {
            Step::WriteFile(_, t) => Some(t.clone()),
            _ => None,
        });
        assert!(rendered.unwrap().contains("/dev/nvme0n1"));
    }

    #[test]
    fn empty_drives_list_is_rejected() {
        let o = Options {
            drives: Some(vec![]),
            ..opts()
        };
        assert!(plan_install(&o, &targets()).is_err());
    }
}
