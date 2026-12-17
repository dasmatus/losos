//! What the installer medium's boot screen shows while `losos-ctl install`
//! runs under it.
//!
//! The medium boots under the same Plymouth theme as an installed box
//! (modules/splash.nix, modules/splash/losos.script): the salmon, and a panel
//! of rows under it. The theme takes the rows as one status message,
//! `losos:` followed by the rows joined with `|`, each led by a style
//! character. This module builds those rows, so what each screen says is
//! tested here and the IO side (`installer_io.rs`) only sends them.
//!
//! The screens: the firmware menu with its countdown, the install's steps
//! with the current one marked, the wait for a network, and how it ended.

use crate::installer::InstallAction;

/// One row of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// The panel's headline, in the accent colour.
    Head(String),
    /// Something to read off the screen: bold.
    Strong(String),
    /// A warning headline, in yellow.
    Warn(String),
    /// Secondary text.
    Muted(String),
    /// Plain text.
    Plain(String),
    /// The step running now, which the theme pulses.
    Current(String),
    /// An empty row.
    Gap,
}

impl Row {
    fn encode(&self) -> String {
        let (style, text) = match self {
            Row::Head(t) => ('#', t),
            Row::Strong(t) => ('@', t),
            Row::Warn(t) => ('!', t),
            Row::Muted(t) => ('~', t),
            Row::Plain(t) => (' ', t),
            Row::Current(t) => ('>', t),
            Row::Gap => return String::new(),
        };
        // `|` separates rows, so none may appear inside one.
        format!("{style}{}", text.replace('|', "/"))
    }
}

/// The longest part of a status the installer sends in one Plymouth
/// message. The protocol carries at most 254 bytes after its own framing;
/// this leaves room for the `losos+:` prefix.
pub const PART_BYTES: usize = 200;

/// The rows as the Plymouth messages that carry them: `losos+:` for each
/// part but the last, `losos:` for the last, which the theme draws.
pub fn messages(rows: &[Row]) -> Vec<String> {
    let text = rows.iter().map(Row::encode).collect::<Vec<_>>().join("|");
    let mut parts = Vec::new();
    let mut rest = text.as_str();
    while rest.len() > PART_BYTES {
        let mut cut = PART_BYTES;
        while !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        parts.push(format!("losos+:{}", &rest[..cut]));
        rest = &rest[cut..];
    }
    parts.push(format!("losos:{rest}"));
    parts
}

/// Break `text` into lines of at most `width` characters at spaces, so a
/// long error fits the panel. A word longer than a line gets a line of its
/// own.
pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Characters per row of wrapped text. The panel grows to fit its widest
/// row, up to the screen's width; this keeps it well inside that at the
/// theme's type size.
const WRAP: usize = 64;

/// The firmware menu, with the seconds left before it picks autodetect.
#[must_use]
pub fn firmware_menu(secure_boot: &str, seconds_left: u64) -> Vec<Row> {
    vec![
        Row::Head("Choose the firmware mode for the installed system".into()),
        Row::Muted(secure_boot.into()),
        Row::Gap,
        Row::Strong("1   BIOS".into()),
        Row::Strong("2   UEFI".into()),
        Row::Strong("3   Autodetect".into()),
        Row::Gap,
        Row::Muted(format!(
            "Press 1, 2 or 3. Autodetect starts in {seconds_left} s and uses the"
        )),
        Row::Muted("firmware that started this stick, which is the right choice".into()),
        Row::Muted("on almost every machine.".into()),
    ]
}

/// One step of the install as the screen names it: what it is while it
/// waits, and what it says while it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub todo: &'static str,
    pub doing: &'static str,
}

const DOWNLOAD: Step = Step {
    todo: "Download LosOS",
    doing: "Downloading LosOS",
};
const DISKS: Step = Step {
    todo: "Erase and encrypt the disks",
    doing: "Erasing and encrypting the disks",
};
const MESH: Step = Step {
    todo: "Read the mesh's configuration",
    doing: "Reading the mesh's configuration",
};
const SEAL: Step = Step {
    todo: "Seal the disk key to the TPM chip",
    doing: "Sealing the disk key to the TPM chip",
};
const SYSTEM: Step = Step {
    todo: "Install the system",
    doing: "Installing the system (substituting from cache)",
};
const FINISH: Step = Step {
    todo: "Finish",
    doing: "Finishing",
};

/// The step an action opens, for the actions that open one.
fn opens(action: &InstallAction) -> Option<Step> {
    match action {
        InstallAction::CloneFlake(..) => Some(DOWNLOAD),
        InstallAction::LayProvision(..) => Some(MESH),
        InstallAction::RunDisko(_) | InstallAction::RunDiskoScript(_) => Some(DISKS),
        InstallAction::EnrollTpm(..) => Some(SEAL),
        InstallAction::RunNixosInstall(_) => Some(SYSTEM),
        InstallAction::LayFlake(..) => Some(FINISH),
        _ => None,
    }
}

