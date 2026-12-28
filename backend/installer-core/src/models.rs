//! The admin UI's two model files, pre-downloaded while disko formats.
//!
//! `losos-admin-ui` copies them in (nix/admin-ui-assets.nix, which this
//! mirrors); they are published to the binary cache as their own packages,
//! but a cache miss at install time otherwise leaves `nixos-install` to
//! fetch them from inside a fixed-output builder — one slow connection,
//! no progress, and an install that stops when the host is unreachable
//! (#2224). Downloading them with aria2c during the format step, while
//! the disks are busy anyway, and seeding the store with the verified
//! bytes makes that fetch a lookup. A failure here only warns: when the
//! cache substitutes everything, the models are never needed.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One model file: where it is fetched from, and what its bytes hash to
/// (nix/admin-ui-assets.nix pins the same urls and hashes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(file, url, sha256))]
pub struct Model {
    /// The file name in the store, and in the download directory.
    file: &'static str,
    /// Where aria2c fetches it from.
    url: &'static str,
    /// The sha256 of the file, in hex.
    sha256: &'static str,
}

/// The two models, in fetchurl name order.
pub const MODELS: [Model; 2] = [
    Model {
        file: "selfie_segmenter.tflite",
        url: "https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_segmenter/float16/1/selfie_segmenter.tflite",
        sha256: "191ac9529ae506ee0beefa6b2c945a172dab9d07d1e802a290a4e4038226658b",
    },
    Model {
        file: "model.onnx",
        url: "https://huggingface.co/KanariKanaru/nsfw-image-detection-384-onnx/resolve/8edc47eedf74b30fd379673bc202fe3b754b1538/model.onnx",
        sha256: "e9350e576608afe4b57a089ffeb0ebafa1389cdcea4882dd61df28c45f1c24d2",
    },
];

impl Model {
    /// The aria2c arguments that fetch this model into `dir`: parallel
    /// connections like the demo scripts use, one attempt, short timeouts
    /// — the format step is a head start, not a new place to hang.
    #[must_use]
    pub fn aria2_args(&self, dir: &str) -> Vec<String> {
        let mut args: Vec<String> = [
            "aria2c",
            "-x16",
            "-s16",
            "-k1M",
            "--connect-timeout=5",
            "--timeout=15",
            "--max-tries=1",
            "--retry-wait=0",
            "--allow-overwrite=true",
            "--auto-file-renaming=false",
            "--summary-interval=0",
        ]
        .iter()
        .map(|arg| String::from(*arg))
        .collect();
        args.push(format!("--dir={dir}"));
        args.push(format!("--out={}", self.file));
        args.push(String::from(self.url));
        args
    }

    /// Whether `sha256sum` output (hex, then two spaces, then the name)
    /// is this model's hash.
    #[must_use]
    pub fn seeded(&self, sum_output: &str) -> bool {
        sum_output
            .split_whitespace()
            .next()
            .is_some_and(|hex| hex.eq_ignore_ascii_case(self.sha256))
    }
}

#[cfg(test)]
mod tests;
