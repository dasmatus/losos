//! The options of the page boxes are managed from.

/// `serve --manage-key-file FILE [--manage-ui DIR] [--manage-traefik-metrics URL]`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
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
}
