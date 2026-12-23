//! The box a window is at.

/// The box's address and the certificate it is held to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) url: String,
    pub(crate) pin: Option<String>,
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
mod tests {
    use super::*;

    #[test]
    fn a_box_has_its_own_pages_alone() {
        let own = Place {
            url: "https://a.local:8443".into(),
            pin: None,
        };
        let page = |url: &str| url.parse::<tauri::Url>().unwrap();
        let here = page("https://a.local:8443/cloud/");
        assert!(own.has(&here));
        for url in [
            "https://b.local:8443/",
            "https://a.local/",
            "http://a.local:8443/",
        ] {
            let other = page(url);
            assert!(!own.has(&other), "{url}");
            assert!(!own.has_all([here.clone(), other].into_iter()), "{url}");
        }
        assert!(own.has_all([here].into_iter()));
        assert!(!own.has_all(std::iter::empty()));
    }
}
