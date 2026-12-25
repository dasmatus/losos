//! `losos-cloud serve`: the systemd unit's process.

use losos_ctl::cloud::{self, server, Cloud, Config};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(clap::Args)]
pub(crate) struct ServeArgs {
    #[arg(long, conflicts_with = "listen")]
    socket: Option<PathBuf>,
    #[arg(long)]
    listen: Option<String>,
    /// Believe X-Losos-Cloud-User on a TCP listener too. Never on a
    /// port anyone but a proxy can reach.
    #[arg(long)]
    trust_header: bool,
    #[arg(long, default_value_t = 4)]
    workers: usize,
    #[arg(long, default_value = "LosOS Cloud")]
    product: String,
    #[arg(long, default_value_t = 30)]
    trash_days: i64,
    /// Let people publish folders of notes as knowledge bases. On when
    /// the box shares and has joined a mesh.
    #[arg(long)]
    knowledge_bases: bool,
    #[command(flatten)]
    link: MeshArgs,
    /// Watch the files on disk and bring changes made behind the
    /// service's back into the table as they happen (the Windows share).
    #[arg(long)]
    watch: bool,
    /// The fetcher that reads subscribed calendars (`webcal-fetch`
    /// behind a socket). Without it this process runs curl itself,
    /// which on the box has no network.
    #[arg(long)]
    webcal_socket: Option<PathBuf>,
    /// The socket of the PDF maker (`modules/office-pdf.nix`).
    /// Without it LosOS Office offers no PDF.
    #[arg(long)]
    pdf_socket: Option<PathBuf>,
}

/// How this box reaches the others of the mesh.
#[derive(clap::Args)]
struct MeshArgs {
    /// The name other boxes reach this one by
    /// (`<name>/mesh/v1/link`), and the part after the @ in people's
    /// addresses here.
    #[arg(long, default_value = "localhost")]
    box_name: String,
    /// Share with people on other boxes and edit together across them.
    /// Without it people on this box still edit text together.
    #[arg(long)]
    mesh: bool,
    /// Accept other boxes' certificates nothing vouches for. Who a box
    /// is rests on its key either way; see `cloud::mesh::dial`.
    #[arg(long)]
    mesh_self_signed: bool,
    /// Dial a box at this address instead of `wss://<name>/mesh/v1/link`,
    /// as `<name>=<url>`. For a developer's machine.
    #[arg(long, value_name = "NAME=URL")]
    mesh_peer: Vec<String>,
}

impl MeshArgs {
    fn options(self, root: &Path) -> cloud::mesh::Options {
        cloud::mesh::Options::build()
            .name(self.box_name)
            // A dot first: no login starts with one, so no home can take the name.
            .dir(root.join(".mesh"))
            .dialer(cloud::mesh::dial::Dialer::new(
                self.mesh_self_signed,
                self.mesh_peer
                    .iter()
                    .filter_map(|peer| peer.split_once('='))
                    .map(|(name, url)| (name.to_string(), url.to_string()))
                    .collect(),
            ))
            .networked(self.mesh)
            .done()
    }
}

impl ServeArgs {
    /// Open the store, start the watcher, the calendar refresher and the
    /// mesh, then serve until the process is stopped.
    pub(crate) fn run(self, root: &Path) -> anyhow::Result<()> {
        let cloud = Arc::new(Cloud::open(
            root,
            Config::build()
                .product(self.product)
                .trash_days(self.trash_days)
                .knowledge_bases(self.knowledge_bases)
                .webcal_socket(self.webcal_socket)
                .pdf_socket(self.pdf_socket)
                .done(),
        )?);
        if self.watch {
            cloud::watch::spawn(cloud.clone())?;
        }
        // Subscribed calendars, each read again when its interval is up.
        {
            let cloud = cloud.clone();
            std::thread::Builder::new()
                .name("webcal".into())
                .spawn(move || loop {
                    cloud::calendar::refresh_due(&cloud);
                    std::thread::sleep(std::time::Duration::from_secs(60));
                })?;
        }
        let listen = match (self.socket, self.listen) {
            (Some(socket), _) => server::Listen::Unix(socket),
            (None, Some(address)) => server::Listen::Tcp(address),
            (None, None) => server::Listen::Unix("/run/losos-cloud/http.sock".into()),
        };
        let options = self.link.options(root);
        let (trust_header, workers) = (self.trust_header, self.workers);
        actix_web::rt::System::new().block_on(async move {
            cloud::mesh::start(&cloud, options)?;
            server::serve(
                cloud,
                server::Options::build()
                    .listen(listen)
                    .trust_header(trust_header)
                    .workers(workers)
                    .done(),
            )
            .await
        })?;
        Ok(())
    }
}
