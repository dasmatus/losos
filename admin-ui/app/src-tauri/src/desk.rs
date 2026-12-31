//! What the app knows of the box the window is at: who is signed in, and
//! how far setting up this computer has come. The native page reads it with
//! the `desk` command each time it is loaded, so it outlives a visit to
//! `LosOS` Login.

use std::sync::{Mutex, MutexGuard, PoisonError};

use losos::app::Stop;
use serde::{Deserialize, Serialize};

pub(crate) use crate::place::Place;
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

#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(copy(part), build)]
pub(crate) struct Step {
    part: Part,
    stage: Stage,
    /// What went wrong, or where it is now.
    detail: Option<String>,
}

/// An AI tool found on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(id), build)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Tool {
    id: String,
    name: String,
    installed: bool,
}

/// The desk as the native page sees it.
#[derive(Debug, Clone, Default, Serialize, losos_fields::Fields)]
#[fields(
    get(tools),
    set(name, running, problem),
    edit(steps, tools),
    take(tools)
)]
pub(crate) struct View {
    /// The box, once one was opened.
    url: Option<String>,
    /// Who `losos` is signed in as there.
    name: Option<String>,
    running: bool,
    steps: Vec<Step>,
    tools: Vec<Tool>,
    /// Why the last sign-in ended without one.
    problem: Option<Failure>,
    /// The box to open without asking, when the app has just started.
    straight: Option<String>,
}

#[derive(Default)]
struct Held {
    visit: u64,
    pin: Option<String>,
    view: View,
    stop: Option<Stop>,
    /// The person left a box to choose one, so none is opened for them.
    choosing: bool,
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
        held.choosing = false;
        let (url, pin) = place.map_or((None, None), |at| (Some(at.url().clone()), at.into_pin()));
        held.pin = pin;
        held.view = View {
            url,
            ..View::default()
        };
        held.visit
    }

    /// Leave the box for the list of boxes.
    pub(crate) fn choose(&self) {
        self.begin(None);
        self.held().choosing = true;
    }

    /// The box the window is at, and its visit.
    pub(crate) fn place(&self) -> Option<(Place, u64)> {
        let held = self.held();
        let url = held.view.url.clone()?;
        let pin = held.pin.clone();
        Some((Place::new(url, pin), held.visit))
    }

    pub(crate) fn view(&self) -> View {
        self.held().view.clone()
    }

    /// The view for a page just loaded: at no box, and with none being
    /// chosen, it goes straight to the `last` one.
    pub(crate) fn start(&self, last: impl FnOnce() -> Option<String>) -> View {
        let held = self.held();
        let fresh = held.view.url.is_none() && !held.choosing;
        View {
            straight: fresh.then(last).flatten(),
            ..held.view.clone()
        }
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
mod tests;
