//! The command line: every subcommand and its flags.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, losos_fields::Fields)]
#[fields(get, take(cmd))]
#[command(
    name = "speedrun",
    version,
    about = "A faster VCS: chunked sync, workspace auto-commits, relevant-only checks",
    long_about = "Workspaces are linked worktrees over one shared object store. \
                  Edits auto-commit as snapshots on the next run. Sync sends \
                  only chunks the far side lacks."
)]
pub(crate) struct Cli {
    /// Worker threads for hashing and checks (0 = auto, up to 8).
    #[arg(short = 'j', long = "jobs", global = true, default_value_t = 0)]
    jobs: usize,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
pub(crate) enum Cmd {
    /// Initialise a repository here (or at PATH).
    Init {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Clone a bare speedrun directory (or repo root) into PATH.
    Clone { src: PathBuf, dst: Option<PathBuf> },
    /// Auto-snapshot pending edits and report the change set.
    Status,
    /// Show the latest snapshot's changes vs its parent (as recorded:
    /// run status first to record pending edits).
    Diff,
    /// Force the auto-snapshot now (status, merge and sync do it too).
    Snapshot,
    /// Snapshot history of the current workspace, as recorded: log does
    /// not scan the worktree.
    Log {
        #[arg(short = 'n', long = "limit", default_value_t = 20)]
        limit: usize,
    },
    /// Workspaces: linked worktrees with their own auto-commits.
    Workspace {
        #[command(subcommand)]
        cmd: WorkspaceCmd,
    },
    /// Merge another workspace's snapshot into this one. On a
    /// conflict the files are left with markers; the next snapshot
    /// after they are gone records the merge.
    Merge {
        #[arg(required_unless_present = "abort")]
        workspace: Option<String>,
        /// Drop a merge stopped on conflicts and put the worktree back
        /// at this workspace's snapshot.
        #[arg(long, conflicts_with = "workspace")]
        abort: bool,
    },
    /// Restore an earlier snapshot as a new snapshot (history is
    /// append-only; nothing is rewritten).
    Restore { snapshot: String },
    /// Push or pull the current workspace against a bare remote.
    Sync {
        #[command(subcommand)]
        cmd: SyncCmd,
    },
    /// Import a git repository: branches become workspaces, the
    /// checked-out branch becomes main. Needs git on PATH.
    ImportGit { repo: PathBuf },
    /// A bare store kept as a lossless mirror of a git repository
    /// (the `LosOS` Repos server side): every object exports back to
    /// the same SHA-1.
    Mirror {
        #[command(subcommand)]
        cmd: crate::mirror_cmd::MirrorCmd,
    },
    /// The server half of sync over HTTP, stdin to stdout, for a web
    /// server (`LosOS` Repos) to pipe requests through.
    Serve {
        #[command(subcommand)]
        cmd: crate::mirror_cmd::ServeCmd,
    },
    /// Export every workspace to a git repository (created bare if
    /// PATH does not exist): workspaces become branches.
    ExportGit { target: PathBuf },
    /// Named sync targets (mesh paths, `LosOS` Repos URLs).
    Remote {
        #[command(subcommand)]
        cmd: RemoteCmd,
    },
    /// Run the test/lint jobs relevant to the changed files.
    Check {
        /// Check every file, not only the latest snapshot's changes.
        #[arg(long)]
        all: bool,
        /// Ignore the green-result cache.
        #[arg(long)]
        force: bool,
    },
    /// The artifact cache: put/get/list/stats/prune, keyed content.
    Cache {
        #[command(subcommand)]
        cmd: CacheCmd,
    },
    /// Verify every stored object hashes to its name and every
    /// workspace head is fully reachable.
    Verify,
    /// Delete objects no workspace snapshot reaches.
    Gc,
    /// Watch this worktree for changes (opt-in), so a command on a cold
    /// disk stats only what changed. Runs until stopped.
    Watch {
        /// Start the watcher detached and return.
        #[arg(long)]
        background: bool,
        /// Stop the watcher that runs for this worktree.
        #[arg(long, conflicts_with = "background")]
        stop: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum CacheCmd {
    /// Hash files (or stdin) into a cache key.
    Key { files: Vec<PathBuf> },
    /// Store paths under NAME for KEY material.
    Put {
        name: String,
        #[arg(long)]
        key: String,
        paths: Vec<PathBuf>,
    },
    /// Restore an artifact into DEST (empty dir recommended).
    Get {
        name: String,
        #[arg(long)]
        key: Option<String>,
        /// Restore the most recently stored entry for NAME.
        #[arg(long)]
        latest: bool,
        dest: PathBuf,
    },
    /// List cached artifacts.
    List,
    /// Sizes: object store, check cache, cargo target cache.
    Stats,
    /// Drop check-cache entries and cargo target dirs older than N days.
    Prune {
        #[arg(long, default_value_t = 30)]
        max_age_days: u64,
    },
}

#[derive(Subcommand)]
pub(crate) enum WorkspaceCmd {
    /// List workspaces, snapshots, and worktree paths.
    List,
    /// Create a linked worktree at .workspaces/<name>/, starting
    /// from the current snapshot.
    New { name: String },
    /// Print a workspace's worktree path (for `cd "$(…)"`).
    Switch { name: String },
    /// Remove a linked workspace and its ref.
    Remove {
        name: String,
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum RemoteCmd {
    /// Add or replace a named target.
    Add { name: String, target: String },
    /// List named targets.
    List,
    /// Remove a named target.
    Remove { name: String },
}

#[derive(Subcommand)]
pub(crate) enum SyncCmd {
    Push {
        remote: String,
    },
    Pull {
        remote: String,
    },
    /// Export to git and push with git (e.g. to `LosOS` Repos, which
    /// is what Mesh CI runs on). Target may be a remote name.
    PushGit {
        remote: String,
    },
}
