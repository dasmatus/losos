//! Faces found in a picture and told apart, on the box.
//!
//! Two small ONNX models from `OpenCV`'s model zoo, run by tract in plain Rust:
//! `YuNet` (MIT, 230 kB) finds faces and five points on each (the eyes, the
//! nose, the corners of the mouth); `SFace` (Apache 2.0, 37 MB) turns a face,
//! turned and scaled so those points sit where it expects them, into 128
//! numbers. Two faces of one person point the same way: their cosine is
//! above [`SAME_PERSON`]. Both run on the CPU in well under a second per
//! picture on a two-core box, so the index needs no GPU and nothing leaves
//! the machine. `nix/face-models.nix` fetches the two files.

use crate::cloud::convert::{Single, Whole};
use image::RgbImage;
pub use losos_cloud_core::photos::faces::Found;
use losos_cloud_core::photos::faces::{Alignment, Detector, Embedding, Head, Maths, View};
use std::path::Path;
use tract_onnx::prelude::*;

/// Faces whose embeddings' cosine is at least this are one person.
pub const SAME_PERSON: f32 = Embedding::same_person();
/// The side the detector looks at; a picture is scaled to fit it.
const SIDE: usize = Detector::side();

type Plan = std::sync::Arc<TypedRunnableModel>;

pub struct Models {
    detect: Plan,
    /// The detector's outputs by name (`cls_8`, `bbox_16`, ...), in order.
    outputs: Vec<String>,
    embed: Plan,
}

impl Models {
    /// `yunet.onnx` and `sface.onnx` from `dir`.
    pub(crate) fn load(dir: &Path) -> TractResult<Models> {
        let raw = tract_onnx::onnx().model_for_path(dir.join("yunet.onnx"))?;
        // The names are lost when the graph is optimised, so read them first.
        let outputs = raw
            .output_outlets()?
            .iter()
            .map(|o| {
                raw.outlet_label(*o)
                    .map_or_else(|| raw.node(o.node).name.clone(), str::to_string)
            })
            .collect();
        let detect = raw
            .with_input_fact(0, f32::fact([1, 3, SIDE, SIDE]).into())?
            .into_optimized()?
            .into_runnable()?;
        let embed = tract_onnx::onnx()
            .model_for_path(dir.join("sface.onnx"))?
            .with_input_fact(
                0,
                f32::fact([1, 3, Alignment::side(), Alignment::side()]).into(),
            )?
            .into_optimized()?
            .into_runnable()?;
        Ok(Models {
            detect,
            outputs,
            embed,
        })
    }

