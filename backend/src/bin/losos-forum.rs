//! LosOS Forum and the blogs: one service on a Unix socket for nginx.
//!
//!   losos-forum serve --root /var/lib/losos-forum --socket /run/losos-forum/http.sock
//!
//! Writing and federation follow the gate (`losos-gate`) on each request.
#![forbid(unsafe_code)]

use actix_web::{web, App, HttpServer};
use anyhow::Result;
use clap::{Parser, Subcommand};
use losos_ctl::forum::activitypub::Curl;
use losos_ctl::forum::server::{self, Forum};
use losos_ctl::forum::store::Store;
use losos_ctl::forum::Gate;
use losos_ctl::logs::lososd::Lososd;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Parser)]
#[command(version, about = "LosOS Forum and the blogs")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Serve the Forum, the blogs and their API on a Unix socket.
    Serve {
        /// Where `forum.sqlite` lives.
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        socket: PathBuf,
        /// The built admin UI, for its stylesheet and translations.
        #[arg(long)]
        ui_dir: Option<PathBuf>,
        /// lososd's loopback API, for the sidebar of signed-in people.
        #[arg(long)]
        lososd: Option<SocketAddr>,
        /// The name an edge routes to this box.
        #[arg(long)]
        tunnel_name: Option<String>,
        /// The owner's own domains, the JSON list lososd keeps.
        #[arg(long)]
        public_names: Option<PathBuf>,
        /// The sidebar shows Office.
        #[arg(long)]
        office: bool,
        /// Deliver to private addresses too (the VM tests' own network).
        #[arg(long)]
        allow_private_net: bool,
        /// Where lososd writes the edge path; the VM tests point it elsewhere.
        #[arg(long, default_value = losos_gate::RunFile::Dir.path())]
        run_dir: PathBuf,
    },
}

fn main() -> Result<()> {
    losos_trace::Stderr::init("info");
    match Cli::parse().command {
        Commands::Serve {
            root,
            socket,
            ui_dir,
            lososd,
            tunnel_name,
            public_names,
            office,
            allow_private_net,
            run_dir,
        } => {
            fs::create_dir_all(&root)?;
            let store = Store::open(&root.join("forum.sqlite")).map_err(anyhow::Error::msg)?;
            let forum = web::Data::new(
                Forum::build()
                    .store(store)
                    .ui_dir(ui_dir)
                    .gate(Box::new(move || GateFiles::gate_now(&run_dir)))
                    .tunnel_name(tunnel_name.filter(|n| !n.is_empty()))
                    .public_names(public_names)
                    .net(Box::new(Curl::new(
                        allow_private_net,
                        Duration::from_secs(20),
                    )))
                    // A rebuild or a busy two-core box can keep lososd a few
                    // seconds; the page waits for the sidebar rather than
                    // drawing one without the person's apps.
                    .lososd(
                        lososd.map(|addr| Lososd::new(addr).with_timeout(Duration::from_secs(10))),
                    )
                    .office(office)
                    .graph(server::Graph::schema()?)
                    .done(),
            );
            let worker = forum.clone();
            std::thread::Builder::new()
                .name("deliveries".into())
                .spawn(move || loop {
                    match server::Deliverer::deliver(&worker) {
                        Ok(n) if n > 0 => tracing::info!(sent = n, "deliveries tried"),
                        Ok(_) => {}
                        Err(e) => tracing::warn!(error = %e, "deliveries failed"),
                    }
                    std::thread::sleep(Duration::from_secs(15));
                })?;
            let _ = fs::remove_file(&socket);
            actix_web::rt::System::new().block_on(async move {
                let server = HttpServer::new(move || {
                    App::new()
                        .app_data(forum.clone())
                        .app_data(web::FormConfig::default().limit(1 << 20))
                        .app_data(web::JsonConfig::default().limit(1 << 20))
                        .app_data(web::PayloadConfig::new(1 << 20))
                        .configure(server::Routes::routes)
                })
                .workers(2)
                .bind_uds(&socket)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&socket, fs::Permissions::from_mode(0o660))?;
                }
                server.run().await?;
                Ok(())
            })
        }
    }
}

/// The two files lososd keeps about the edge path.
struct GateFiles;

impl GateFiles {
    /// The gate as it stands now, from the two files lososd keeps.
    fn gate_now(run_dir: &Path) -> Gate {
        let path_env = fs::read_to_string(
            run_dir.join(GateFiles::file_name(losos_gate::RunFile::EdgePath.path())),
        )
        .ok();
        let none = run_dir
            .join(GateFiles::file_name(losos_gate::RunFile::NoEdge.path()))
            .exists();
        let g = losos_gate::Gate::decide(path_env.as_deref(), none);
        if g.open() {
            Gate::opened()
        } else {
            Gate::closed(g.reason().map_or("unknownTier", |r| r.as_str()))
        }
    }

    fn file_name(path: &str) -> &str {
        path.rsplit('/').next().unwrap_or(path)
    }
}
