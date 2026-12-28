//! Each person's profile: a picture, a banner, a colour, their pronouns and
//! a line about themselves.
//!
//! A profile belongs to the person on LosOS Login, not to one app. This
//! daemon keeps it once and every page that shows a person reads it from
//! here: the admin pages, and the box's own apps through `GET /api/profiles`
//! (`docs/profiles.md` is the contract). The name stays in the people file
//! (`crate::people`), which LosOS Login reads; nothing here is part of
//! signing in.
//!
//! Pictures are never stored as they arrived. Each one is decoded, turned
//! upright by its own orientation tag, cropped to its shape, scaled down and
//! written again as a fresh PNG or JPEG. That drops every tag the camera
//! wrote, the place the photo was taken among them, and anything else a
//! file carried after its image. It also means a page can show any of them
//! at a fixed size without reading the bytes first.
//!
//! The files live under `$LOSOS_PROFILES_DIR` (`/var/lib/losos/profiles`,
//! inside lososd's own state directory, persisted with `/var`): one
//! `profiles.json` and one file per picture, named by the sign-in name,
//! which `crate::people::validate_name` keeps to safe characters. The rules
//! are `losos_documents_core::profiles`; this decodes and keeps the files.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use losos_documents_core::profiles::{Crop, Document, Format};
use serde_json::Value;

use crate::people::{BadDetails, Refused};

pub use losos_documents_core::profiles::{
    Accent, Details, Kind, Limit, Page, PageChange, Part, Profile, Stored,
};

const DEFAULT_DIR: &str = "/var/lib/losos/profiles";
/// Most bytes in one upload, before it is decoded.
pub const MAX_UPLOAD_BYTES: usize = 8 * 1024 * 1024;
/// The longest side a picture may have before it is decoded. A phone's
/// photo is 4000 to 8000 pixels on its long side; the admin page scales
/// before it sends, so only a client of its own sends more.
const MAX_SOURCE_SIDE: u32 = 8192;
/// The decoder may allocate this much at most, so a small file that claims a
/// huge picture cannot take the box's memory.
const MAX_DECODE_BYTES: u64 = 192 * 1024 * 1024;
/// JPEG quality for photos; transparent pictures stay PNG.
const JPEG_QUALITY: u8 = 86;

/// A profile as every page shows it: never the email address, which the
/// person gave LosOS Login for themselves.
pub(crate) fn render(person: &crate::people::Listed, profile: &Profile) -> Value {
    let role = crate::roles::role_of(person.groups()).role().as_str();
    profile.render(person.name(), person.display_name(), role)
}

// ── Pictures ──────────────────────────────────────────────────────────────

/// Decode `bytes`, turn the picture upright, crop it to `kind`'s shape from
/// the middle, scale it down to `kind`'s size if it is larger, and encode it
/// again: JPEG when every pixel is opaque, PNG when any is not. Returns the
/// type and the new bytes; nothing of the upload but its pixels survives.
pub(crate) fn normalize(kind: Kind, bytes: &[u8]) -> anyhow::Result<(&'static str, Vec<u8>)> {
    use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

    if bytes.len() > MAX_UPLOAD_BYTES {
        anyhow::bail!(BadDetails::new(format!(
            "the picture is larger than {} MiB",
            MAX_UPLOAD_BYTES / (1024 * 1024)
        )));
    }
    let format = match Format::sniff(bytes) {
        Some(Format::Png) => ImageFormat::Png,
        Some(Format::Jpeg) => ImageFormat::Jpeg,
        Some(Format::Gif) => ImageFormat::Gif,
        Some(Format::Webp) => ImageFormat::WebP,
        None => anyhow::bail!(BadDetails::new(
            "the picture must be a PNG, JPEG, GIF or WebP".into()
        )),
    };
    let refuse = |e: image::ImageError| match e {
        image::ImageError::Limits(_) => BadDetails::new(format!(
            "the picture is larger than {MAX_SOURCE_SIDE} pixels on a side"
        )),
        _ => BadDetails::new("the picture could not be read".into()),
    };
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(refuse)?;
    let orientation = decoder.orientation().map_err(refuse)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(refuse)?;
    picture.apply_orientation(orientation);

    let picture = fit(&picture, kind.size());
    let opaque = !picture.color().has_alpha() || picture.to_rgba8().pixels().all(|p| p.0[3] == 255);
    let mut out = Vec::new();
    if opaque {
        let rgb = DynamicImage::ImageRgb8(picture.to_rgb8());
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
        rgb.write_with_encoder(encoder)?;
        Ok(("image/jpeg", out))
    } else {
        DynamicImage::ImageRgba8(picture.to_rgba8())
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)?;
        Ok(("image/png", out))
    }
}

