//! What schizo mode closes on the box.

/// The market's routes: everything bought or sold with the box's identity,
/// storage, compute, machines and model time alike.
pub struct MarketRoute;

impl MarketRoute {
    /// Whether `path` is one of them.
    #[must_use]
    pub fn covers(path: &str) -> bool {
        ["/api/market", "/api/vms"].iter().any(|prefix| {
            path.strip_prefix(prefix)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }
}
