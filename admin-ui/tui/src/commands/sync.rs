//! `losos sync`: a folder on this computer and `LosOS` Cloud kept the same.

use super::{pick_host, transport_for, Event, Io};
use crate::cli::{Switch, SyncArgs, SyncCommand};
use crate::computer::Credential;
use crate::problem::{Problem, Result};
use crate::sync::{Background, Folder, Pass, Stage, Status, Watch};
use crate::tr;
use crate::vault::{HostKind, HostRecord};

impl Io {
    pub(super) fn sync(&mut self, host: Option<&str>, asked: &SyncArgs) -> Result<u8> {
        let record = pick_host(&self.vault(), host, Some(HostKind::Box))?;
        if record.kind() != HostKind::Box {
            let said = tr!("tui.computer.notBox", url = record.url());
            return Err(Problem::new("losos::host", said));
        }
        let folder = Folder::of(record.url(), &self.env, asked.folder().as_deref())?;
        match asked.command() {
            Some(SyncCommand::Background { switch }) => {
                self.background(&record, &folder, *switch)?;
            }
            Some(SyncCommand::Status) => self.sync_status(&folder),
            None => {
                if asked.fresh() {
                    let _held = folder.lock()?;
                    folder.forget()?;
                }
                self.keep_in_step(&record, &folder, asked.watch())?;
            }
        }
        Ok(0)
    }

    fn sync_status(&mut self, folder: &Folder) {
        let status = Status::load(folder.state());
        self.say_status(&status, &folder.at().display().to_string());
    }

    fn say_status(&mut self, status: &Status, folder: &str) {
        if self.json() {
            self.event(&Event::Sync(status.clone()));
            return;
        }
        self.line(tr!("tui.sync.says", folder = folder, state = status.line()));
        let why = status.detail().iter().chain(status.skipped());
        for line in why.map(|why| format!("  {why}")).collect::<Vec<_>>() {
            self.line(line);
        }
    }

    fn background(&mut self, record: &HostRecord, folder: &Folder, switch: Switch) -> Result<()> {
        let program = std::env::current_exe()
            .map_err(|error| Problem::new("losos::sync::background", error.to_string()))?;
        let line = ["sync", "--watch", "--host", record.url()];
        let background = Background::new(record.url(), &program, &line, &self.env)?;
        match switch {
            Switch::On => {
                // Asked for here, where the person can answer.
                let user = self.cloud_password(record, false)?.into_user();
                folder.of_person(&user)?.want(true)?;
                background.on()?;
                self.line(tr!("tui.sync.backgroundOn"));
            }
            Switch::Off => {
                folder.want(false)?;
                background.off()?;
                self.line(tr!("tui.sync.backgroundOff"));
            }
        }
        Ok(())
    }

    fn keep_in_step(&mut self, record: &HostRecord, folder: &Folder, watch: bool) -> Result<()> {
        if watch {
            folder.want(true)?;
        }
        let device = self.computer().device_name(None);
        let mut credential = self.cloud_password(record, false)?;
        loop {
            let folder = &folder.of_person(credential.user())?;
            let ways = Watch::new(
                Pass::build()
                    .folder(folder)
                    .credential(&credential)
                    .pin(record.tls_pin().as_deref())
                    .device(&device)
                    .done(),
            );
            let first = {
                let _held = folder.lock()?;
                // One pass asked for by hand is not held back by a pause.
                if !watch {
                    folder.pause(false)?;
                }
                ways.once(|status| self.passing(status))
            };
            match first {
                Err(problem) if problem.code() == "losos::sync::password" => {
                    // Revoked on the box, or the box was set up again.
                    let known = credential.secret().clone();
                    credential = self.cloud_password(record, true)?;
                    if *credential.secret() == known {
                        return Err(problem);
                    }
                }
                // Out of reach is no reason to stop watching.
                Err(problem) if !watch || problem.code() == "losos::sync::gone" => {
                    return Err(problem)
                }
                _ if watch => return ways.run(|| true, |status| self.passing(status)),
                _ => {
                    let status = Status::load(folder.state());
                    self.say_status(&status, &folder.at().display().to_string());
                    return Ok(());
                }
            }
        }
    }

    /// A program is told every step, a person how it ended.
    fn passing(&mut self, status: &Status) {
        if self.json() {
            self.event(&Event::Sync(status.clone()));
        } else if status.stage() == Stage::Failed {
            tracing::warn!(detail = status.detail().as_deref(), "sync stopped");
        }
    }

    /// The app password `losos cloud setup` keeps, made now where there is
    /// none or it no longer works.
    fn cloud_password(&mut self, record: &HostRecord, anew: bool) -> Result<Credential> {
        let computer = self.computer();
        let kept = computer.status(record)?.0;
        if let Some(kept) = kept.filter(|_| !anew) {
            return Ok(kept);
        }
        let session = transport_for(self, record)?;
        computer.cloud_setup(record, session.as_ref(), &computer.device_name(None))?;
        let made = computer.status(record)?.0;
        made.ok_or_else(|| Problem::new("losos::box", tr!("tui.computer.oddAnswer")))
    }
}
