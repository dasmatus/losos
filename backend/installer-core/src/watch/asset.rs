//! What the install's page server answers a path with: which file, its
//! content type, and the pages it has without one.

/// The static files of the browser progress page.
pub struct Asset;

impl Asset {
    /// The file a request path names, relative to the UI folder; none when
    /// the path tries to leave it.
    #[must_use]
    pub fn requested(path: &str) -> Option<&str> {
        if path.contains("..") || path.contains('\0') {
            return None;
        }
        let trimmed = path.trim_start_matches('/');
        Some(if trimmed.is_empty() {
            Self::index()
        } else {
            trimmed
        })
    }

    /// The progress page's own file, relative to the UI folder.
    #[must_use]
    pub fn index() -> &'static str {
        "install/index.html"
    }

    /// The content type of a file by its extension; none is not served.
    #[must_use]
    pub fn content_type(extension: &str) -> Option<&'static str> {
        Some(match extension.to_ascii_lowercase().as_str() {
            "js" | "mjs" => "text/javascript; charset=utf-8",
            "css" => "text/css; charset=utf-8",
            "html" => Self::html(),
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "woff2" => "font/woff2",
            "wasm" => "application/wasm",
            "json" => "application/json",
            "ico" => "image/x-icon",
            _ => return None,
        })
    }

    /// The content type of a page.
    #[must_use]
    pub fn html() -> &'static str {
        "text/html; charset=utf-8"
    }

    /// The page when there is no UI folder to serve one from.
    #[must_use]
    pub fn fallback() -> &'static str {
        "<!doctype html><meta charset=utf-8><title>LosOS install</title><h1>Installing LosOS</h1><p>This install is running. Reload this page when it finishes.</p>"
    }

    /// The body of a 404.
    #[must_use]
    pub fn not_found() -> &'static str {
        "not found"
    }
}

#[cfg(test)]
mod tests;
