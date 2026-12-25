//! Problem reports from the installer medium: an install that stopped, and
//! memory or processor use that spiked while it ran.
//!
//! What a report says and how it is sent are `losos-report`'s, the crate
//! the box's problems plugin uses too (`backend/plugins/report`). What a
//! spike is and the texts around a report are `losos-installer-core`'s
//! (`spikes`, `report`). This is the medium's I/O: the tools' output kept
//! in `/run`, a watcher that reads `/proc` once a second, and GitHub
//! reached with curl. Nothing leaves the machine until the person installing
//! has read the report on screen 7 and pressed a key to send it.

use losos_installer_core::report::{GitHubCall, Medium, Page, Place, Stop, ToolOutput};
use losos_installer_core::spikes::{self, Limits, Meter, Sampler, Seen, Stretch};
use losos_report::install::{self, Process, Resource, Spike};
use losos_report::{
    Call, Failure, FormFields, Known, Meminfo, Progress, Report, System, SystemFiles, Target,
    Transport,
};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The tools' output, kept for a report (`LOSOS_INSTALL_LOG`).
pub const DEFAULT_LOG: &str = "/run/losos-install/output.log";
/// The report written for the person to read (`LOSOS_INSTALL_REPORT`).
pub const DEFAULT_REPORT: &str = "/run/losos-install/report.md";

/// Where the install is. The watcher and a failure read it.
static STEP: Mutex<Place> = Mutex::new(Place::before_the_first_step());

/// The install moved on to step `n` of `total`.
pub fn note_step(title: &str, n: usize, total: usize) {
    if let Ok(mut s) = STEP.lock() {
        *s = Place {
            title: title.to_owned(),
            number: n,
            total,
        };
    }
}

fn current_step() -> Place {
    STEP.lock().map_or_default(|s| s.clone())
}

fn env_path(name: &str, default: &str) -> PathBuf {
    std::env::var_os(name).map_or_else(|| PathBuf::from(default), PathBuf::from)
}

/// The file the tools' output goes to, its folder made owner-only.
#[must_use]
pub fn log_path() -> PathBuf {
    let path = env_path("LOSOS_INSTALL_LOG", DEFAULT_LOG);
    if let Some(dir) = path.parent() {
        if std::fs::create_dir_all(dir).is_ok() {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
    }
    path
}

/// One line of the installer's own into the kept output.
pub fn keep_line(line: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path())
    {
        let _ = writeln!(f, "{line}");
    }
}

/// The end of the kept output, as a report carries it.
#[must_use]
pub fn read_log() -> Vec<String> {
    ToolOutput::tail(&std::fs::read(log_path()).unwrap_or_default())
}

// ── Spikes ──────────────────────────────────────────────────────────────

/// A stretch of high use as `losos-report` writes it.
struct Reported;

impl Reported {
    fn spike(stretch: Stretch) -> Spike {
        Spike {
            resource: match stretch.resource {
                spikes::Resource::Memory => Resource::Memory,
                spikes::Resource::Processor => Resource::Cpu,
            },
            peak: stretch.peak,
            threshold: stretch.threshold,
            seconds: stretch.seconds,
            step: stretch.step,
            top: stretch
                .top
                .into_iter()
                .map(|process| Process {
                    name: process.name,
                    rss_mib: process.rss_mib,
                    cpu_percent: process.cpu_percent,
                })
                .collect(),
            samples: stretch.samples,
        }
    }

    /// Same resource, same step: the same spike.
    fn fingerprint(stretch: &Stretch) -> String {
        Self::spike(stretch.clone()).fingerprint()
    }
}

/// `/proc/meminfo`'s share in use, in percent.
#[must_use]
pub fn memory_percent(meminfo: &str) -> Option<u64> {
    let total = Meminfo(meminfo).field("MemTotal")?;
    let available = Meminfo(meminfo).field("MemAvailable")?;
    Meter::memory(total, available)
}

/// Every process now.
fn processes() -> Vec<Seen> {
    let Ok(dir) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    dir.flatten()
        .filter_map(|e| {
            let pid: u32 = e.file_name().to_str()?.parse().ok()?;
            let stat = std::fs::read_to_string(e.path().join("stat")).ok()?;
            Seen::from_stat(pid, &stat)
        })
        .collect()
}

/// The watcher: a thread that samples memory and processor once a second
/// while the install runs.
pub struct Watch {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<Vec<Spike>>>,
}

