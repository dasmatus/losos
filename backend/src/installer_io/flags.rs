//! The installer's command line, turned into its options.

use super::booted_in_bios;
use crate::installer::{Options, Tang};
use crate::io_backend::env_or;
use losos_installer_core::medium::{MediumDefault, Setting};
use std::path::PathBuf;

/// The installer's parsed CLI flags, before [`Flags::into_options`] fills in
/// the environment-overridable defaults around them.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(build)]
pub struct Flags {
    tpm: bool,
    tang: Vec<Tang>,
    bios: Option<bool>,
    drives: Option<Vec<String>>,
    no_install: bool,
    disko_script: Option<PathBuf>,
    emit_target: Option<PathBuf>,
    gpg_keys: Vec<String>,
}

impl Flags {
    /// Fill in the environment-overridable defaults around the parsed CLI flags.
    #[must_use]
    pub fn into_options(self) -> Options {
        use crate::autoprovision::{Mesh, MeshVar};
        let Flags {
            tpm,
            tang,
            bios,
            drives,
            no_install,
            disko_script,
            emit_target,
            gpg_keys,
        } = self;
        let stage = MeshVar::Stage.value().filter(|path| !path.is_empty());
        let stage = stage.map(PathBuf::from);
        Options::build()
            .tpm(tpm)
            .tang(tang)
            .firmware(if bios.unwrap_or_else(booted_in_bios) {
                crate::installer::Firmware::Bios
            } else {
                crate::installer::Firmware::Uefi
            })
            .drives(drives)
            .no_install(no_install)
            .disko_script(disko_script)
            .emit_target(emit_target)
            .flake_url(env_or("LOSOS_FLAKE_URL", MediumDefault::FlakeUrl.as_str()))
            // modules/installer.nix sets it to the channel the box will follow.
            .flake_branch(Setting::verbatim(std::env::var("LOSOS_FLAKE_BRANCH").ok()))
            .flake_work(env_or("LOSOS_FLAKE_WORK", MediumDefault::FlakeWork.as_str()).into())
            .keyfile(env_or("LOSOS_KEYFILE", MediumDefault::Keyfile.as_str()).into())
            .target_rel(PathBuf::from(MediumDefault::TargetRel.as_str()))
            .emit_file(PathBuf::from(MediumDefault::EmitFile.as_str()))
            .gpg_keys(gpg_keys)
            .report_client_id(crate::install_report::client_id())
            // Set by the provision driver alone; a plain install has neither.
            .mesh_keys(match stage {
                Some(_) => Mesh::keys_from(MeshVar::TrustedKeys.value().as_deref()),
                None => Vec::new(),
            })
            .provision_stage(stage)
            .official_edge(crate::install_edge::MediumEdge::url())
            // Set by the CLI from --edgeless and --host-name (or drawn there).
            .edgeless(false)
            .host_name(String::new())
            .carried(Options::carried_by_medium())
            .done()
    }
}
