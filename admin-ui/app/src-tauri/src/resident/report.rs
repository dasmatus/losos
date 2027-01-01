//! What the tray says: how syncing with every box is doing, and the menu
//! that goes with it. The same on every desktop; `tray` draws it.

use losos::app::Syncing;
use losos::sync::{Stage, Status};
use losos::tr;

/// What a press in the menu does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Choice {
    Open,
    /// The folder synced with the box at this address.
    Folder(String),
    Pause,
    Resume,
    /// Whether syncing goes on when the window is closed.
    Stay,
    Quit,
}

/// One row of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Row {
    /// How it is doing. A press opens the app: a row that takes none is
    /// drawn in gray.
    Says(String),
    Line,
    Press(Choice, String),
    Check(Choice, String, bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Synced {
    url: String,
    status: Status,
}

/// How syncing is doing with every box it is on for.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(copy(stays))]
pub(crate) struct Report {
    boxes: Vec<Synced>,
    stays: bool,
}

impl Report {
    pub(crate) fn of<'a>(kept: impl Iterator<Item = &'a Syncing>, stays: bool) -> Report {
        let said = kept.map(|syncing| (syncing.url().clone(), syncing.folder().status()));
        Report::from_all(said, stays)
    }

    fn from_all(said: impl Iterator<Item = (String, Status)>, stays: bool) -> Report {
        let boxes = said.map(|(url, status)| Synced { url, status }).collect();
        Report { boxes, stays }
    }

    /// The one state the icon shows: what needs the person goes first, and
    /// with nothing synced it is off.
    pub(crate) fn mood(&self) -> Stage {
        if self.boxes.is_empty() {
            return Stage::Off;
        }
        let any = |stage| self.boxes.iter().any(|one| one.status.stage() == stage);
        [Stage::Failed, Stage::Syncing, Stage::Off, Stage::Synced]
            .into_iter()
            .find(|stage| any(*stage))
            .map_or(Stage::Paused, |stage| match stage {
                // Turned on, and its first look has not begun.
                Stage::Off => Stage::Syncing,
                other => other,
            })
    }

    /// `box.local: Synced`, a line for each box.
    pub(crate) fn lines(&self) -> Vec<String> {
        let said = |one: &Synced| {
            let line = match one.status.stage() {
                Stage::Off => tr!("tui.sync.looking"),
                _ => one.status.line(),
            };
            format!("{}: {line}", Report::host(&one.url))
        };
        self.boxes.iter().map(said).collect()
    }

    /// What stopped it, for the boxes where something did.
    fn trouble(&self) -> impl Iterator<Item = String> + '_ {
        let failed = self.boxes.iter().map(|one| &one.status);
        failed
            .filter(|status| status.stage() == Stage::Failed)
            .filter_map(|status| status.detail().as_deref())
            .map(Report::short)
    }

    /// A menu is no place for a long line.
    fn short(said: &str) -> String {
        let mut cut: String = said.chars().take(80).collect();
        if cut.len() < said.len() {
            cut.push('…');
        }
        cut
    }

    fn host(url: &str) -> &str {
        let bare = url.split_once("://").map_or(url, |(_, rest)| rest);
        bare.trim_end_matches('/')
    }

    pub(crate) fn menu(&self) -> Vec<Row> {
        let press = |choice, said| Row::Press(choice, said);
        if self.boxes.is_empty() {
            return vec![
                press(Choice::Open, tr!("tui.tray.open")),
                Row::Line,
                press(Choice::Quit, tr!("tui.tray.leave")),
            ];
        }
        let mut rows: Vec<Row> = self.lines().into_iter().map(Row::Says).collect();
        rows.extend(self.trouble().map(Row::Says));
        rows.push(Row::Line);
        rows.push(press(Choice::Open, tr!("tui.tray.open")));
        for one in &self.boxes {
            let mut said = tr!("tui.tray.folder");
            if self.boxes.len() > 1 {
                said = format!("{said} ({})", Report::host(&one.url));
            }
            rows.push(press(Choice::Folder(one.url.clone()), said));
        }
        rows.push(Row::Line);
        rows.push(if self.mood() == Stage::Paused {
            press(Choice::Resume, tr!("tui.tray.resume"))
        } else {
            press(Choice::Pause, tr!("tui.tray.pause"))
        });
        rows.push(Row::Check(Choice::Stay, tr!("tui.tray.stay"), self.stays));
        rows.push(Row::Line);
        rows.push(press(Choice::Quit, tr!("tui.tray.quit")));
        rows
    }
}

#[cfg(test)]
mod tests;
