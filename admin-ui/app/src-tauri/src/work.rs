//! `losos` at work for the window, one visit to a box at a time: running
//! it, following what it says, and setting up this computer. All of it
//! blocks, so it runs on Tauri's blocking pool or a thread of its own.

use losos::app::Program;
use losos::commands::Event;
use tauri::{Manager, Url, WebviewWindow};

use crate::desk::{Desk, Part, Place, Stage, Step, Tool};
use crate::entry::Entry;
use crate::window::Window;
use crate::{Failure, Start};

/// One visit to a box, with the `losos` that works for it.
#[derive(Clone)]
pub(crate) struct Work {
    pub(crate) window: WebviewWindow,
    pub(crate) program: Program,
    pub(crate) place: Place,
    pub(crate) visit: u64,
}

impl Work {
    /// The AI tools on this computer the companion can go into.
    pub(crate) fn tools(&self) -> Result<Vec<Tool>, Failure> {
        let found = self
            .drive(&["agents", "list"])?
            .into_iter()
            .filter_map(|event| match event {
                Event::Tool {
                    id,
                    name,
                    installed,
                    can_install: true,
                } => Some(Tool {
                    id,
                    name,
                    installed,
                }),
                _ => None,
            })
            .collect::<Vec<_>>();
        self.desk()
            .change(self.visit, |view| view.tools.clone_from(&found));
        Ok(found)
    }

    /// Run each claimed step in turn; one that fails stops none after it.
    pub(crate) fn set_up(&self, parts: &[Part], tools: &[String]) {
        for part in parts {
            self.mark(*part, Stage::Running, None);
            match self.drive(&Work::command(*part, tools, &self.place.url)) {
                Ok(events) => self.mark(*part, Stage::Done, Work::outcome(&events).as_deref()),
                Err(refused) => {
                    let said = [Some(refused.message), refused.help];
                    let said = said.into_iter().flatten().collect::<Vec<_>>().join(" ");
                    self.mark(*part, Stage::Failed, Some(&said));
                }
            }
        }
        self.desk().change(self.visit, |view| view.running = false);
        self.home();
    }

    /// The `losos` command behind a part.
    fn command<'a>(part: Part, tools: &'a [String], url: &'a str) -> Vec<&'a str> {
        let mut args = match part {
            Part::Repos => vec!["repos", "setup"],
            Part::Cloud => vec!["cloud", "setup"],
            Part::Agents => vec!["agents", "install", "--yes"],
        };
        if part == Part::Agents {
            args.extend(tools.iter().map(String::as_str));
        }
        args.extend(["--host", url]);
        args
    }

    fn outcome(events: &[Event]) -> Option<String> {
        events.iter().find_map(|event| match event {
            Event::SetUp { location, .. } => Some(location.clone()),
            _ => None,
        })
    }

    fn mark(&self, part: Part, stage: Stage, detail: Option<&str>) {
        self.desk().change(self.visit, |view| {
            for step in view.steps.iter_mut().filter(|step| step.part == part) {
                *step = Step {
                    part,
                    stage,
                    detail: detail.map(str::to_string),
                };
            }
        });
    }

    pub(crate) fn drive(&self, args: &[&str]) -> Result<Vec<Event>, Failure> {
        self.each(args, |_| {})
    }

    /// Run `losos` to its end. A link to approve opens in the window; a
    /// problem it reports is the answer.
    pub(crate) fn each(
        &self,
        args: &[&str],
        mut seen: impl FnMut(&Event),
    ) -> Result<Vec<Event>, Failure> {
        let running = self.program.run(args)?;
        if !self.desk().hold(self.visit, running.stopper()) {
            return Err(Failure::new("losos::left", "The box was left"));
        }
        let mut events = Vec::new();
        let mut refused = None;
        for event in running {
            match &event {
                Event::Approve { link, code } => self.approve(link, code)?,
                Event::Problem {
                    code,
                    message,
                    help,
                } => {
                    refused = Some(Failure {
                        code: code.clone(),
                        message: message.clone(),
                        help: help.clone(),
                    });
                }
                _ => {}
            }
            seen(&event);
            events.push(event);
        }
        refused.map_or(Ok(events), Err)
    }

    /// Open the page that allows a sign-in, on the box itself only. It asks
    /// the person to compare `code`, which the title shows until they are back.
    fn approve(&self, link: &str, code: &str) -> Result<(), Failure> {
        if Work::parse(link)?.origin() != Work::parse(&self.place.url)?.origin() {
            let said = losos::tr!("tui.app.elsewhere", url = &self.place.url);
            return Err(Failure::new("losos::app::elsewhere", said));
        }
        Window::title(&self.window, &Window::with_code(code))?;
        Entry::navigate(&self.window, link)
    }

    /// Back from `LosOS` Login to the native page; a window the person took
    /// elsewhere stays there.
    pub(crate) fn home(&self) {
        let _ = Window::title(&self.window, "LosOS");
        let here = self.window.url().ok();
        let waiting = here.is_some_and(|at| Work::at_login(&at, &self.place.url));
        if waiting && self.desk().change(self.visit, |_| {}) {
            Start::open(self.window.app_handle());
        }
    }

    fn at_login(at: &Url, place: &str) -> bool {
        at.path().starts_with("/auth/")
            && Work::parse(place).is_ok_and(|place| place.origin() == at.origin())
    }

    pub(crate) fn desk(&self) -> tauri::State<'_, Desk> {
        self.window.state()
    }

    pub(crate) fn parse(url: &str) -> Result<Url, Failure> {
        url.parse()
            .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_runs_its_own_command_against_the_box() {
        let url = "https://a.local";
        let tools = ["codex".to_string()];
        let line = |part| Work::command(part, &tools, url).join(" ");
        assert_eq!(line(Part::Repos), "repos setup --host https://a.local");
        assert_eq!(line(Part::Cloud), "cloud setup --host https://a.local");
        assert_eq!(
            line(Part::Agents),
            "agents install --yes codex --host https://a.local"
        );
    }

    #[test]
    fn only_a_window_still_at_the_boxs_sign_in_comes_home() {
        let place = "https://a.local";
        let at = |url: &str| Work::at_login(&url.parse().unwrap(), place);
        assert!(at("https://a.local/auth/consent?user_code=AB"));
        assert!(!at("https://a.local/cloud/"));
        assert!(!at("https://b.local/auth/"));
        assert!(!at("http://a.local/auth/"));
    }
}