impl Watch {
    #[must_use]
    pub fn start() -> Watch {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("losos-spikes".into())
            .spawn(move || {
                let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
                let limits = Limits::from_settings(|name| std::env::var(name).ok());
                let mut sampler = Sampler::new(limits, Reported::fingerprint, &read("/proc/stat"));
                while !flag.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_secs(1));
                    let doing = current_step().title;
                    let mem = memory_percent(&read("/proc/meminfo")).unwrap_or(0);
                    sampler.second(&doing, mem, &read("/proc/stat"), processes);
                }
                sampler.finish().into_iter().map(Reported::spike).collect()
            })
            .ok();
        Watch { stop, thread }
    }

    /// Stops the watcher and answers what it saw.
    #[must_use]
    pub fn finish(mut self) -> Vec<Spike> {
        self.stop.store(true, Ordering::Relaxed);
        self.thread
            .take()
            .and_then(|t| t.join().ok())
            .unwrap_or_default()
    }
}

// ── The report ──────────────────────────────────────────────────────────

/// The systemd credential the GitHub App's client ID comes in.
pub const CLIENT_ID_CREDENTIAL: &str = "report-client-id";

/// The GitHub App reports sign in with: the installer unit's credential
/// `report-client-id` (modules/installer.nix: `ImportCredential=`, or
/// `SetCredential=` from a medium built with one), never a variable. None
/// on a medium that has none.
#[must_use]
pub fn client_id() -> Option<String> {
    let dir = std::env::var_os("CREDENTIALS_DIRECTORY")?;
    client_id_in(Path::new(&dir))
}

fn client_id_in(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(CLIENT_ID_CREDENTIAL)).ok()?;
    Medium::client_id(&text)
}

/// Where reports go, when this medium can send them.
#[must_use]
pub fn target() -> Option<Target> {
    let env = |n: &str| std::env::var(n).ok();
    Target::from_settings(
        env("LOSOS_REPORT_REPOSITORY").as_deref(),
        client_id().as_deref(),
        env("LOSOS_REPORT_LOGIN").as_deref(),
        env("LOSOS_REPORT_API").as_deref(),
    )
}

/// The machine, as the report's table names it.
#[must_use]
pub fn system() -> System {
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    // The medium stamps its release into the environment as the box does.
    let release = std::env::var("LOSOS_RELEASE").ok();
    let files = SystemFiles {
        os_release: Medium::os_release(read("/etc/os-release"), release.as_deref()),
        cpuinfo: read("/proc/cpuinfo"),
        meminfo: read("/proc/meminfo"),
        vendor: read("/sys/class/dmi/id/sys_vendor"),
        product: read("/sys/class/dmi/id/product_name"),
        kernel: read("/proc/sys/kernel/osrelease"),
        efi: Path::new("/sys/firmware/efi").exists(),
    };
    System::from_files(&files, std::env::consts::ARCH)
}

/// This boot's warnings and errors.
#[must_use]
pub fn journal() -> Vec<String> {
    Command::new("journalctl")
        .args([
            "-b",
            "-p",
            "warning",
            "--no-pager",
            "-o",
            "short-iso",
            "--no-hostname",
            "-n",
            "200",
        ])
        .stderr(Stdio::null())
        .output()
        .map_or_default(|o| ToolOutput::journal(&o.stdout))
}

/// What a failed install left: the step it stopped at, the error and the
/// output.
#[must_use]
pub fn failure(message: &str) -> Failure {
    let place = current_step();
    Failure {
        step: place.name(),
        position: (place.number, place.total),
        message: Stop::message(message).to_owned(),
        log: read_log(),
    }
}

/// The handbook's page for `failure`, when it explains it.
#[must_use]
pub fn documented(failure: &Failure) -> Option<Known> {
    install::documented(failure)
}

/// The console the report is read on (`LOSOS_REPORT_TTY`).
#[must_use]
pub fn report_tty() -> u32 {
    Page::console(std::env::var("LOSOS_REPORT_TTY").ok().as_deref())
}

/// Writes `report` where the person reads it: the file, and a pager on
/// screen [`report_tty`] that starts again when it is closed. Scrolling a
/// console back is gone from the kernel, so a long report needs `less`.
pub fn show(report: &Report) {
    let page = Page {
        title: &report.title,
        body: &report.body,
    };
    let path = env_path("LOSOS_INSTALL_REPORT", DEFAULT_REPORT);
    let _ = std::fs::write(&path, page.file());
    let view = path.with_extension("view");
    let n = report_tty();
    let _ = std::fs::write(&view, page.view());
    let Ok(tty) = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!("/dev/tty{n}"))
    else {
        return;
    };
    let (Ok(out), Ok(err)) = (tty.try_clone(), tty.try_clone()) else {
        return;
    };
    // Its own session with screen n as the terminal, so less reads that
    // screen's keys. -f: it outlives the installer, for a reader who
    // comes back after a shell.
    let _ = Command::new("setsid")
        .args([
            "-c",
            "-f",
            "sh",
            "-c",
            "while :; do less -R -- \"$0\"; done",
        ])
        .arg(&view)
        .env("LESSSECURE", "1")
        .stdin(tty)
        .stdout(out)
        .stderr(err)
        .spawn();
}

