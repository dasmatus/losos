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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(tpm, drives, no_install, disko_script, emit_target, keyfile, host_name),
    set(edgeless, host_name),
    edit(tang),
    build
)]
pub struct Options {
    tpm: bool,
    /// Tang servers the TPM2 shares the key with. Empty: the TPM2 alone.
    tang: Vec<Tang>,
    /// Install for legacy BIOS (GRUB) rather than UEFI (systemd-boot). Resolved
    /// by the CLI layer from the running firmware unless forced.
    firmware: Firmware,
    drives: Option<Vec<String>>,
    no_install: bool,
    disko_script: Option<PathBuf>,
    emit_target: Option<PathBuf>,
    flake_url: String,
    /// The branch to clone: the release channel the box will follow
    /// (`losos.configRepo.upstream.branch`), so a new box starts on the
    /// version its first nightly update would take. `None` is the
    /// repository's default branch.
    flake_branch: Option<String>,
    flake_work: PathBuf,
    keyfile: PathBuf,
    target_rel: PathBuf,
    emit_file: PathBuf,
    /// The owner's GPG public keys, armoured, for terminal access
    /// (`losos.access.gpgKeys`). Checked by the CLI layer before they get
    /// here; empty on a stock medium.
    gpg_keys: Vec<String>,
    /// The GitHub App problem reports sign in with, from the medium's own
    /// credential (`report-client-id`), handed to the installed box. None
    /// on a medium built without one.
    report_client_id: Option<String>,
    /// The stage `losos-ctl provision` laid the mesh's configuration into.
    /// `Some` makes the plan chasing the provision variant: the staged
    /// overrides are laid into the clone, and the finished box is recorded on
    /// the mirror the install came from. The CLI is what guarantees the pair
    /// (stage, mirror, name) is complete; the planner re-checks it.
    provision_stage: Option<PathBuf>,
    /// The mirror the provision came from (`crate::autoprovision::MirrorPath::Branch`).
    mirror: Option<String>,
    /// The name this provisioned box takes on the mirror.
    box_name: Option<String>,
    /// Install the box with no edge (`--edgeless`, `losos.edgeless`,
    /// modules/edgeless.nix): written into install-target.nix so every later
    /// rebuild of `#install` keeps it. Never with an edge's Tang key.
    edgeless: bool,
    /// The edge the medium names for the box (`crate::install_edge`).
    official_edge: Option<String>,
    /// What the box is called (`losos.hostName`), written into the clone's
    /// `modules/overrides.nix` so the first boot already answers to it. Empty:
    /// the clone's own, which the plan leaves alone.
    host_name: String,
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
        .wanted_drives()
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
        TargetFile::build()
            .drives(drives)
            .tpm(self.tpm)
            .tang(
                self.tang
                    .iter()
                    .map(|server| {
                        TangServer::build()
                            .url(&server.url)
                            .thumbprint(&server.thumbprint)
                            .required(server.required)
                            .done()
                    })
                    .collect(),
            )
            .firmware(self.firmware)
            .gpg_keys(&self.gpg_keys)
            .done()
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
    fn wanted_drives(&self) -> Drives {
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
            drives: self.wanted_drives(),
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
mod tests;
