//! LosOS Repos: the box's own Git server, the `losos-repos` binary.
//!
//! Git over HTTPS (the box has no SSH), access tokens per computer, a private
//! repository for the box's own configuration, and a web page per
//! repository. The pages are the admin UI's `/repos/` page
//! (`admin-ui/app/src/repos/`); this server answers the Git protocol and the
//! JSON API behind them.
//!
//! The layout on disk is stable, so `losos-search`'s `git grep` and the
//! backup read it the same way: one bare repository per project at
//! `<state>/repositories/<owner>/<name>.git`, both names lower case. What
//! git does not keep (accounts, tokens, who may see what) is one file,
//! `<state>/git.db`.
//!
//! Git itself moves the data. `git upload-pack` and `git receive-pack` with
//! `--stateless-rpc` speak the protocol, and [`transport`] only pipes them to
//! HTTP. There is no Rust implementation of the server side of the protocol
//! to use instead.
//!
//! Three listeners, three kinds of caller ([`server`]):
//!
//!   * `http.sock`, a Unix socket only nginx (and root) can open. nginx asks
//!     LosOS Login who is calling and names the person in
//!     `X-Losos-Cloud-User`, so that header is believed here and nowhere else.
//!   * `127.0.0.1:<port>`, for lososd's pushes of the configuration
//!     repository and anything else on the box with a token. Tokens only.
//!   * `internal.sock`, for the cloud's board service (issues on boards).
//!
//! Who may do what is in [`auth`], the database in [`db`], and every call to
//! `git` in [`gitcmd`]. The rules they follow are the crate
//! `losos-forge-core`, which does no I/O.

pub mod api;
pub mod auth;
mod chat_room;
pub mod code;
mod commits;
pub mod db;
pub mod events;
pub mod fail;
pub mod gitcmd;
mod graph;
mod importing;
pub mod internal;
pub mod matrix;
mod outside;
#[cfg(test)]
mod path_tests;
mod pictures;
pub mod pulls;
pub mod reviewer;
pub mod seed;
pub mod server;
mod sources;
pub mod statuses;
mod store;
#[cfg(test)]
mod test_box;
pub mod tracker;
pub mod transport;
pub mod wiki;
pub mod worktrees;

pub use outside::{Outside, Programs};
use std::path::{Path, PathBuf};

/// How one `losos-repos` process is set up, from its command line.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct Config {
    /// `/var/lib/losos-repos`: the database, the repositories, the admin token.
    state_dir: PathBuf,
    /// The `git` binary.
    git: PathBuf,
    /// The `speedrun` binary. With it every repository's history lives in
    /// a speedrun store and the `.git` is its export ([`store`]).
    speedrun: Option<PathBuf>,
    /// The folder every git the server runs takes its hooks from: the one
    /// that keeps the speedrun stores in step (`modules/repos/speedrun-hook.nix`).
    hooks: Option<PathBuf>,
    /// Nobody sees anything without signing in, public repositories included.
    require_sign_in: bool,
    /// What a new repository is when its maker does not say.
    default_private: bool,
    /// A push to a repository that does not exist yet, in the pusher's own
    /// namespace, makes it.
    push_create: bool,
    /// Where the pages are, below the box's address: `/repos/`.
    base_path: String,
    /// How people from other boxes are vouched for.
    matrix: matrix::MatrixConfig,
    /// What reads other sites for this server.
    outside: Outside,
}

impl Config {
    pub(crate) fn repositories(&self) -> PathBuf {
        self.state_dir.join("repositories")
    }

    pub(crate) fn database(&self) -> PathBuf {
        self.state_dir.join("git.db")
    }

    /// The files sent with issues, each named by its id.
    pub(crate) fn issue_files(&self) -> PathBuf {
        self.state_dir.join("issue-files")
    }

    /// The folders the server writes to, made before it answers anyone.
    pub(crate) fn make_folders(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(self.repositories())?;
        std::fs::create_dir_all(self.issue_files())
    }

    /// The token that makes a caller the site administrator, written on the
    /// first start (`server::ensure_admin_token`). lososd reads it.
    pub(crate) fn admin_token_file(&self) -> PathBuf {
        self.state_dir.join("admin-token")
    }

    /// Where one repository is on disk. Both names must have passed the
    /// checks of [`losos_forge_core::Names`]: that keeps the path in the tree.
    pub(crate) fn repo_path(&self, owner: &str, name: &str) -> PathBuf {
        repo_path(&self.repositories(), owner, name)
    }

    /// Where a repository's wiki is: `<name>.wiki.git` beside it.
    pub(crate) fn wiki_path(&self, owner: &str, name: &str) -> PathBuf {
        repo_path(&self.repositories(), owner, &format!("{name}.wiki"))
    }
}

/// `<root>/<owner>/<name>.git`, lower case.
pub(crate) fn repo_path(root: &Path, owner: &str, name: &str) -> PathBuf {
    root.join(owner.to_lowercase())
        .join(format!("{}.git", name.to_lowercase()))
}

/// The current time, RFC 3339 to the second, as every record keeps it.
#[must_use]
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
