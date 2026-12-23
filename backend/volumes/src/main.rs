//! losos-volumes: the Docker volume driver `losos`. Run as root by
//! `modules/volumes.nix`, because it connects disks and mounts them.

use std::os::unix::fs::{chown, PermissionsExt as _};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context as _;
use losos_volumes::device::{Account, Device};
use losos_volumes::docker::Docker;
use losos_volumes::mounts::Mounts;
use losos_volumes::plugin::Plugin;
use tokio::net::UnixListener;
use tokio::signal::unix::{signal, SignalKind};

/// Where the service finds what it needs; each from the environment.
struct Config;

impl Config {
    fn path(name: &str, usual: &str) -> PathBuf {
        std::env::var_os(name).map_or_else(|| usual.into(), PathBuf::from)
    }

    /// The accounts with a Docker daemon, from a file of lines such as
    /// `notshared:500000`: a name, and the first of its daemon user's
    /// sub-ids. A rebuild may change it while this service runs.
    fn accounts() -> anyhow::Result<Vec<Account>> {
        let file = Self::path("LOSOS_VOLUMES_ACCOUNTS", "/etc/losos/volume-accounts");
        let all = std::fs::read_to_string(&file).context("no accounts are set")?;
        let users = std::fs::read_to_string("/etc/passwd")?;
        let read = |entry: &str| {
            let (name, sub) = entry.split_once(':').context("an account with no ids")?;
            let user = format!("docker-{name}");
            let line = users
                .lines()
                .map(|line| line.split(':').collect::<Vec<_>>());
            let line = line
                .into_iter()
                .find(|words| words.first() == Some(&user.as_str()));
            let line = line.with_context(|| format!("no user {user}"))?;
            anyhow::Ok(Account {
                name: name.to_string(),
                user: line.get(2).context("no user id")?.parse()?,
                group: line.get(3).context("no group id")?.parse()?,
                first_sub_id: sub.parse()?,
            })
        };
        all.split_whitespace().map(read).collect()
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    losos_trace::Stderr::init("info");
    match Service::run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

struct Service;

impl Service {
    async fn run() -> anyhow::Result<()> {
        let run = Config::path("LOSOS_VOLUMES_RUN", "/run/losos-volumes");
        let root = Config::path("LOSOS_VOLUMES_ROOT", "/var/lib/losos-volumes");
        let hive = Config::path("LOSOS_HIVEMIND_VOLUMES", "/run/losos-hivemind/volumes.sock");
        let mut accounts = Vec::new();
        Device::clear(&root).await?;
        let mounts = Arc::new(Mounts::new(hive, run.clone(), root));
        Self::welcome(&mut accounts, &run, &mounts)?;
        tokio::spawn(Self::tidy(mounts.clone()));
        let mut stop = signal(SignalKind::terminate())?;
        let mut every = tokio::time::interval(Duration::from_secs(10));
        loop {
            tokio::select! {
                _ = stop.recv() => break,
                _ = every.tick() => {}
            }
            mounts.sweep().await;
            if let Err(error) = Self::welcome(&mut accounts, &run, &mounts) {
                tracing::warn!("{error:#}");
            }
            for account in &accounts {
                let socket = format!("/run/losos-docker/{}/docker.sock", account.name);
                if let Err(error) = Docker(socket.as_ref()).introduce().await {
                    tracing::debug!("{}: {error:#}", account.name);
                }
            }
        }
        mounts.close_all().await;
        Ok(())
    }

    /// Serve every account that is not served yet.
    fn welcome(
        served: &mut Vec<Account>,
        run: &std::path::Path,
        mounts: &Arc<Mounts>,
    ) -> anyhow::Result<()> {
        for account in Config::accounts()? {
            if served.iter().all(|one| one.name != account.name) {
                mounts.admit(&account)?;
                Self::serve(run, account.clone(), mounts.clone())?;
                tracing::info!("answering the Docker of {}", account.name);
                served.push(account);
            }
        }
        Ok(())
    }

    /// Clear this box's copies of deleted volumes, every few minutes.
    async fn tidy(mounts: Arc<Mounts>) {
        let mut every = tokio::time::interval(Duration::from_secs(300));
        loop {
            every.tick().await;
            if let Ok(places) = mounts.places().await {
                places.tidy().await;
            }
        }
    }

    /// Answer one account's Docker on a socket only its user may open.
    fn serve(run: &std::path::Path, account: Account, mounts: Arc<Mounts>) -> anyhow::Result<()> {
        let socket = run.join(format!("{}.sock", account.name));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket)?;
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
        chown(&socket, Some(account.user), Some(account.group))?;
        let router = Plugin { account, mounts }.router();
        tokio::spawn(async move {
            if let Err(error) = axum::serve(listener, router).await {
                tracing::error!("the plugin socket ended: {error}");
            }
        });
        Ok(())
    }
}
