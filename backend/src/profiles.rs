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
    let role = crate::roles::role_of(&person.groups).role.as_str();
    profile.render(&person.name, &person.display_name, role)
}

// ── Pictures ──────────────────────────────────────────────────────────────

/// Decode `bytes`, turn the picture upright, crop it to `kind`'s shape from
/// the middle, scale it down to `kind`'s size if it is larger, and encode it
/// again: JPEG when every pixel is opaque, PNG when any is not. Returns the
/// type and the new bytes; nothing of the upload but its pixels survives.
pub(crate) fn normalize(kind: Kind, bytes: &[u8]) -> anyhow::Result<(&'static str, Vec<u8>)> {
    use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

    if bytes.len() > MAX_UPLOAD_BYTES {
        anyhow::bail!(BadDetails(format!(
            "the picture is larger than {} MiB",
            MAX_UPLOAD_BYTES / (1024 * 1024)
        )));
    }
    let format = match Format::sniff(bytes) {
        Some(Format::Png) => ImageFormat::Png,
        Some(Format::Jpeg) => ImageFormat::Jpeg,
        Some(Format::Gif) => ImageFormat::Gif,
        Some(Format::Webp) => ImageFormat::WebP,
        None => anyhow::bail!(BadDetails(
            "the picture must be a PNG, JPEG, GIF or WebP".into()
        )),
    };
    let refuse = |e: image::ImageError| match e {
        image::ImageError::Limits(_) => BadDetails(format!(
            "the picture is larger than {MAX_SOURCE_SIDE} pixels on a side"
        )),
        _ => BadDetails("the picture could not be read".into()),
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
    let cropped = picture.crop_imm(crop.left, crop.top, crop.width, crop.height);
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
        let details = details.checked().map_err(BadDetails)?;
        self.edit(name, listed, |doc| doc.change_details(name, details))
    }

    /// Change `name`'s page. `listed` is as in [`Profiles::set_details`].
    pub(crate) fn set_page(
        &self,
        name: &str,
        change: PageChange,
        listed: impl FnOnce() -> anyhow::Result<bool>,
    ) -> anyhow::Result<Profile> {
        let change = change.checked().map_err(BadDetails)?;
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

    /// Store a new picture of `kind` for `name`, made from `bytes` by
    /// [`normalize`].
    #[cfg(test)]
    pub(crate) fn put_image(
        &self,
        name: &str,
        kind: Kind,
        bytes: &[u8],
    ) -> anyhow::Result<Profile> {
        Profiles::check_name(name)?;
        let picture = normalize(kind, bytes)?;
        self.put_normalized(name, kind, picture, || Ok(true))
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
        let path = self.image_path(kind, new.version);
        self.write_file(&path, &encoded)?;
        if let Err(e) = self.write(&doc) {
            Self::remove_file(&path);
            return Err(e);
        }
        if let Some(old) = new.old {
            Self::remove_file(&self.image_path(kind, old));
        }
        Ok(new.profile)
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
        if let Some(old) = taken.old {
            self.write(&doc)?;
            Self::remove_file(&self.image_path(kind, old));
        }
        Ok(taken.profile)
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
        match std::fs::read(self.image_path(kind, stored.version)) {
            Ok(bytes) => Ok(Some((stored.content_type.clone(), bytes))),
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
mod tests {
    use super::*;
    use image::{DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
    use serde_json::json;
    #[cfg(test)]
    mod page;
    #[cfg(test)]
    mod removal;

    fn store() -> (assert_fs::TempDir, Profiles) {
        let dir = assert_fs::TempDir::new().unwrap();
        let profiles = Profiles::new(dir.path().join("profiles"));
        (dir, profiles)
    }

    fn listed(name: &str, display: &str) -> crate::people::Listed {
        crate::people::Listed {
            name: name.into(),
            display_name: display.into(),
            email: format!("{name}@example.org"),
            groups: vec![],
            disabled: false,
        }
    }

    fn encode(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut out = Vec::new();
        picture
            .write_to(&mut Cursor::new(&mut out), format)
            .unwrap();
        out
    }

    /// A photo the way a phone writes one: a JPEG with an APP1 Exif block
    /// carrying a GPS position, stored on its side with an orientation tag
    /// that says to turn it.
    fn phone_photo(width: u32, height: u32, orientation: u16) -> Vec<u8> {
        // Left half red, right half blue, so a turn shows.
        let img = RgbImage::from_fn(width, height, |x, _| {
            if x < width / 2 {
                Rgb([200, 30, 30])
            } else {
                Rgb([30, 30, 200])
            }
        });
        let jpeg = encode(&DynamicImage::ImageRgb8(img), ImageFormat::Jpeg);
        // Exif: "Exif\0\0", a little-endian TIFF header, one IFD with the
        // orientation and a GPS IFD pointer, then the GPS IFD with a
        // latitude reference and a marker string where the position goes.
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II*\0");
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        // 0x0112 Orientation, SHORT, 1.
        tiff.extend_from_slice(&0x0112u16.to_le_bytes());
        tiff.extend_from_slice(&3u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&u32::from(orientation).to_le_bytes());
        // 0x8825 GPS IFD pointer, LONG, 1, at offset 38.
        tiff.extend_from_slice(&0x8825u16.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&38u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
        // GPS IFD: one entry, 0x0001 GPSLatitudeRef "N".
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x0001u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&2u32.to_le_bytes());
        tiff.extend_from_slice(b"N\0\0\0");
        tiff.extend_from_slice(&0u32.to_le_bytes());
        tiff.extend_from_slice(b"GPS-48.1486N-17.1077E");
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(&tiff);
        let mut out = jpeg[..2].to_vec();
        out.extend_from_slice(&[0xff, 0xe1]);
        out.extend_from_slice(&u16::try_from(app1.len() + 2).unwrap().to_be_bytes());
        out.extend_from_slice(&app1);
        out.extend_from_slice(&jpeg[2..]);
        out
    }

    fn decode(bytes: &[u8]) -> DynamicImage {
        image::load_from_memory(bytes).unwrap()
    }

    #[test]
    fn a_phone_photo_loses_its_location_and_stands_upright() {
        let photo = phone_photo(1200, 800, 6);
        // The fixture carries what the store must drop.
        assert!(photo.windows(4).any(|w| w == b"Exif"));
        assert!(photo.windows(3).any(|w| w == b"GPS"));
        let (kind, bytes) = normalize(Kind::Picture, &photo).unwrap();
        assert_eq!(kind, "image/jpeg");
        assert!(!bytes.windows(4).any(|w| w == b"Exif"), "Exif survived");
        assert!(
            !bytes.windows(3).any(|w| w == b"GPS"),
            "the position survived"
        );
        let out = decode(&bytes);
        assert_eq!(out.dimensions(), (512, 512));
        // Orientation 6 turns the picture a quarter clockwise: the red left
        // half ends on top, the blue right half at the bottom.
        let top = out.get_pixel(256, 40).0;
        let bottom = out.get_pixel(256, 470).0;
        assert!(top[0] > 150 && top[2] < 100, "top is {top:?}");
        assert!(bottom[2] > 150 && bottom[0] < 100, "bottom is {bottom:?}");
    }

    #[test]
    fn each_kind_gets_its_shape_from_the_middle() {
        // A wide picture: a 3:1 banner keeps its width, a square picture
        // its middle.
        let wide = RgbImage::from_fn(3000, 600, |x, _| {
            if (1350..1650).contains(&x) {
                Rgb([0, 200, 0])
            } else {
                Rgb([0, 0, 0])
            }
        });
        let wide = encode(&DynamicImage::ImageRgb8(wide), ImageFormat::Png);
        let picture = decode(&normalize(Kind::Picture, &wide).unwrap().1);
        assert_eq!(picture.dimensions(), (512, 512));
        assert!(
            picture.get_pixel(256, 256).0[1] > 150,
            "the middle is green"
        );
        assert!(picture.get_pixel(10, 256).0[1] < 60, "the edges are not");
        let banner = decode(&normalize(Kind::Banner, &wide).unwrap().1);
        assert_eq!(banner.dimensions(), (1500, 500));
    }

    #[test]
    fn a_small_picture_is_cropped_but_never_scaled_up() {
        let small = encode(
            &DynamicImage::ImageRgb8(RgbImage::from_pixel(300, 200, Rgb([9, 9, 9]))),
            ImageFormat::Png,
        );
        assert_eq!(
            decode(&normalize(Kind::Picture, &small).unwrap().1).dimensions(),
            (200, 200)
        );
        assert_eq!(
            decode(&normalize(Kind::Banner, &small).unwrap().1).dimensions(),
            (300, 100)
        );
    }

    #[test]
    fn transparency_stays_png_and_opaque_becomes_jpeg() {
        let clear = RgbaImage::from_fn(64, 64, |x, _| {
            Rgba([10, 20, 30, if x < 32 { 0 } else { 255 }])
        });
        let (kind, bytes) = normalize(
            Kind::Picture,
            &encode(&DynamicImage::ImageRgba8(clear), ImageFormat::Png),
        )
        .unwrap();
        assert_eq!(kind, "image/png");
        assert_eq!(decode(&bytes).get_pixel(5, 5).0[3], 0);
        // An alpha channel with nothing transparent in it is a photo.
        let solid = RgbaImage::from_pixel(64, 64, Rgba([10, 20, 30, 255]));
        let (kind, _) = normalize(
            Kind::Picture,
            &encode(&DynamicImage::ImageRgba8(solid), ImageFormat::Png),
        )
        .unwrap();
        assert_eq!(kind, "image/jpeg");
    }

    #[test]
    fn what_is_not_a_picture_is_refused_in_words() {
        let words = |bytes: &[u8]| normalize(Kind::Picture, bytes).unwrap_err().to_string();
        assert_eq!(
            words(b"<svg xmlns='http://www.w3.org/2000/svg'/>"),
            "the picture must be a PNG, JPEG, GIF or WebP"
        );
        // The right first bytes and nothing after them.
        assert_eq!(
            words(b"\x89PNG\r\n\x1a\n0000"),
            "the picture could not be read"
        );
        assert!(words(&vec![0xff; MAX_UPLOAD_BYTES + 1]).starts_with("the picture is larger than"));
    }

    #[test]
    fn a_picture_that_claims_too_many_pixels_is_refused_before_it_is_decoded() {
        // A valid PNG header for 20000 x 20000 pixels and a few bytes of
        // data: decoding it would ask for 1.6 GB.
        let mut png = encode(
            &DynamicImage::ImageRgb8(RgbImage::from_pixel(1, 1, Rgb([0, 0, 0]))),
            ImageFormat::Png,
        );
        // IHDR's width and height sit at bytes 16..24; its CRC at 29..33.
        png[16..20].copy_from_slice(&20_000u32.to_be_bytes());
        png[20..24].copy_from_slice(&20_000u32.to_be_bytes());
        let crc = crc32(&png[12..29]);
        png[29..33].copy_from_slice(&crc.to_be_bytes());
        let said = normalize(Kind::Picture, &png).unwrap_err().to_string();
        assert!(said.contains("8192 pixels"), "{said}");
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    #[test]
    fn a_fresh_person_has_a_colour_of_their_own_and_nothing_else() {
        let (_d, profiles) = store();
        let shown = render(&listed("eva", "Eva Novak"), &profiles.get("eva").unwrap());
        assert_eq!(shown["displayName"], "Eva Novak");
        assert_eq!(shown["picture"], Value::Null);
        assert_eq!(shown["banner"], Value::Null);
        assert_eq!(shown["accentChosen"], false);
        assert_eq!(shown["accent"], Accent::of_name("eva").as_str());
        assert!(
            shown.get("email").is_none(),
            "a profile never shows the address"
        );
        // No display name falls back to the sign-in name.
        assert_eq!(
            render(&listed("eva", " "), &Profile::default())["displayName"],
            "eva"
        );
    }

    #[test]
    fn details_change_one_field_at_a_time() {
        let (_d, profiles) = store();
        let set =
            |doc: Value| profiles.set_details("eva", &Details::parse(&doc).unwrap(), || Ok(true));
        set(json!({"pronouns": " she/her ", "accent": "rose"})).unwrap();
        let p = set(json!({"about": "Keeps the photos in order.", "pronouns": null})).unwrap();
        assert_eq!(p.pronouns, "she/her");
        assert_eq!(p.accent, Some(Accent::Rose));
        assert_eq!(p.about, "Keeps the photos in order.");
        // null goes back to the colour of the name.
        assert_eq!(set(json!({"accent": null})).unwrap().accent, None);
        assert_eq!(profiles.get("eva").unwrap().pronouns, "she/her");
    }

    #[test]
    fn details_that_do_not_fit_are_never_written() {
        let (_d, profiles) = store();
        let long = "x".repeat(Limit::About.size() + 1);
        let said = profiles
            .set_details(
                "eva",
                &Details {
                    about: Some(long),
                    ..Details::default()
                },
                || Ok(true),
            )
            .unwrap_err();
        assert!(said.downcast_ref::<BadDetails>().is_some());
        let said = profiles
            .set_details(
                "eva",
                &Details {
                    pronouns: Some("she\nher".into()),
                    ..Details::default()
                },
                || Ok(true),
            )
            .unwrap_err();
        assert_eq!(said.to_string(), "pronouns are one line of text");
        // Nothing was written by either.
        assert_eq!(profiles.get("eva").unwrap(), Profile::default());
    }

    fn files(dir: &assert_fs::TempDir) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(dir.path().join("profiles")) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|f| f != "profiles.json")
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_replaced_or_removed_picture_never_gets_its_url_back() {
        let (dir, profiles) = store();
        let png = encode(
            &DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 40, Rgb([1, 2, 3]))),
            ImageFormat::Png,
        );
        let first = profiles.put_image("eva", Kind::Picture, &png).unwrap();
        let v1 = first.picture.unwrap().version;
        let banner = profiles.put_image("eva", Kind::Banner, &png).unwrap();
        let v2 = banner.banner.unwrap().version;
        assert!(v2 > v1);
        profiles.remove_image("eva", Kind::Picture).unwrap();
        assert!(profiles
            .read_image("eva", Kind::Picture, v1)
            .unwrap()
            .is_none());
        let again = profiles.put_image("eva", Kind::Picture, &png).unwrap();
        let v3 = again.picture.as_ref().unwrap().version;
        assert!(v3 > v2, "{v3} reuses an old version");
        let (kind, bytes) = profiles
            .read_image("eva", Kind::Picture, v3)
            .unwrap()
            .unwrap();
        assert_eq!(kind, "image/jpeg");
        assert_eq!(decode(&bytes).dimensions(), (40, 40));
        assert_eq!(
            render(&listed("eva", "Eva"), &again)["picture"],
            format!("/api/profiles/eva/picture?v={v3}")
        );
        // The old URL and one not given out yet both find nothing.
        assert!(profiles
            .read_image("eva", Kind::Picture, v1)
            .unwrap()
            .is_none());
        assert!(profiles
            .read_image("eva", Kind::Picture, v3 + 1)
            .unwrap()
            .is_none());
        // A replaced picture's file goes once the new one is named.
        let v4 = profiles
            .put_image("eva", Kind::Picture, &png)
            .unwrap()
            .picture
            .unwrap()
            .version;
        assert!(profiles
            .read_image("eva", Kind::Picture, v3)
            .unwrap()
            .is_none());
        assert_eq!(
            files(&dir),
            [format!("{v2}.banner"), format!("{v4}.picture")]
        );
        // Removing twice is fine, and someone with no profile has nothing.
        profiles.remove_image("eva", Kind::Picture).unwrap();
        profiles.remove_image("eva", Kind::Picture).unwrap();
        assert_eq!(files(&dir), [format!("{v2}.banner")]);
        assert!(profiles
            .read_image("oma", Kind::Banner, 1)
            .unwrap()
            .is_none());
    }

    #[test]
    fn a_name_taken_again_never_gets_the_old_versions() {
        let (dir, profiles) = store();
        let png = encode(
            &DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 40, Rgb([1, 2, 3]))),
            ImageFormat::Png,
        );
        let old = profiles.put_image("eva", Kind::Picture, &png).unwrap();
        let old = old.picture.unwrap().version;
        profiles.forget("eva").unwrap();
        // Restarted between the two, as a box is every night.
        let profiles = Profiles::new(dir.path().join("profiles"));
        let new = profiles.put_image("eva", Kind::Picture, &png).unwrap();
        let new = new.picture.unwrap().version;
        assert!(new > old, "the new eva got v={new} after v={old}");
        assert!(profiles
            .read_image("eva", Kind::Picture, old)
            .unwrap()
            .is_none());
    }
}
