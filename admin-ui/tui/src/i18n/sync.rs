//! What `losos sync` says.

use super::{Entry, Text};

/// The sync command's words.
pub(super) struct Sync;

impl Sync {
    pub(super) fn messages() -> impl Iterator<Item = &'static (&'static str, Entry)> {
        Sync::help()
            .iter()
            .chain(Sync::state())
            .chain(Sync::tray())
            .chain(Sync::trouble())
    }

    const fn says(
        key: &'static str,
        en: &'static str,
        sk: &'static str,
        de: &'static str,
    ) -> (&'static str, Entry) {
        let entry = Entry {
            en: Text::One(en),
            sk: Text::One(sk),
            de: Text::One(de),
        };
        (key, entry)
    }

    fn help() -> &'static [(&'static str, Entry)] {
        const {
            &[
            Sync::says("tui.sync.help", "Keep a folder on this computer the same as LosOS Cloud", "Udržiavať priečinok v tomto počítači rovnaký ako LosOS Cloud", "Einen Ordner auf diesem Computer mit LosOS Cloud gleich halten"),
            Sync::says("tui.sync.helpStatus", "Show how syncing is doing", "Zobraziť stav synchronizácie", "Zeigen, wie es um den Abgleich steht"),
            Sync::says("tui.sync.helpBackground", "Sync in the background from every sign-in to this computer on", "Synchronizovať na pozadí od každého prihlásenia do počítača", "Ab jeder Anmeldung am Computer im Hintergrund abgleichen"),
            Sync::says("tui.sync.optFolder", "The folder to keep the same (default ~/LosOS, then the last one used)", "Priečinok, ktorý sa má udržiavať (predvolene ~/LosOS, potom naposledy použitý)", "Der Ordner, der gleich bleiben soll (Standard ~/LosOS, danach der zuletzt benutzte)"),
            Sync::says("tui.sync.optWatch", "Keep running and sync every change", "Zostať spustený a synchronizovať každú zmenu", "Weiterlaufen und jede Änderung abgleichen"),
            Sync::says("tui.sync.optFresh", "Compare everything again and delete nothing, for a folder or box that was replaced", "Porovnať všetko znova a nič nemazať, keď bol priečinok alebo zariadenie vymenené", "Alles neu vergleichen und nichts löschen, wenn Ordner oder Box ersetzt wurden"),
            Sync::says("tui.sync.argSwitch", "on or off", "on alebo off", "on oder off"),
            ]
        }
    }

    fn state() -> &'static [(&'static str, Entry)] {
        const {
            &[
                Sync::says(
                    "tui.sync.says",
                    "{folder}: {state}",
                    "{folder}: {state}",
                    "{folder}: {state}",
                ),
                Sync::says(
                    "tui.sync.off",
                    "Not synced yet",
                    "Ešte nesynchronizované",
                    "Noch nicht abgeglichen",
                ),
                Sync::says(
                    "tui.sync.looking",
                    "Looking for changes",
                    "Hľadajú sa zmeny",
                    "Änderungen werden gesucht",
                ),
                Sync::says(
                    "tui.sync.working",
                    "Syncing, {done} of {total}",
                    "Synchronizuje sa, {done} z {total}",
                    "Abgleich läuft, {done} von {total}",
                ),
                Sync::says("tui.sync.synced", "Up to date", "Aktuálne", "Aktuell"),
                Sync::says(
                    "tui.sync.skipped",
                    "Up to date, {count} left out",
                    "Aktuálne, vynechané: {count}",
                    "Aktuell, ausgelassen: {count}",
                ),
                Sync::says("tui.sync.paused", "Paused", "Pozastavené", "Angehalten"),
                Sync::says(
                    "tui.sync.failed",
                    "Not syncing",
                    "Nesynchronizuje sa",
                    "Kein Abgleich",
                ),
                Sync::says(
                    "tui.sync.backgroundOn",
                    "Syncing in the background, now and after every sign-in.",
                    "Synchronizuje sa na pozadí, teraz aj po každom prihlásení.",
                    "Der Abgleich läuft im Hintergrund, jetzt und nach jeder Anmeldung.",
                ),
                Sync::says(
                    "tui.sync.backgroundOff",
                    "No longer syncing in the background.",
                    "Na pozadí sa už nesynchronizuje.",
                    "Kein Abgleich im Hintergrund mehr.",
                ),
            ]
        }
    }

    /// The app's tray icon.
    fn tray() -> &'static [(&'static str, Entry)] {
        const {
            &[
                Sync::says(
                    "tui.tray.open",
                    "Open LosOS",
                    "Otvoriť LosOS",
                    "LosOS öffnen",
                ),
                Sync::says(
                    "tui.tray.folder",
                    "Open the synced folder",
                    "Otvoriť synchronizovaný priečinok",
                    "Abgeglichenen Ordner öffnen",
                ),
                Sync::says(
                    "tui.tray.pause",
                    "Pause syncing",
                    "Pozastaviť synchronizáciu",
                    "Abgleich anhalten",
                ),
                Sync::says(
                    "tui.tray.resume",
                    "Resume syncing",
                    "Pokračovať v synchronizácii",
                    "Abgleich fortsetzen",
                ),
                Sync::says(
                    "tui.tray.stay",
                    "Keep syncing when the window is closed",
                    "Synchronizovať aj po zatvorení okna",
                    "Nach dem Schließen des Fensters weiter abgleichen",
                ),
                Sync::says(
                    "tui.tray.stayPhone",
                    "Keep syncing in the background",
                    "Synchronizovať aj na pozadí",
                    "Im Hintergrund weiter abgleichen",
                ),
                Sync::says(
                    "tui.tray.quit",
                    "Quit and stop syncing",
                    "Ukončiť a zastaviť synchronizáciu",
                    "Beenden und Abgleich stoppen",
                ),
                Sync::says(
                    "tui.tray.leave",
                    "Quit LosOS",
                    "Ukončiť LosOS",
                    "LosOS beenden",
                ),
                Sync::says(
                    "tui.tray.why",
                    "Keep your files in sync while the window is closed",
                    "Synchronizovať súbory, aj keď je okno zatvorené",
                    "Dateien auch bei geschlossenem Fenster abgleichen",
                ),
            ]
        }
    }

    fn trouble() -> &'static [(&'static str, Entry)] {
        const {
            &[
            Sync::says("tui.sync.password", "LosOS Cloud refused this computer’s app password.", "LosOS Cloud odmietol heslo aplikácie tohto počítača.", "LosOS Cloud hat das App-Passwort dieses Computers abgelehnt."),
            Sync::says("tui.sync.box", "{url} answered {status}.", "{url} odpovedal {status}.", "{url} antwortete {status}."),
            Sync::says("tui.sync.locked", "{path} is locked by somebody editing it.", "{path} je zamknutý, niekto ho upravuje.", "{path} ist gesperrt, jemand bearbeitet die Datei."),
            Sync::says("tui.sync.full", "The box has no room left.", "Na zariadení už nie je miesto.", "Auf der Box ist kein Platz mehr."),
            Sync::says("tui.sync.refused", "The box refused it ({status}).", "Zariadenie to odmietlo ({status}).", "Die Box hat es abgelehnt ({status})."),
            Sync::says("tui.sync.left", "{path}: {why}", "{path}: {why}", "{path}: {why}"),
            Sync::says("tui.sync.unfit", "{path}: this computer cannot hold a file with this name.", "{path}: tento počítač nemôže uložiť súbor s týmto názvom.", "{path}: Dieser Computer kann keine Datei mit diesem Namen speichern."),
            Sync::says("tui.sync.gone", "{folder} is not the folder that was synced before.", "{folder} nie je priečinok, ktorý sa synchronizoval predtým.", "{folder} ist nicht der Ordner, der vorher abgeglichen wurde."),
            Sync::says("tui.sync.goneHelp", "Nothing was deleted on the box. Bring the folder back, or run losos sync --fresh to download it again.", "Na zariadení sa nič nezmazalo. Vráťte priečinok späť, alebo ho znova stiahnite cez losos sync --fresh.", "Auf der Box wurde nichts gelöscht. Stelle den Ordner wieder her oder lade ihn mit losos sync --fresh neu."),
            Sync::says("tui.sync.noHome", "This computer names no home folder.", "Tento počítač neuvádza domovský priečinok.", "Dieser Computer nennt keinen Benutzerordner."),
            Sync::says("tui.sync.taken", "{folder} already syncs with {url}. Name another folder with --folder.", "{folder} sa už synchronizuje s {url}. Zvoľte iný priečinok cez --folder.", "{folder} wird schon mit {url} abgeglichen. Nenne mit --folder einen anderen Ordner."),
            Sync::says("tui.sync.person", "{folder} has the files of another account on this box. Name another folder with --folder.", "{folder} obsahuje súbory iného účtu na tomto zariadení. Zvoľte iný priečinok cez --folder.", "{folder} enthält die Dateien eines anderen Kontos auf dieser Box. Nenne mit --folder einen anderen Ordner."),
            Sync::says("tui.sync.moving", "{path}: it kept changing while it was synced.", "{path}: počas synchronizácie sa stále menil.", "{path}: Die Datei hat sich beim Abgleich immer wieder geändert."),
            Sync::says("tui.sync.running", "Another losos already syncs this folder.", "Tento priečinok už synchronizuje iný losos.", "Ein anderes losos gleicht diesen Ordner schon ab."),
            Sync::says("tui.sync.noManager", "{program} could not set up syncing in the background.", "{program} nedokázal nastaviť synchronizáciu na pozadí.", "{program} konnte den Abgleich im Hintergrund nicht einrichten."),
            Sync::says("tui.sync.turnOn", "Sync files to this device", "Synchronizovať súbory do tohto zariadenia", "Dateien mit diesem Gerät abgleichen"),
            Sync::says("tui.sync.turnOff", "Stop syncing", "Zastaviť synchronizáciu", "Abgleich beenden"),
            ]
        }
    }
}