/// The plan's steps, and for each action the step it belongs to.
///
/// The small actions between two steps (writing the target file, the
/// keyfile, the bind mount) belong to the step that follows them, since
/// they prepare it; the ones after the last step belong to the last step.
pub fn steps(acts: &[InstallAction]) -> (Vec<Step>, Vec<usize>) {
    let list: Vec<Step> = acts.iter().filter_map(opens).collect();
    let mut owner = vec![0; acts.len()];
    let mut next = list.len();
    for (i, a) in acts.iter().enumerate().rev() {
        if opens(a).is_some() {
            next -= 1;
            owner[i] = next;
        } else {
            owner[i] = next.min(list.len().saturating_sub(1));
        }
    }
    (list, owner)
}

/// What the screen knows about the install while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub steps: Vec<Step>,
    pub current: usize,
    pub drives: Vec<String>,
    pub tpm: bool,
    /// Seconds spent waiting for the network so far, while waiting.
    pub network_wait: Option<u64>,
    /// Short, truthful sub-activity inside the current step.
    pub activity: Option<String>,
}

/// The install's steps, the current one marked.
pub(crate) fn progress(p: &Progress) -> Vec<Row> {
    let mut rows = vec![
        Row::Head("Installing LosOS".into()),
        Row::Muted(format!("Onto {}", p.drives.join(", "))),
        Row::Gap,
    ];
    for (i, step) in p.steps.iter().enumerate() {
        rows.push(match i.cmp(&p.current) {
            std::cmp::Ordering::Less => Row::Plain(format!("✓  {}", step.todo)),
            std::cmp::Ordering::Equal => Row::Current(step.doing.into()),
            std::cmp::Ordering::Greater => Row::Muted(step.todo.into()),
        });
    }
    if let Some(activity) = &p.activity {
        rows.push(Row::Strong(format!("Now: {activity}")));
    }
    rows.push(Row::Gap);
    if let Some(secs) = p.network_wait {
        rows.push(Row::Warn(format!("No network yet ({secs} s)")));
        rows.push(Row::Muted(
            "Plug in an Ethernet cable; the install goes on by itself.".into(),
        ));
        rows.push(Row::Muted(
            "For Wi-Fi, press Alt+F2 and run nmtui there.".into(),
        ));
    } else {
        rows.push(Row::Muted(
            "Leave the machine on. The install needs no answers from here.".into(),
        ));
    }
    if !p.tpm {
        rows.push(Row::Gap);
        rows.push(Row::Warn("This machine has no TPM chip.".into()));
        rows.push(Row::Muted(
            "The disk key goes on the unencrypted boot partition.".into(),
        ));
    }
    rows
}

/// How the install ended when it worked. `installed` is false for the
/// runs that stop after the disks (`--disko-script`, `--no-install`).
#[must_use]
pub fn finished(installed: bool, tpm: bool) -> Vec<Row> {
    finished_with(installed, tpm, &[], &Offer::None)
}

/// What the installer offers to do about a problem it saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer {
    /// Nothing: no problem, or a medium built to send no reports.
    None,
    /// The handbook explains it: the page's title and address.
    Documented { title: String, url: String },
    /// A report, written out on screen 7, sent with R.
    Report,
}

/// The rows that say what was seen while the install ran.
fn spike_rows(spikes: &[String]) -> Vec<Row> {
    if spikes.is_empty() {
        return Vec::new();
    }
    let mut rows = vec![Row::Gap, Row::Warn("While it ran".into())];
    for line in spikes {
        rows.extend(wrap(line, WRAP).into_iter().map(Row::Muted));
    }
    rows
}

fn report_rows() -> Vec<Row> {
    vec![
        Row::Gap,
        Row::Strong("Press R to send a report of this to the LosOS developers.".into()),
        Row::Muted("Read it first on screen 7: hold Alt and press F7.".into()),
        Row::Muted("Nothing leaves this machine until you press R.".into()),
    ]
}

