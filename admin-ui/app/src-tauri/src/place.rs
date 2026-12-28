//! The box a window is at.

/// The box's address and the certificate it is held to.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(pin), new)]
pub(crate) struct Place {
    url: String,
    pin: Option<String>,
}

impl Place {
    /// Whether `page` is one of this box.
    pub(crate) fn has(&self, page: &tauri::Url) -> bool {
        let own = self.url.parse::<tauri::Url>();
        own.is_ok_and(|own| own.origin() == page.origin())
    }

    /// Whether there are `pages` and all of them are of this box.
    pub(crate) fn has_all(&self, pages: impl Iterator<Item = tauri::Url>) -> bool {
        pages
            .map(|page| self.has(&page))
            .reduce(|all, one| all && one)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
