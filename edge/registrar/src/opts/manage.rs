//! The options of the page boxes are managed from.

/// `serve --manage-key-file FILE [--manage-ui DIR] [--manage-traefik-metrics URL]
/// [--netboot-marker FILE [--netboot-discover ADDR:PORT]]`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with)]
pub struct ManageOpts {
    /// The key the page signs in with: 64 hex characters, 0600, made on the
    /// first start if missing and shown on the gateway's console.
    key_file: String,
    /// The built admin UI, whose `manage/index.html` is the page. `None`
    /// serves only the JSON routes.
    ui_dir: Option<String>,
    /// Traefik's Prometheus endpoint (`losos.edgeGateway.traefikMetricsPort`), read
    /// every minute for the Statistics page (`crate::stats`). `None` leaves
    /// the page empty.
    traefik_metrics: Option<String>,
    /// A file that is there while this edge installs PCs over the network; the
    /// PXE responder runs as long (`modules/edge-netboot.nix`). `None` installs
    /// none.
    netboot_marker: Option<String>,
    /// Where the edge asks for boxes that offer an image: every private network
    /// it is on when not given.
    netboot_discover: Option<String>,
}

impl ManageOpts {
    /// The JSON routes alone, for the key in `key_file`.
    #[must_use]
    pub fn keyed(key_file: String) -> Self {
        Self {
            key_file,
            ui_dir: None,
            traefik_metrics: None,
            netboot_marker: None,
            netboot_discover: None,
        }
    }
}
