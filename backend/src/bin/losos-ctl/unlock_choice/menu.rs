//! The unlock menu, asked where the person installing can answer it: on the
//! boot screen's panel, or in tty1's text. No answer within the firmware
//! menu's timeout is Automatic, so an unattended install never waits.

use super::super::{read_stdin_line, MenuInput, FIRMWARE_MENU_TIMEOUT};
use losos_ctl::install_unlock::menu::{Answer, Choices};
use losos_ctl::install_unlock::Mode;
use losos_ctl::installer::{parse_tang, Tang};
use losos_ctl::installer_io::Splash;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Where the menu is asked, if anywhere.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Screen {
    Panel(Splash),
    Text,
    Nowhere,
}

impl Screen {
    pub(crate) fn of(splash: Option<Splash>, interactive: bool) -> Screen {
        match (splash, interactive) {
            (Some(splash), _) => Screen::Panel(splash),
            (None, true) => Screen::Text,
            (None, false) => Screen::Nowhere,
        }
    }

    /// The way the person chose, with the Tang server they typed for it.
    /// None: no menu here, Automatic, or no answer in time.
    pub(crate) fn ask(self, chip: bool, edge: bool) -> Option<(Mode, Option<Tang>)> {
        let choices = Choices::offered(chip, edge)?;
        println!(
            "losos-install: unlock menu on the {}: {} (Automatic in {} s)",
            if matches!(self, Screen::Panel(_)) {
                "boot screen"
            } else {
                "console"
            },
            choices.lines().join(", "),
            FIRMWARE_MENU_TIMEOUT.as_secs()
        );
        loop {
            let answer = match self {
                Screen::Panel(splash) => Self::panel_key(splash, &choices),
                Screen::Text => Self::text_line(&choices),
                Screen::Nowhere => None,
            };
            let Some(Answer::Way(mode)) = answer else {
                println!("losos-install: unlock: Automatic");
                return None;
            };
            println!("losos-install: unlock: {}", Answer::Way(mode).label());
            if mode != Mode::Tang {
                return Some((mode, None));
            }
            // An empty answer goes back to the menu.
            if let Some(tang) = self.tang_server() {
                return Some((mode, Some(tang)));
            }
        }
    }

    fn panel_key(splash: Splash, choices: &Choices) -> Option<Answer> {
        let keys = choices.keys();
        let key = splash.key(Some(&keys), Some(FIRMWARE_MENU_TIMEOUT), |left| {
            let secs = left.as_secs() + u64::from(left.subsec_nanos() > 0);
            splash.show(&choices.rows(secs));
        })?;
        choices.pick(&key)
    }

    /// The text menu: retyping a wrong line does not extend the deadline.
    fn text_line(choices: &Choices) -> Option<Answer> {
        let deadline = Instant::now() + FIRMWARE_MENU_TIMEOUT;
        let mut out = std::io::stdout();
        loop {
            let _ = writeln!(out, "Choose how the disk opens when the box starts:");
            for line in choices.lines() {
                let _ = writeln!(out, "  {line}");
            }
            let _ = write!(
                out,
                "Selection [1, Automatic after {}s, uses {}]: ",
                FIRMWARE_MENU_TIMEOUT.as_secs(),
                choices.automatic().trim_end_matches('.')
            );
            let _ = out.flush();
            let left = deadline.saturating_duration_since(Instant::now());
            match read_stdin_line(left).ok()? {
                MenuInput::Line(line) => match choices.pick(&line) {
                    Some(answer) => return Some(answer),
                    None => {
                        let _ = writeln!(out, "Choose a number from the list.");
                    }
                },
                MenuInput::Timeout | MenuInput::Eof => {
                    let _ = writeln!(out);
                    return None;
                }
            }
        }
    }

    /// Ask for the Tang server until it parses. Empty is None.
    fn tang_server(self) -> Option<Tang> {
        let mut prompt =
            "Tang server as http://ADDRESS:PORT#THUMBPRINT, empty to go back".to_owned();
        loop {
            let typed = match self {
                Screen::Panel(_) => Self::panel_question(&prompt)?,
                Screen::Text => Self::text_question(&prompt)?,
                Screen::Nowhere => return None,
            };
            if typed.trim().is_empty() {
                return None;
            }
            match parse_tang(typed.trim()) {
                Ok(tang) => return Some(tang),
                Err(error) => {
                    prompt = format!("{error}. Type it again, or nothing to go back");
                }
            }
        }
    }

    /// Plymouth's own text entry, drawn by the theme's question callback.
    fn panel_question(prompt: &str) -> Option<String> {
        let out = Command::new("plymouth")
            .arg("ask-question")
            .arg(format!("--prompt={prompt}"))
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// A line on tty1, for up to ten minutes.
    fn text_question(prompt: &str) -> Option<String> {
        print!("{prompt}: ");
        let _ = std::io::stdout().flush();
        match read_stdin_line(Duration::from_secs(600)).ok()? {
            MenuInput::Line(line) => Some(line),
            MenuInput::Timeout | MenuInput::Eof => None,
        }
    }
}
