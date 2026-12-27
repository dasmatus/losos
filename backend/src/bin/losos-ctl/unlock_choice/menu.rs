//! The unlock menu, asked where the person installing can answer it: on the
//! boot screen's panel, or in tty1's text. No answer within the firmware
//! menu's timeout is Automatic, so an unattended install never waits.

use super::super::{read_stdin_line, MenuInput, FIRMWARE_MENU_TIMEOUT};
use losos_ctl::install_unlock::menu::{Answer, Choices};
use losos_ctl::install_unlock::Mode;
use losos_ctl::installer_io::Splash;
use std::io::Write;
use std::time::Instant;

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

    /// The way the person chose.
    /// None: no menu here, Automatic, or no answer in time.
    pub(crate) fn ask(self, chip: bool, edge: bool) -> Option<Mode> {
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
        Some(mode)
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
}
