//! What the app knows of the box the window is at: who is signed in, and
//! how far setting up this computer has come. The native page reads it with
//! the `desk` command each time it is loaded, so it outlives a visit to
//! `LosOS` Login.

use std::sync::{Mutex, MutexGuard, PoisonError};

use losos::app::Stop;
use serde::{Deserialize, Serialize};

use crate::Failure;

/// One thing the app sets up, by the `losos` command that does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Part {
    Repos,
    Cloud,
    Agents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Stage {
    Waiting,
    Running,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Step {
    pub(crate) part: Part,
    pub(crate) stage: Stage,
    /// What went wrong, or where it is now.
    pub(crate) detail: Option<String>,
}

/// An AI tool found on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Tool {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) installed: bool,
}

/// The desk as the native page sees it.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct View {
    /// The box, once one was opened.
    pub(crate) url: Option<String>,
    /// Who `losos` is signed in as there.
    pub(crate) name: Option<String>,
    pub(crate) running: bool,
    pub(crate) steps: Vec<Step>,
    pub(crate) tools: Vec<Tool>,
    /// Why the last sign-in ended without one.
    pub(crate) problem: Option<Failure>,
}

/// The box's address and the certificate it is held to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) url: String,
    pub(crate) pin: Option<String>,
}

#[derive(Default)]
struct Held {
    visit: u64,
    pin: Option<String>,
    view: View,
    stop: Option<Stop>,
}

#[derive(Default)]
pub(crate) struct Desk(Mutex<Held>);

impl Desk {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Move to `place`, stopping whatever still ran for the one before. The
    /// answer names this visit; work of an earlier one changes nothing.
    pub(crate) fn begin(&self, place: Option<Place>) -> u64 {
        let mut held = self.held();
        if let Some(stop) = held.stop.take() {
            stop.stop();
        }
        held.visit += 1;
        let (url, pin) = place.map_or((None, None), |at| (Some(at.url), at.pin));
        held.pin = pin;
        held.view = View {
            url,
            ..View::default()
        };
        held.visit
    }

    /// The box the window is at, and its visit.
    pub(crate) fn place(&self) -> Option<(Place, u64)> {
        let held = self.held();
        let url = held.view.url.clone()?;
        let pin = held.pin.clone();
        Some((Place { url, pin }, held.visit))
    }

    pub(crate) fn view(&self) -> View {
        self.held().view.clone()
    }

    /// Change the view, unless the window moved on from `visit`.
    pub(crate) fn change(&self, visit: u64, with: impl FnOnce(&mut View)) -> bool {
        let mut held = self.held();
        let here = held.visit == visit;
        if here {
            with(&mut held.view);
        }
        here
    }

    /// Mark the desk as working, unless it already is or has moved on.
    pub(crate) fn claim(&self, visit: u64, steps: Vec<Step>) -> bool {
        let mut free = false;
        self.change(visit, |view| {
            if !view.running {
                free = true;
                view.running = true;
                view.steps = steps;
            }
        });
        free
    }

    /// Keep the way to stop the `losos` at work; a late one stops at once.
    pub(crate) fn hold(&self, visit: u64, stop: Stop) -> bool {
        let mut held = self.held();
        if held.visit == visit {
            held.stop = Some(stop);
            return true;
        }
        drop(held);
        stop.stop();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(url: &str) -> Place {
        Place {
            url: url.into(),
            pin: Some("ab".into()),
        }
    }

    #[test]
    fn work_for_a_box_left_behind_changes_nothing() {
        let desk = Desk::default();
        let first = desk.begin(Some(place("https://a.local")));
        assert!(desk.change(first, |v| v.name = Some("eva".into())));
        let second = desk.begin(Some(place("https://b.local")));
        assert!(!desk.change(first, |v| v.name = Some("eva".into())));
        assert_eq!(desk.view().name, None);
        assert_eq!(desk.place(), Some((place("https://b.local"), second)));
        desk.begin(None);
        assert_eq!(desk.place(), None);
    }

    #[test]
    fn one_setup_runs_at_a_time() {
        let desk = Desk::default();
        let visit = desk.begin(Some(place("https://a.local")));
        assert!(desk.claim(visit, Vec::new()));
        assert!(!desk.claim(visit, Vec::new()));
        desk.change(visit, |v| v.running = false);
        assert!(desk.claim(visit, Vec::new()));
        assert!(!desk.claim(visit + 1, Vec::new()));
    }

    #[test]
    fn the_page_sees_no_certificate_and_camel_case_names() {
        let desk = Desk::default();
        desk.begin(Some(place("https://a.local")));
        let seen = serde_json::to_value(desk.view()).unwrap();
        assert_eq!(seen["url"], "https://a.local");
        assert!(seen.get("pin").is_none());
        assert_eq!(serde_json::to_value(Part::Agents).unwrap(), "agents");
        assert_eq!(serde_json::to_value(Stage::Waiting).unwrap(), "waiting");
    }
}