    /// The faces in a picture, best first. The whole picture is looked at
    /// once at the detector's 640 pixels; a large one is also looked at in
    /// overlapping squares of a 1280-pixel copy, so the faces of a group
    /// photo are not too few pixels to find.
    pub(crate) fn detect(&self, img: &RgbImage) -> TractResult<Vec<Found>> {
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return Ok(Vec::new());
        }
        let longest = w.max(h).single();
        let mut found = Vec::new();
        let scale = (SIDE.single() / longest).min(1.0);
        let small = shrink(img, scale);
        found.extend(self.look(&small, View::new(scale, (0, 0)))?);
        if longest > 1.5 * SIDE.single() {
            let scale = (2.0 * SIDE.single() / longest).min(1.0);
            let big = shrink(img, scale);
            for y in Detector::tiles(big.height()) {
                for x in Detector::tiles(big.width()) {
                    let tile = image::imageops::crop_imm(
                        &big,
                        x,
                        y,
                        u32::try_from(SIDE).unwrap_or(u32::MAX).min(big.width() - x),
                        u32::try_from(SIDE)
                            .unwrap_or(u32::MAX)
                            .min(big.height() - y),
                    )
                    .to_image();
                    found.extend(self.look(&tile, View::new(scale, (x, y)))?);
                }
            }
        }
        Ok(Detector::suppress(found))
    }

    /// One run of the detector over a square of at most 640 pixels that
    /// `view` places in the picture. The finds come back in the picture's
    /// own pixels.
    fn look(&self, part: &RgbImage, view: View) -> TractResult<Vec<Found>> {
        // Blue, green, red, 0 to 255, the way OpenCV hands it over; the rest
        // of the square stays black.
        let mut input = tract_ndarray::Array4::<f32>::zeros((1, 3, SIDE, SIDE));
        for (x, y, px) in part.enumerate_pixels() {
            let (x, y) = (x as usize, y as usize);
            if x < SIDE && y < SIDE {
                input[[0, 0, y, x]] = f32::from(px[2]);
                input[[0, 1, y, x]] = f32::from(px[1]);
                input[[0, 2, y, x]] = f32::from(px[0]);
            }
        }
        let out = self.detect.run(tvec!(Tensor::from(input).into()))?;
        let get = |name: &str| -> TractResult<Vec<f32>> {
            let i = self
                .outputs
                .iter()
                .position(|n| n == name)
                .ok_or_else(|| anyhow::anyhow!("the detector has no output {name}"))?;
            Ok(out[i]
                .to_plain_array_view::<f32>()?
                .iter()
                .copied()
                .collect())
        };
        let maths = Maths::new(f32::sqrt, f32::exp);
        let mut found = Vec::new();
        for stride in Head::strides() {
            let scores = get(&format!("cls_{stride}"))?;
            let objects = get(&format!("obj_{stride}"))?;
            let boxes = get(&format!("bbox_{stride}"))?;
            let points = get(&format!("kps_{stride}"))?;
            let head = Head::build()
                .stride(stride)
                .scores(&scores)
                .objects(&objects)
                .boxes(&boxes)
                .points(&points)
                .done();
            found.extend(head.faces(&view, maths));
        }
        Ok(found)
    }

    /// The face's 128 numbers, of length one.
    pub(crate) fn embed(&self, img: &RgbImage, face: &Found) -> TractResult<Vec<f32>> {
        let input = align(img, &face.points());
        let out = self.embed.run(tvec!(Tensor::from(input).into()))?;
        let v: Vec<f32> = out[0]
            .to_plain_array_view::<f32>()?
            .iter()
            .copied()
            .collect();
        Ok(normalised(v))
    }
}

/// The picture `scale` times its size.
fn shrink(img: &RgbImage, scale: f32) -> RgbImage {
    let (w, h) = img.dimensions();
    let (nw, nh) = (
        ((w.single() * scale).round().whole_u32()).max(1),
        ((h.single() * scale).round().whole_u32()).max(1),
    );
    if (nw, nh) == (w, h) {
        return img.clone();
    }
    image::imageops::resize(img, nw, nh, image::imageops::FilterType::Triangle)
}

/// The face cut out, turned and scaled so its five points land where the
/// model expects them, sampled with bilinear filtering. Red, green, blue,
/// 0 to 255.
fn align(img: &RgbImage, points: &[[f32; 2]; 5]) -> tract_ndarray::Array4<f32> {
    let alignment = Alignment::of(points);
    let (w, h) = (img.width().single(), img.height().single());
    let pixel = |x: f32, y: f32, ch: usize| -> f32 {
        if x < 0.0 || y < 0.0 || x >= w || y >= h {
            0.0
        } else {
            f32::from(img.get_pixel(x.whole_u32(), y.whole_u32())[ch])
        }
    };
    let side = Alignment::side();
    let mut out = tract_ndarray::Array4::<f32>::zeros((1, 3, side, side));
    for y in 0..side {
        for x in 0..side {
            let (ux, uy) = alignment.source(x, y);
            let (x0, y0) = (ux.floor(), uy.floor());
            for ch in 0..3 {
                let around = [
                    pixel(x0, y0, ch),
                    pixel(x0 + 1.0, y0, ch),
                    pixel(x0, y0 + 1.0, ch),
                    pixel(x0 + 1.0, y0 + 1.0, ch),
                ];
                out[[0, ch, y, x]] = Alignment::blend(around, ux - x0, uy - y0);
            }
        }
    }
    out
}

pub(crate) fn normalised(numbers: Vec<f32>) -> Vec<f32> {
    Embedding::normalised(numbers, f32::sqrt)
}

pub(crate) fn cosine(one: &[f32], other: &[f32]) -> f32 {
    Embedding::cosine(one, other)
}

pub(crate) fn to_blob(numbers: &[f32]) -> Vec<u8> {
    Embedding::to_blob(numbers)
}

pub(crate) fn from_blob(blob: &[u8]) -> Vec<f32> {
    Embedding::from_blob(blob)
}

#[cfg(test)]
mod tests;
