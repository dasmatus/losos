//! What a Flatpak asks the desktop for: to run without a window, to be
//! started with the session, and to say how it is doing meanwhile. A
//! desktop without the portal lets it run and starts nothing.

use std::collections::HashMap;

use tauri::{AppHandle, Manager};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedValue, Value};

use crate::resident::{Choice, Resident};

pub(super) struct Portal;

impl Portal {
    pub(super) fn settle(app: &AppHandle, on: bool) {
        let app = app.clone();
        // The desktop may ask the person, who takes their time.
        std::thread::spawn(move || {
            let answer = Portal::ask(on);
            if let Err(error) = &answer {
                eprintln!("losos: running in the background: {error}");
            }
            if on && matches!(answer, Ok(false)) && app.state::<Resident>().stays() {
                Resident::chosen(&app, Choice::Stay);
            }
        });
    }

    fn portal<'a>(bus: &Connection) -> zbus::Result<Proxy<'a>> {
        Proxy::new(
            bus,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Background",
        )
    }

    /// Whether the app may run without its window.
    fn ask(on: bool) -> zbus::Result<bool> {
        let bus = Connection::session()?;
        let own = bus.unique_name().map(ToString::to_string);
        let own = own.unwrap_or_default().replace(':', "").replace('.', "_");
        // Heard from before it is asked, or the answer could be missed.
        let request = Proxy::new(
            &bus,
            "org.freedesktop.portal.Desktop",
            format!("/org/freedesktop/portal/desktop/request/{own}/losos"),
            "org.freedesktop.portal.Request",
        )?;
        let mut answers = request.receive_signal("Response")?;
        let why = losos::tr!("tui.tray.why");
        let asked: HashMap<&str, Value<'_>> = HashMap::from([
            ("handle_token", Value::from("losos")),
            ("reason", Value::from(why.as_str())),
            ("autostart", Value::from(on)),
            ("commandline", Value::from(vec!["losos-app", "--tray"])),
        ]);
        Portal::portal(&bus)?.call_method("RequestBackground", &("", asked))?;
        let Some(answer) = answers.next() else {
            return Ok(true);
        };
        let (_, given): (u32, HashMap<String, OwnedValue>) = answer.body().deserialize()?;
        let allowed = given.get("background").map(bool::try_from);
        // No word on it is no refusal.
        Ok(!matches!(allowed, Some(Ok(false))))
    }

    /// The line beside the app where the desktop lists what runs unseen.
    pub(super) fn says(line: &str) {
        // The portal refuses a longer one.
        let line: String = line.chars().take(90).collect();
        std::thread::spawn(move || {
            let said = HashMap::from([("message", Value::from(line))]);
            let bus = Connection::session()?;
            Portal::portal(&bus)?.call_method("SetStatus", &(said,))
        });
    }
}
