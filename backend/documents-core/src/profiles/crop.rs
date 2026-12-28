//! Which part of an upload a profile keeps.

/// The largest middle part of a picture that has the shape of its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Crop {
    left: u32,
    top: u32,
    width: u32,
    height: u32,
}

impl Crop {
    /// The crop of a `width` by `height` picture for `target`.
    #[must_use]
    pub fn fit(width: u32, height: u32, target: (u32, u32)) -> Crop {
        let (wide, tall) = (u64::from(target.0), u64::from(target.1));
        // The widest crop that has the target's shape and fits.
        let (kept_width, kept_height) = if u64::from(width) * tall > u64::from(height) * wide {
            (Crop::side(height, wide, tall, width), height)
        } else {
            (width, Crop::side(width, tall, wide, height))
        };
        Crop {
            left: (width - kept_width) / 2,
            top: (height - kept_height) / 2,
            width: kept_width,
            height: kept_height,
        }
    }

    /// `side` times `part` over `whole`, at least one pixel.
    fn side(side: u32, part: u64, whole: u64, most: u32) -> u32 {
        u32::try_from(((u64::from(side) * part) / whole).max(1)).unwrap_or(most)
    }

    /// Whether the crop is larger than `target` and is scaled down to it.
    /// Never up: a small picture stays sharp and the page scales it.
    #[must_use]
    pub fn shrinks(&self, target: (u32, u32)) -> bool {
        self.width > target.0
    }
}