/// The largest middle part of `picture` with the shape of `target`, scaled
/// down to `target` when it is larger ([`Crop`]).
fn fit(picture: &image::DynamicImage, target: (u32, u32)) -> image::DynamicImage {
    let crop = Crop::fit(picture.width(), picture.height(), target);
    let cropped = picture.crop_imm(crop.left(), crop.top(), crop.width(), crop.height());
    if crop.shrinks(target) {
        cropped.resize_exact(target.0, target.1, image::imageops::FilterType::Lanczos3)
    } else {
        cropped
    }
}

// ── The store ─────────────────────────────────────────────────────────────

/// Every profile on the box. One lock around every read-modify-write.
pub struct Profiles {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Profiles {
    pub fn new(dir: impl Into<PathBuf>) -> Profiles {
        Profiles {
            dir: dir.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn from_env() -> Profiles {
        Profiles::new(
            std::env::var_os("LOSOS_PROFILES_DIR")
                .map_or_else(|| PathBuf::from(DEFAULT_DIR), PathBuf::from),
        )
    }

    fn document(&self) -> PathBuf {
        self.dir.join("profiles.json")
    }

    /// A name from the people file is always one of these; anything else
    /// is refused before the store is touched.
    fn check_name(name: &str) -> anyhow::Result<()> {
        crate::people::validate_name(name)
            .map(|_| ())
            .map_err(|e| anyhow::anyhow!(e))
    }

    /// One file per version, named by the version alone: a new picture is
    /// written beside the old one, so the old URL never answers with the new
    /// bytes, and nothing a caller sends becomes part of a path.
    fn image_path(&self, kind: Kind, version: u64) -> PathBuf {
        self.dir.join(format!("{version}.{}", kind.as_str()))
    }

    fn remove_file(path: &Path) {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            // The document no longer names it, so it is never served; it
            // only takes room until someone looks.
            Err(e) => tracing::warn!(error = %e, path = %path.display(), "an old picture stayed"),
        }
    }

    fn read(&self) -> anyhow::Result<Document> {
        match std::fs::read(self.document()) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", self.document().display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Document::default()),
            Err(e) => Err(anyhow::anyhow!(
                "reading {}: {e}",
                self.document().display()
            )),
        }
    }

    fn write_file(&self, path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::create_dir_all(&self.dir)?;
        let tmp = path.with_extension("tmp");
        {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    fn write(&self, doc: &Document) -> anyhow::Result<()> {
        self.write_file(&self.document(), &serde_json::to_vec_pretty(doc)?)
    }

    /// `name`'s profile, or an empty one.
    /// # Errors
    /// When the profile exists but cannot be read.
    pub fn get(&self, name: &str) -> anyhow::Result<Profile> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.read()?.profile(name))
    }

    /// Every profile anyone has set, by name.
    pub(crate) fn all(&self) -> anyhow::Result<BTreeMap<String, Profile>> {
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.read()?.into_people())
    }

    /// Change the words and colour of `name`'s profile. `listed` says, under
    /// the store's lock, whether `name` is still on the box: a person taken
    /// off while the change was on its way gets no profile back.
    pub(crate) fn set_details(
        &self,
        name: &str,
        details: &Details,
        listed: impl FnOnce() -> anyhow::Result<bool>,
    ) -> anyhow::Result<Profile> {
        let details = details.checked().map_err(BadDetails::new)?;
        self.edit(name, listed, |doc| doc.change_details(name, details))
    }

    /// Change `name`'s page. `listed` is as in [`Profiles::set_details`].
    pub(crate) fn set_page(
        &self,
        name: &str,
        change: PageChange,
        listed: impl FnOnce() -> anyhow::Result<bool>,
    ) -> anyhow::Result<Profile> {
        let change = change.checked().map_err(BadDetails::new)?;
        self.edit(name, listed, |doc| doc.change_page(name, change))
    }

