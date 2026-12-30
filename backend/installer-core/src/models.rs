//! The admin UI's two model files, downloaded while disko formats. A cache
//! miss at install time would leave `nixos-install` to fetch them inside a
//! fixed-output builder: one slow connection, no progress, and a stopped
//! install when the host is unreachable (#2224). Seeding the store with the
//! checked bytes makes that fetch a lookup; a failure here only warns.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One model file, copied into `losos-admin-ui` by nix/admin-ui-assets.nix,
/// which pins the same urls and hashes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// The person segmenter behind a call's black background.
    Segmenter,
    /// The nudity warning's image detector.
    Nudity,
}

impl Model {
    /// Both models, in fetchurl name order.
    #[must_use]
    pub fn all() -> [Model; 2] {
        [Model::Segmenter, Model::Nudity]
    }

    /// The file name in the store, and in the download directory.
    #[must_use]
    pub fn file(self) -> &'static str {
        match self {
            Model::Segmenter => "selfie_segmenter.tflite",
            Model::Nudity => "model.onnx",
        }
    }

    /// Where aria2c fetches it from.
    #[must_use]
    pub fn url(self) -> &'static str {
        match self {
            Model::Segmenter => "https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_segmenter/float16/1/selfie_segmenter.tflite",
            Model::Nudity => "https://huggingface.co/KanariKanaru/nsfw-image-detection-384-onnx/resolve/8edc47eedf74b30fd379673bc202fe3b754b1538/model.onnx",
        }
    }

    /// The sha256 of the file, in hex.
    #[must_use]
    pub fn sha256(self) -> &'static str {
        match self {
            Model::Segmenter => "191ac9529ae506ee0beefa6b2c945a172dab9d07d1e802a290a4e4038226658b",
            Model::Nudity => "e9350e576608afe4b57a089ffeb0ebafa1389cdcea4882dd61df28c45f1c24d2",
        }
    }

    /// The aria2c arguments that fetch this model into `dir`: parallel
    /// connections like the demo scripts use, one attempt, short timeouts;
    /// the format step is a head start, not a new place to hang.
    #[must_use]
    pub fn aria2_args(self, dir: &str) -> Vec<String> {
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
        args.push(format!("--out={}", self.file()));
        args.push(String::from(self.url()));
        args
    }

    /// Whether `sha256sum` output (hex, then two spaces, then the name)
    /// is this model's hash.
    #[must_use]
    pub fn seeded(self, sum_output: &str) -> bool {
        sum_output
            .split_whitespace()
            .next()
            .is_some_and(|hex| hex.eq_ignore_ascii_case(self.sha256()))
    }
}

#[cfg(test)]
mod tests;
