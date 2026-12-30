//! `losos-repos` — LosOS Repos, the box's own Git server.
//!
//! `serve`, run by `losos-repos.service`, `import-boards`, run once by
//! `losos-repos-boards-import.service` to take LosOS Cloud's boards into the
//! issue tracker, and `review-diff`, which reviews a diff the way the
//! reviewer reviews a pull request and prints the review.
//! Everything it does is described in [`losos_ctl::forge`].

use clap::{Parser, Subcommand};
use losos_ctl::forge::{db::Store, server, tracker, Config, Outside, Programs};
use std::path::PathBuf;

#[path = "losos-repos/review_diff.rs"]
mod review_diff;

#[derive(Parser)]
#[command(version, about = "LosOS Repos: the box's own Git server")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Serve git's smart HTTP protocol and the JSON API.
    Serve {
        /// The database, the repositories and the admin token.
        #[arg(long, default_value = "/var/lib/losos-repos")]
        state_dir: PathBuf,
        /// The Unix socket nginx proxies to; the person header is believed
        /// on it and nowhere else.
        #[arg(long)]
        socket: Option<PathBuf>,
        /// A TCP address for callers with a token, such as 127.0.0.1:3000.
        #[arg(long)]
        listen: Option<String>,
        /// The git binary.
        #[arg(long, default_value = "git")]
        git: PathBuf,
        /// The speedrun binary: keep every repository in a speedrun store
        /// and serve git from its export.
        #[arg(long, requires = "hooks")]
        speedrun: Option<PathBuf>,
        /// The folder of git hooks that keeps the stores in step with the
        /// server's own writes. `--speedrun` needs it: without the hook a merge
        /// on the web would not reach the store.
        #[arg(long)]
        hooks: Option<PathBuf>,
        /// Nobody sees anything, public repositories included, without
        /// signing in.
        #[arg(long)]
        require_sign_in: bool,
        /// New repositories are public unless their maker says otherwise.
        #[arg(long)]
        public_by_default: bool,
        /// A push to a repository that does not exist yet makes it, in the
        /// pusher's own namespace.
        #[arg(long)]
        push_create: bool,
        /// Where the pages are below the box's address.
        #[arg(long, default_value = "/repos/")]
        base_path: String,
        /// The Unix socket for services on the box (Mesh CI): a commit's
        /// files, and checks on commits. Its directory is the gate.
        #[arg(long)]
        internal_socket: Option<PathBuf>,
        /// Tell this socket about pushes and pull requests (Mesh CI's).
        #[arg(long)]
        events_socket: Vec<PathBuf>,
        /// Take other boxes' self-signed certificates when asking their
        /// chat servers who someone is, keeping each one's key.
        #[arg(long)]
        matrix_self_signed: bool,
        /// Reach a chat server at a fixed address, `name=url` (tests).
        #[arg(long, hide = true)]
        matrix_server_url: Vec<String>,
        /// This box's own chat server name, which nobody signs in through.
        #[arg(long)]
        matrix_server_name: Option<String>,
    },
    /// Answer one question about another site, asked on stdin.
    /// `losos-repos-outside@.service` runs it once per connection, with the
    /// network the server itself does not have and none of its files.
    ReadOutside {
        #[arg(long, default_value = "curl")]
        curl: String,
        #[arg(long, default_value = "git")]
        git: String,
    },
    /// Take LosOS Cloud's boards into the issue tracker from a copy of the
    /// cloud's database, and write `<report>`.
    ImportBoards {
        #[arg(long, default_value = "/var/lib/losos-repos")]
        state_dir: PathBuf,
        /// A copy of `/var/lib/losos-cloud/cloud.db`.
        #[arg(long)]
        from: PathBuf,
        /// Where to write what came over, as JSON.
        #[arg(long)]
        report: PathBuf,
    },
    /// Review the `git diff` on stdin with the box's code model, as LosOS
    /// Reviewer would review a pull request, and print the review. The
    /// model is the one in `LOSOS_REVIEWER_URL` and `LOSOS_REVIEWER_MODEL`.
    ReviewDiff {
        /// The pull request's title.
        #[arg(long, default_value = "")]
        title: String,
        /// Also print every question and answer, as JSON lines, here.
        #[arg(long)]
        record: Option<PathBuf>,
    },
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    match Cli::parse().command {
        Cmd::ImportBoards {
            state_dir,
            from,
            report,
        } => {
            let store = Store::open(&state_dir.join("git.db"))?;
            tracker::adopt::adopt_repo_issues(&store)?;
            let done = tracker::boards::import(&store, &from)?;
            let text = serde_json::to_string_pretty(&serde_json::json!({
                "complete": true,
                "when": losos_ctl::forge::now(),
                "report": done,
            }))?;
            std::fs::write(&report, text + "\n")?;
            println!(
                "boards: {}, cards: {}, linked: {}, comments: {}, projects: {}",
                done.boards(),
                done.cards(),
                done.linked(),
                done.comments(),
                done.projects().join(" ")
            );
            Ok(())
        }
        Cmd::ReadOutside { curl, git } => {
            let programs = Programs::new(curl, git);
            Ok(programs.serve_one(std::io::stdin().lock(), std::io::stdout().lock())?)
        }
        Cmd::ReviewDiff { title, record } => review_diff::Recording::review(&title, record),
        Cmd::Serve {
            state_dir,
            socket,
            listen,
            git,
            speedrun,
            hooks,
            require_sign_in,
            public_by_default,
            push_create,
            base_path,
            internal_socket,
            events_socket,
            matrix_self_signed,
            matrix_server_url,
            matrix_server_name,
        } => {
            for path in events_socket {
                losos_ctl::forge::events::deliver_to(path);
            }
            server::run(
                Config::build()
                    .state_dir(state_dir)
                    .git(git)
                    .speedrun(speedrun)
                    .hooks(hooks)
                    .require_sign_in(require_sign_in)
                    .default_private(!public_by_default)
                    .push_create(push_create)
                    .base_path(base_path)
                    .matrix(
                        losos_ctl::forge::matrix::MatrixConfig::build()
                            .self_signed(matrix_self_signed)
                            .urls(
                                matrix_server_url
                                    .iter()
                                    .filter_map(|s| s.split_once('='))
                                    .map(|(n, u)| (n.to_string(), u.to_string()))
                                    .collect(),
                            )
                            .own(matrix_server_name)
                            .done(),
                    )
                    .outside(Outside::from_env())
                    .done(),
                server::Listen::build()
                    .socket(socket)
                    .tcp(listen)
                    .internal(internal_socket)
                    .done(),
            )
        }
    }
}
