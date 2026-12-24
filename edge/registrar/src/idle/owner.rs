//! The box's load without the mesh's jobs. A rented job keeps the CPU busy,
//! and a box that counted it as its owner's work would close its own window
//! on the job. While the mesh's containers work, the owner's load is the CPU
//! time everything else used, smoothed over a minute like the load average.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// CPU time since boot, in microseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Used {
    /// All of the box's, over every core.
    whole: u64,
    /// What the mesh's containers used of it.
    mesh: u64,
}

/// The numbers the measure goes by.
enum Span {
    /// The window the load average smooths over.
    Smooth,
    /// How long after the mesh's last work the load average still holds it.
    Quiet,
}

impl Span {
    fn seconds(&self) -> f64 {
        match self {
            Self::Smooth => 60.0,
            Self::Quiet => 300.0,
        }
    }
}

/// The owner's load, measured from one heartbeat to the next.
#[derive(Debug, Default)]
struct OwnerLoad {
    last: Option<Used>,
    smooth: f64,
    /// Seconds since the mesh last used the CPU, while that still matters.
    quiet: Option<f64>,
}

/// [`OwnerLoad`] over this box's own files and clock.
pub(crate) struct OwnerMeter(Mutex<(OwnerLoad, Instant)>);

impl OwnerMeter {
    pub(crate) fn new() -> Self {
        Self(Mutex::new((OwnerLoad::default(), Instant::now())))
    }

    /// Whether the owner uses less than `threshold` of the box. A load that
    /// cannot be read is busy: "I could not tell" and "I am free" must never
    /// be the same answer to the mesh.
    pub(crate) fn is_idle(&self, threshold: f64) -> bool {
        self.load()
            .is_some_and(|load| super::is_idle(load, threshold))
    }

    /// The owner's load per core since the last call.
    fn load(&self) -> Option<f64> {
        let average = super::current_load()?;
        let mut owner = self.0.lock().ok()?;
        let past = owner.1.elapsed();
        owner.1 = Instant::now();
        let cpus = super::num_cpus();
        Some(owner.0.next(average, Used::read(), past, cpus))
    }
}

impl OwnerLoad {
    /// The owner's load per core `past` after the last call. `average` is the
    /// load average per core, which is the answer while the mesh does nothing.
    fn next(&mut self, average: f64, used: Option<Used>, past: Duration, cpus: usize) -> f64 {
        let last = std::mem::replace(&mut self.last, used);
        let (Some(last), Some(used)) = (last, used) else {
            self.smooth = average;
            return average;
        };
        let past = past.as_secs_f64();
        let mesh = Self::micros(used.mesh, last.mesh);
        if mesh > 0.0 {
            self.quiet = Some(0.0);
        } else {
            self.quiet = self
                .quiet
                .map(|quiet| quiet + past)
                .filter(|quiet| *quiet < Span::Quiet.seconds());
        }
        if self.quiet.is_none() || past <= 0.0 {
            self.smooth = average;
            return average;
        }
        let owner = (Self::micros(used.whole, last.whole) - mesh).max(0.0);
        let cpus = f64::from(u32::try_from(cpus.max(1)).unwrap_or(u32::MAX));
        let share = owner / 1_000_000.0 / past / cpus;
        let keep = (-past / Span::Smooth.seconds()).exp();
        self.smooth = self.smooth * keep + share * (1.0 - keep);
        self.smooth
    }

    fn micros(now: u64, before: u64) -> f64 {
        Duration::from_micros(now.saturating_sub(before)).as_secs_f64() * 1_000_000.0
    }
}

impl Used {
    /// Both readings, or `None` when `/proc/stat` is unreadable. No container
    /// of the mesh's yet counts as none used.
    fn read() -> Option<Self> {
        let whole = Self::whole(&std::fs::read_to_string("/proc/stat").ok()?)?;
        let mesh = Self::folder()
            .and_then(|folder| std::fs::read_to_string(folder.join("cpu.stat")).ok())
            .and_then(|text| Self::mesh(&text))
            .unwrap_or(0);
        Some(Self { whole, mesh })
    }

    /// The cgroup that holds the containers of the mesh's daemon and nothing
    /// else (`modules/docker.nix`). `NixOS` picks the uid on each box.
    fn folder() -> Option<PathBuf> {
        let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
        let uid = Self::uid(&passwd, "docker-mesh")?;
        Some(PathBuf::from(format!(
            "/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/user.slice"
        )))
    }

    fn uid(passwd: &str, name: &str) -> Option<u32> {
        let mut fields = passwd
            .lines()
            .map(|line| line.split(':'))
            .find_map(|mut fields| (fields.next() == Some(name)).then_some(fields))?;
        fields.nth(1)?.parse().ok()
    }

    /// The busy time of `/proc/stat`'s first line: user, nice, system, irq,
    /// softirq and steal, in hundredths of a second.
    fn whole(stat: &str) -> Option<u64> {
        let line = stat.lines().next()?.strip_prefix("cpu ")?;
        let ticks: Vec<u64> = line
            .split_whitespace()
            .map_while(|field| field.parse().ok())
            .collect();
        let busy = [0, 1, 2, 5, 6, 7].map(|at| ticks.get(at).copied());
        let busy: Option<u64> = busy.into_iter().sum();
        Some(busy? * 10_000)
    }

    fn mesh(cpu_stat: &str) -> Option<u64> {
        cpu_stat
            .lines()
            .find_map(|line| line.strip_prefix("usage_usec "))?
            .trim()
            .parse()
            .ok()
    }
}

#[cfg(test)]
mod tests;
