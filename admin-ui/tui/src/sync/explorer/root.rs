//! The folder as Windows knows it, and the marks on its files.

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use cloud_filter::placeholder::{ConvertOptions, Placeholder, UpdateOptions};
use cloud_filter::root::{
    Connection, HydrationType, PopulationType, SecurityId, Session, SyncRootId, SyncRootIdBuilder,
    SyncRootInfo,
};

use super::answers::Answers;
use crate::sync::base::Base;
use crate::sync::local::Local;
use crate::sync::pass::Pass;
use crate::sync::remote::Remote;
use crate::sync::tree::{Agreed, Here};

/// Windows' own words for what went wrong.
type Refused = Box<dyn std::error::Error>;

/// The folder shown in File Explorer, for as long as it is synced.
pub(in crate::sync) struct Explorer {
    id: SyncRootId,
    held: Connection<Answers>,
}

impl Explorer {
    /// Show the folder `pass` syncs. A Windows that refuses still syncs it.
    pub(in crate::sync) fn show(pass: &Pass<'_>) -> Option<Explorer> {
        Explorer::connect(pass)
            .inspect_err(|error| tracing::warn!(%error, "File Explorer refused the folder"))
            .ok()
    }

    fn connect(pass: &Pass<'_>) -> Result<Explorer, Refused> {
        let at = pass.folder().at();
        std::fs::create_dir_all(at)?;
        let account = format!("{} {}", pass.credential().user(), pass.credential().url());
        let id = SyncRootIdBuilder::new("LosOS")
            .user_security_id(SecurityId::current_user()?)
            .account_name(account.replace('!', "_"))
            .build();
        if !id.is_registered()? {
            let icon = format!("{},0", std::env::current_exe()?.display());
            let info = SyncRootInfo::default()
                .with_display_name("LosOS")
                .with_icon(icon)
                .with_version(env!("CARGO_PKG_VERSION"))
                .with_hydration_type(HydrationType::Full)
                .with_population_type(PopulationType::AlwaysFull)
                .with_path(at)?;
            id.register(info)?;
        }
        let answers = Answers::new(
            Local::new(at.clone()),
            Remote::new(pass.credential(), pass.pin()),
            pass.folder().state().clone(),
        );
        let held = Session::new().connect(at, answers)?;
        let shown = Explorer { id, held };
        let base = shown.base();
        shown.mark(base.agreed().keys());
        Ok(shown)
    }

    fn base(&self) -> Base {
        Base::load(self.held.filter().state())
    }

    /// Mark the files and folders at `paths` as the same on the box, those
    /// that are.
    pub(in crate::sync) fn mark<'a>(&self, paths: impl IntoIterator<Item = &'a String>) {
        let mut paths = paths.into_iter().peekable();
        if paths.peek().is_none() {
            return;
        }
        let base = self.base();
        for path in paths {
            let Some(agreed) = base.agreed().get(path) else {
                continue;
            };
            if self.same(path, agreed) {
                if let Err(error) = Explorer::marked(&self.held.filter().local().at(path), path) {
                    tracing::debug!(path, %error, "not marked");
                }
            }
        }
    }

    fn same(&self, path: &str, agreed: &Agreed) -> bool {
        match self.held.filter().local().look(path) {
            Ok(Some(Here::File(stamp))) => !agreed.folder() && stamp == *agreed.stamp(),
            Ok(Some(Here::Folder)) => agreed.folder(),
            _ => false,
        }
    }

    /// Open what is at `at` to read or change its mark. Windows refuses its
    /// own cloud file handle for a file that has no mark yet. The rights are
    /// `FILE_READ_ATTRIBUTES` and `WRITE_DAC`, which a file set read-only
    /// allows too, and the flag is the one a folder needs.
    pub(in crate::sync) fn opened(at: &Path, shared: bool) -> std::io::Result<Placeholder> {
        OpenOptions::new()
            .share_mode(if shared { 7 } else { 0 })
            .access_mode(0x0004_0080)
            .custom_flags(0x0200_0000)
            .open(at)
            .map(Placeholder::from)
    }

    fn marked(at: &Path, path: &str) -> Result<(), Refused> {
        let mut file = Explorer::opened(at, true)?;
        let name = path.as_bytes();
        if file.info()?.is_some() {
            let update = UpdateOptions::default().blob(name).mark_in_sync();
            file.update(update, None)?;
        } else {
            let convert = ConvertOptions::default().blob(name.to_vec()).mark_in_sync();
            file.convert_to_placeholder(convert, None)?;
        }
        Ok(())
    }

    /// Leave an ordinary folder behind: bring every file here first, since
    /// Windows deletes the ones it does not have when a folder is let go.
    pub(in crate::sync) fn end(self) {
        let base = self.base();
        let local = self.held.filter().local();
        for (path, _) in base.agreed().iter().filter(|(_, agreed)| !agreed.folder()) {
            if let Err(error) = Explorer::whole(&local.at(path)) {
                tracing::warn!(path, %error, "still on the box, so the folder stays in File Explorer");
                return;
            }
        }
        let Explorer { id, held } = self;
        drop(held);
        if let Err(error) = id.unregister() {
            tracing::warn!(%error, "File Explorer kept the folder");
        }
    }

    fn whole(at: &Path) -> Result<(), Refused> {
        if !at.exists() {
            return Ok(());
        }
        let mut file = Explorer::opened(at, true)?;
        if file.info()?.is_some() {
            file.hydrate(..)?;
        }
        Ok(())
    }
}
