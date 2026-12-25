use super::*;
use image::{DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use serde_json::json;
#[cfg(test)]
mod page;
#[cfg(test)]
mod removal;

mod people;
mod pictures;

fn store() -> (assert_fs::TempDir, Profiles) {
    let dir = assert_fs::TempDir::new().unwrap();
    let profiles = Profiles::new(dir.path().join("profiles"));
    (dir, profiles)
}

fn encode(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Vec::new();
    picture
        .write_to(&mut Cursor::new(&mut out), format)
        .unwrap();
    out
}

fn decode(bytes: &[u8]) -> DynamicImage {
    image::load_from_memory(bytes).unwrap()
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
