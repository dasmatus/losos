//! The stats page: a folder of built files, read once and kept in memory.

use std::{collections::HashMap, ffi::OsStr, fs, io, path::Path};

use actix_web::{http::header, web::Bytes, HttpRequest, HttpResponse};

struct File {
    content_type: &'static str,
    plain: Bytes,
    gzip: Option<Bytes>,
}

/// The files under the folder, by path. Only these are ever served, so no
/// request path reaches the disk.
#[derive(Default)]
pub struct Page {
    files: HashMap<String, File>,
}

impl Page {
    /// Reads the folder, or serves no page when there is none.
    ///
    /// # Errors
    /// Returns an error when the folder or a file in it cannot be read.
    pub fn read(folder: Option<&str>) -> io::Result<Page> {
        let mut page = Page::default();
        if let Some(folder) = folder {
            page.read_folder(Path::new(folder), "")?;
        }
        Ok(page)
    }

    fn read_folder(&mut self, folder: &Path, prefix: &str) -> io::Result<()> {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            let served = format!("{prefix}{name}");
            if path.is_dir() {
                self.read_folder(&path, &format!("{served}/"))?;
            } else if path.extension() != Some(OsStr::new("gz")) {
                let packed = path.with_file_name(format!("{name}.gz"));
                let gzip = packed.is_file().then(|| fs::read(packed)).transpose()?;
                let file = File {
                    content_type: Self::content_type(&path),
                    plain: fs::read(&path)?.into(),
                    gzip: gzip.map(Bytes::from),
                };
                self.files.insert(served, file);
            }
        }
        Ok(())
    }

    fn content_type(path: &Path) -> &'static str {
        match path.extension().and_then(OsStr::to_str) {
            Some("html") => "text/html; charset=utf-8",
            Some("js") => "text/javascript; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("png") => "image/png",
            Some("woff2") => "font/woff2",
            _ => "text/plain; charset=utf-8",
        }
    }

    /// The file at `path`. Files under `assets/` carry their hash in the
    /// name, so a browser keeps them.
    pub(crate) fn answer(&self, request: &HttpRequest, path: &str) -> Option<HttpResponse> {
        let file = self.files.get(path)?;
        let keep = if path.starts_with("assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        let mut response = HttpResponse::Ok();
        response
            .content_type(file.content_type)
            .insert_header((header::CACHE_CONTROL, keep))
            .insert_header((header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
            .insert_header((header::VARY, "Accept-Encoding"))
            .insert_header((
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; \
                 font-src 'self'; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'",
            ));
        let body = match &file.gzip {
            Some(gzip) if Self::takes_gzip(request) => {
                response.insert_header((header::CONTENT_ENCODING, "gzip"));
                gzip
            }
            _ => &file.plain,
        };
        Some(response.body(body.clone()))
    }

    fn takes_gzip(request: &HttpRequest) -> bool {
        request
            .headers()
            .get(header::ACCEPT_ENCODING)
            .and_then(|accepted| accepted.to_str().ok())
            .is_some_and(|accepted| accepted.contains("gzip"))
    }
}