/// How it ended when it worked, with what was seen meanwhile (`spikes`,
/// one line each) and what the installer offers to do about it.
#[must_use]
pub fn finished_with(installed: bool, tpm: bool, spikes: &[String], offer: &Offer) -> Vec<Row> {
    let any = if *offer == Offer::Report {
        "any other key"
    } else {
        "any key"
    };
    let mut rows = if installed {
        vec![
            Row::Head("LosOS is installed".into()),
            Row::Gap,
            Row::Strong(format!("Remove the stick, then press {any} to restart.")),
            Row::Muted("The box shows its address on this screen once it is up.".into()),
        ]
    } else {
        vec![
            Row::Head("The disks are ready".into()),
            Row::Gap,
            Row::Muted("This run stopped before installing the system.".into()),
        ]
    };
    if !tpm {
        rows.extend([
            Row::Gap,
            Row::Warn("This box has no TPM chip.".into()),
            Row::Muted("Its disk key is on the unencrypted boot partition,".into()),
            Row::Muted("so anyone who takes the disk can read your files.".into()),
        ]);
    }
    rows.extend(spike_rows(spikes));
    if *offer == Offer::Report {
        rows.extend(report_rows());
    }
    rows
}

/// An error as the panel shows it: a capital first letter and a full stop.
/// The installer's errors are written for its log, lower case and bare.
/// A failed command's error opens with the command line itself
/// (`disko … failed (exit status: 1)`), and a program's name keeps its
/// own spelling: "Disko" and "Nixos-install" are not commands.
fn sentence(error: &str) -> String {
    let error = error.trim();
    if error.is_empty() {
        return String::new();
    }
    let opens_with_command = error
        .find(" failed (")
        .is_some_and(|at| !error[..at].contains([':', ';', '\n']));
    let mut out = if opens_with_command {
        error.to_string()
    } else {
        let mut chars = error.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().chain(chars).collect(),
            None => String::new(),
        }
    };
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// How the install ended when it failed.
#[must_use]
pub fn failed(error: &str) -> Vec<Row> {
    failed_with(error, &[], &Offer::None)
}

/// How it ended when it failed, with what was seen meanwhile and what the
/// installer offers to do about it.
pub fn failed_with(error: &str, spikes: &[String], offer: &Offer) -> Vec<Row> {
    let mut rows = vec![Row::Warn("The install failed".into()), Row::Gap];
    rows.extend(wrap(&sentence(error), WRAP).into_iter().map(Row::Plain));
    rows.extend(spike_rows(spikes));
    match offer {
        Offer::None => {}
        Offer::Documented { title, url } => rows.extend([
            Row::Gap,
            Row::Strong(format!("The handbook explains this: {title}")),
            Row::Muted(format!(
                "On a phone or another computer: {}",
                url.trim_start_matches("https://")
            )),
        ]),
        Offer::Report => rows.extend(report_rows()),
    }
    rows.extend([
        Row::Gap,
        Row::Muted("The full command log is on tty2 (Alt+F2).".into()),
        Row::Muted(
            if *offer == Offer::Report {
                "Press any other key for a shell."
            } else {
                "Press any key for a shell."
            }
            .into(),
        ),
    ]);
    rows
}

/// Sending a report: asking GitHub for a code.
#[must_use]
pub fn send_starting() -> Vec<Row> {
    vec![
        Row::Head("Sending the report".into()),
        Row::Gap,
        Row::Current("Asking GitHub for a code".into()),
        Row::Gap,
        Row::Muted("Press any key to stop.".into()),
    ]
}

/// Sending a report: the code the person enters on GitHub.
#[must_use]
pub fn send_code(uri: &str, code: &str) -> Vec<Row> {
    vec![
        Row::Head("Sending the report".into()),
        Row::Gap,
        Row::Plain("On a phone or another computer, open".into()),
        Row::Strong(uri.trim_start_matches("https://").into()),
        Row::Plain("sign in to GitHub and enter this code:".into()),
        Row::Gap,
        Row::Strong(code.into()),
        Row::Gap,
        Row::Current("Waiting for the code".into()),
        Row::Muted("The report is sent as the account that enters it.".into()),
        Row::Muted("Press any key to stop.".into()),
    ]
}

/// The report went out: where it is now.
#[must_use]
pub fn send_done(url: &str, existing: bool) -> Vec<Row> {
    vec![
        Row::Head(
            if existing {
                "Added to a report already open"
            } else {
                "Report sent"
            }
            .into(),
        ),
        Row::Gap,
        Row::Strong(url.trim_start_matches("https://").into()),
        Row::Muted("Thank you. Press any key to go on.".into()),
    ]
}

/// The report did not go out, and why.
pub fn send_failed(why: &str) -> Vec<Row> {
    let mut rows = vec![Row::Warn("The report was not sent".into()), Row::Gap];
    rows.extend(wrap(&sentence(why), WRAP).into_iter().map(Row::Plain));
    rows.extend([
        Row::Gap,
        Row::Strong("Press R to try again, any other key to go on.".into()),
    ]);
    rows
}

#[cfg(test)]
mod tests;
