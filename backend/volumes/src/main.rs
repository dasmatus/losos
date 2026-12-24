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
use losos_volumes::placing::Places;
use losos_volumes::plugin::Plugin;
use tokio::net::UnixListener;
use tokio::signal::unix::{signal, SignalKind};
use tokio::task::JoinHandle;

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
    if std::env::args().nth(1).as_deref() == Some("survey") {
        return Service::survey().await;
    }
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
    fn hive() -> PathBuf {
        Config::path("LOSOS_HIVEMIND_VOLUMES", "/run/losos-hivemind/volumes.sock")
    }

    /// `losos-volumes survey`: the mesh's storage as one line of JSON, for
    /// lososd's hive plugin, which reaches programs but not sockets.
    async fn survey() -> ExitCode {
        let looked = Places::look(&Self::hive()).await;
        let told = match looked {
            Ok(places) => serde_json::to_string(&places.survey().await).map_err(Into::into),
            Err(error) => Err(error),
        };
        match told {
            Ok(line) => println!("{line}"),
            Err(error) => {
                tracing::error!("{error:#}");
                return ExitCode::FAILURE;
            }
        }
        ExitCode::SUCCESS
    }

    async fn run() -> anyhow::Result<()> {
        let run = Config::path("LOSOS_VOLUMES_RUN", "/run/losos-volumes");
        let root = Config::path("LOSOS_VOLUMES_ROOT", "/var/lib/losos-volumes");
        let mut served = Vec::new();
        Device::clear(&root).await?;
        let mounts = Arc::new(Mounts::new(Self::hive(), run.clone(), root));
        Self::welcome(&mut served, &run, &mounts)?;
        tokio::spawn(Self::tidy(mounts.clone()));
        let mut stop = signal(SignalKind::terminate())?;
        let mut every = tokio::time::interval(Duration::from_secs(10));
        loop {
            tokio::select! {
                _ = stop.recv() => break,
                _ = every.tick() => {}
            }
            mounts.sweep().await;
            if let Err(error) = Self::welcome(&mut served, &run, &mounts) {
                tracing::warn!("{error:#}");
            }
            for (name, _) in &served {
                let socket = format!("/run/losos-docker/{name}/docker.sock");
                if let Err(error) = Docker(socket.as_ref()).introduce().await {
                    tracing::debug!("{name}: {error:#}");
                }
            }
        }
        mounts.close_all().await;
        Ok(())
    }

    /// Serve every account that is not served yet, and no longer those
    /// that were switched off.
    fn welcome(
        served: &mut Vec<(String, JoinHandle<()>)>,
        run: &std::path::Path,
        mounts: &Arc<Mounts>,
    ) -> anyhow::Result<()> {
        let accounts = Config::accounts()?;
        served.retain(|(name, serving)| {
            let stays = accounts.iter().any(|account| account.name == *name);
            if !stays {
                tracing::info!("no longer answering the Docker of {name}");
                mounts.dismiss(name);
                serving.abort();
                let _ = std::fs::remove_file(run.join(format!("{name}.sock")));
            }
            stays
        });
        for account in accounts {
            if served.iter().all(|(name, _)| *name != account.name) {
                mounts.admit(&account)?;
                let name = account.name.clone();
                let serving = Self::serve(run, account, mounts.clone())?;
                tracing::info!("answering the Docker of {name}");
                served.push((name, serving));
            }
        }
        Ok(())
    }

    /// Clear this box's copies of deleted volumes, every minute.
    async fn tidy(mounts: Arc<Mounts>) {
        let mut every = tokio::time::interval(Duration::from_secs(60));
        loop {
            every.tick().await;
            if let Ok(places) = mounts.places().await {
                places.tidy().await;
            }
        }
    }

    /// Answer one account's Docker on a socket only its user may open.
    fn serve(
        run: &std::path::Path,
        account: Account,
        mounts: Arc<Mounts>,
    ) -> anyhow::Result<JoinHandle<()>> {
        let socket = run.join(format!("{}.sock", account.name));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket)?;
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
        chown(&socket, Some(account.user), Some(account.group))?;
        let router = Plugin { account, mounts }.router();
        Ok(tokio::spawn(async move {
            if let Err(error) = axum::serve(listener, router).await {
                tracing::error!("the plugin socket ended: {error}");
            }
        }))
    }
}