/// Reaches GitHub with curl. A token never goes on a command line: curl
/// reads it from its standard input as a config line.
pub struct Curl {
    pub cancel: Arc<AtomicBool>,
    dir: PathBuf,
}

impl Curl {
    #[must_use]
    pub fn new(cancel: Arc<AtomicBool>) -> Curl {
        let dir = log_path()
            .parent()
            .map_or_else(|| PathBuf::from("/run/losos-install"), Path::to_path_buf);
        Curl { cancel, dir }
    }

    fn run(args: &[String], config: &str) -> Result<(u16, Value), String> {
        let mut child = Command::new("curl")
            .args(["-sS", "--max-time", "60", "-K", "-", "-w", "\n%{http_code}"])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("could not start curl: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(config.as_bytes());
        }
        let out = child.wait_with_output().map_err(|e| format!("curl: {e}"))?;
        if !out.status.success() {
            return Err(GitHubCall::unreachable(&out.stderr));
        }
        Ok(GitHubCall::answer(&out.stdout))
    }
}

impl Transport for Curl {
    fn call(&mut self, call: &Call) -> Result<(u16, Value), String> {
        match call {
            Call::Form { url, fields } => {
                let config = GitHubCall::form(&fields.form_encoded());
                Self::run(std::slice::from_ref(url), &config)
            }
            Call::Get { url, query, token } => Self::run(
                &[format!("{url}?{}", query.form_encoded())],
                &GitHubCall::get(token),
            ),
            Call::Post { url, body, token } => {
                // The body can be long; it goes through a file of its own.
                let file = self.dir.join("send.json");
                std::fs::write(&file, body.to_string()).map_err(|e| e.to_string())?;
                let result = Self::run(
                    &[
                        "--data-binary".into(),
                        format!("@{}", file.display()),
                        url.clone(),
                    ],
                    &GitHubCall::post(token),
                );
                let _ = std::fs::remove_file(&file);
                result
            }
        }
    }

    fn wait(&mut self, secs: u64) -> bool {
        for _ in 0..secs {
            if self.cancel.load(Ordering::Relaxed) {
                return false;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        !self.cancel.load(Ordering::Relaxed)
    }
}

/// Sends `report` on a thread of its own, telling `progress` as it goes;
/// set `cancel` to stop it while it waits for the code.
pub fn send_in_background(
    target: Target,
    report: Report,
    cancel: Arc<AtomicBool>,
    progress: impl FnMut(Progress) + Send + 'static,
) -> std::thread::JoinHandle<Result<(), String>> {
    std::thread::spawn(move || {
        let mut progress = progress;
        let mut curl = Curl::new(cancel);
        target
            .send(&report, &report.body, &mut curl, &mut progress)
            .map_err(|refusal| refusal.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_id_is_the_credential_or_nothing() {
        let dir = std::env::temp_dir().join(format!("losos-report-cred-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(client_id_in(&dir), None);
        std::fs::write(dir.join(CLIENT_ID_CREDENTIAL), "\n").unwrap();
        assert_eq!(client_id_in(&dir), None);
        std::fs::write(dir.join(CLIENT_ID_CREDENTIAL), "Iv23test\n").unwrap();
        assert_eq!(client_id_in(&dir).as_deref(), Some("Iv23test"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_failure_leaves_the_screen_pointer_out() {
        let f = failure(&format!(
            "/etc/losos/disko-script failed (exit status: 7); {}",
            Stop::tty2_hint()
        ));
        assert_eq!(f.message, "/etc/losos/disko-script failed (exit status: 7)");
    }

    #[test]
    fn a_stretch_is_reported_as_it_was_seen() {
        let stretch = |step: &str| Stretch {
            resource: spikes::Resource::Processor,
            peak: 97,
            threshold: 95,
            seconds: 61,
            step: step.into(),
            top: vec![spikes::Process {
                name: "nix".into(),
                rss_mib: 3000,
                cpu_percent: 100,
            }],
            samples: vec![96, 97],
        };
        let spike = Spike {
            resource: Resource::Cpu,
            peak: 97,
            threshold: 95,
            seconds: 61,
            step: "Unpacking".into(),
            top: vec![Process {
                name: "nix".into(),
                rss_mib: 3000,
                cpu_percent: 100,
            }],
            samples: vec![96, 97],
        };
        assert_eq!(
            Reported::fingerprint(&stretch("Unpacking")),
            spike.fingerprint()
        );
        assert_eq!(Reported::spike(stretch("Unpacking")), spike);
    }

    #[test]
    fn memory_in_use_is_what_is_not_available() {
        let meminfo = "MemTotal:        4000000 kB\nMemFree: 1 kB\nMemAvailable:     400000 kB\n";
        assert_eq!(memory_percent(meminfo), Some(90));
    }
}
