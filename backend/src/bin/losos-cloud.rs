//! `losos-cloud` — LosOS Cloud, the owner's files and the people's.
//!
//! `serve` is the systemd unit (`modules/cloud.nix`); `scan` brings the
//! table in line with files changed on disk; `photos` reads the pictures'
//! tags and faces; `import` moves a Nextcloud
//! data folder's files in. The rules are in [`losos_ctl::cloud`].

use clap::{Parser, Subcommand};
use losos_ctl::cloud::{self, Cloud, Config};
use std::path::PathBuf;

#[path = "losos-cloud/import.rs"]
mod import;
#[path = "losos-cloud/serve.rs"]
mod serve;

#[derive(Parser)]
#[command(
    version,
    about = "LosOS Cloud: files, WebDAV and the Nextcloud app protocol"
)]
struct Cli {
    /// Where the files and the database are.
    #[arg(long, default_value = "/var/lib/losos-cloud")]
    root: PathBuf,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Serve on a Unix socket (the box) or a TCP address (development).
    Serve(serve::ServeArgs),
    /// Read one calendar address for LosOS Cloud: a JSON request line on
    /// stdin, the answer's header line and body on stdout. The box runs it
    /// once per connection on `/run/losos-webcal/fetch.sock`, with network
    /// that the cloud itself does not have.
    WebcalFetch {
        #[arg(long, default_value = "curl")]
        curl: String,
    },
    /// Bring the table in line with the files on disk, for one person or all.
    Scan {
        #[arg(long)]
        owner: Option<String>,
    },
    /// Read the tags of every new or changed picture and, with `--models`,
    /// find the faces in it and group them into people. The box runs it on a
    /// timer at the lowest priority; without `--models` every face and
    /// person is deleted.
    Photos {
        #[arg(long)]
        owner: Option<String>,
        /// Where `yunet.onnx` and `sface.onnx` are.
        #[arg(long)]
        models: Option<PathBuf>,
    },
    /// Make an app password for a person, printed once. For the box's own
    /// tools and for tests; people get theirs through Login Flow v2.
    AppPassword {
        #[arg(long)]
        login: String,
        #[arg(long, default_value = "losos-cloud")]
        name: String,
    },
    /// Move everything out of a Nextcloud: with `--dump`, first its
    /// calendars, contacts, boards and trash bin from a dump of its database
    /// (`modules/cloud.nix` makes it), then every person's files out of its
    /// data folder (`<from>/<login>/files/`). Files already in the cloud
    /// keep their place; a name taken gets the Nextcloud copy beside it.
    Import(import::ImportArgs),
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    let cli = Cli::parse();
    match cli.command {
        Cmd::Serve(args) => args.run(&cli.root),
        Cmd::WebcalFetch { curl } => {
            cloud::webcal::serve_one(&curl, std::io::stdin().lock(), std::io::stdout().lock())?;
            Ok(())
        }
        Cmd::Scan { owner } => {
            let cloud = Cloud::open(&cli.root, Config::default())?;
            let owners = match owner {
                Some(o) => vec![o],
                None => cloud.store.owners()?,
            };
            for o in owners {
                cloud.store.ensure_home(&o)?;
                let n = cloud.store.scan(&o)?;
                println!("{o}: {n} changes");
            }
            Ok(())
        }
        Cmd::Photos { owner, models } => {
            // Idle priority: waiting on the server is fine, failing is not.
            let store =
                cloud::store::Store::open_waiting(&cli.root, std::time::Duration::from_secs(300))?;
            cloud::photos::init(&store)?;
            let owners = match owner {
                Some(o) => vec![o],
                None => store.owners()?,
            };
            let faces = match &models {
                Some(dir) => cloud::photos::index::Faces::In(dir),
                None => cloud::photos::index::Faces::Off,
            };
            let r = cloud::photos::index::run(&store, faces, &owners)?;
            println!(
                "{} photos read, {} faces, {} would not open, {} people",
                r.photos, r.faces, r.broken, r.people
            );
            Ok(())
        }
        Cmd::AppPassword { login, name } => {
            let cloud = Cloud::open(&cli.root, Config::default())?;
            cloud.store.ensure_home(&login)?;
            let (_, pw) = cloud.auth.new_app_password(&cloud.store, &login, &name)?;
            println!("{pw}");
            Ok(())
        }
        Cmd::Import(args) => args.run(&cli.root),
    }
}