    /// One change under the lock, for someone who is still on the box.
    fn edit(
        &self,
        name: &str,
        listed: impl FnOnce() -> anyhow::Result<bool>,
        change: impl FnOnce(&mut Document) -> Profile,
    ) -> anyhow::Result<Profile> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        if !listed()? {
            return Err(Refused::Unknown(name.to_string()).into());
        }
        let mut doc = self.read()?;
        let saved = change(&mut doc);
        self.write(&doc)?;
        Ok(saved)
    }

    /// Take `part` of `name`'s profile down.
    pub(crate) fn take_down(&self, name: &str, part: Part) -> anyhow::Result<Profile> {
        if let Part::Image(kind) = part {
            return self.remove_image(name, kind);
        }
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let Some(left) = doc.clear_page(name) else {
            return Ok(Profile::default());
        };
        self.write(&doc)?;
        Ok(left)
    }

    /// Store a picture [`normalize`] made as `name`'s `kind`. `listed` is
    /// asked under the store's lock, as for [`Profiles::set_details`], so an
    /// upload that was still being decoded when its person was taken off
    /// leaves nothing behind.
    pub(crate) fn put_normalized(
        &self,
        name: &str,
        kind: Kind,
        (content_type, encoded): (&'static str, Vec<u8>),
        listed: impl FnOnce() -> anyhow::Result<bool>,
    ) -> anyhow::Result<Profile> {
        Profiles::check_name(name)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        if !listed()? {
            return Err(Refused::Unknown(name.to_string()).into());
        }
        let mut doc = self.read()?;
        let new = doc.replace(name, kind, content_type);
        // The new file first, then the document that names it, then the old
        // file: a crash anywhere leaves a file nothing names, never a name
        // with no file or the old URL on the new bytes.
        let path = self.image_path(kind, new.version());
        self.write_file(&path, &encoded)?;
        if let Err(e) = self.write(&doc) {
            Self::remove_file(&path);
            return Err(e);
        }
        if let Some(old) = new.old() {
            Self::remove_file(&self.image_path(kind, old));
        }
        Ok(new.profile().clone())
    }

    /// Take `name`'s picture of `kind` away. Doing it twice is not an error.
    pub(crate) fn remove_image(&self, name: &str, kind: Kind) -> anyhow::Result<Profile> {
        Profiles::check_name(name)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.remove_locked(name, kind)
    }

    fn remove_locked(&self, name: &str, kind: Kind) -> anyhow::Result<Profile> {
        let mut doc = self.read()?;
        let taken = doc.take(name, kind);
        if let Some(old) = taken.old() {
            self.write(&doc)?;
            Self::remove_file(&self.image_path(kind, old));
        }
        Ok(taken.profile().clone())
    }

    /// The bytes and type of `name`'s picture of `kind` at `version`, if that
    /// is the one they have: an older or a made-up `?v=` is not found, so
    /// nothing is cached for good under a URL that names other bytes.
    /// # Errors
    /// When the picture exists but cannot be read.
    pub fn read_image(
        &self,
        name: &str,
        kind: Kind,
        version: u64,
    ) -> anyhow::Result<Option<(String, Vec<u8>)>> {
        Profiles::check_name(name)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let doc = self.read()?;
        let Some(stored) = doc.stored(name, kind, version) else {
            return Ok(None);
        };
        match std::fs::read(self.image_path(kind, stored.version())) {
            Ok(bytes) => Ok(Some((stored.content_type().clone(), bytes))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Forget everything about `name`, for a person taken off the box.
    /// Call it after the person is gone from the people file: it waits for
    /// a change already under way, and every later one is refused.
    pub(crate) fn forget(&self, name: &str) -> anyhow::Result<()> {
        Profiles::check_name(name)?;
        let _g = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        for kind in [Kind::Picture, Kind::Banner] {
            self.remove_locked(name, kind)?;
        }
        let mut doc = self.read()?;
        if doc.forget(name) {
            self.write(&doc)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod put_image;
#[cfg(test)]
mod tests;
