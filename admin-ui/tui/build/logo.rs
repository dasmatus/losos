//! The salmon (admin-ui/themes/brand/salmon-128.png) cut to its outline and
//! area-averaged down to half-block cells, as `logo.rs` in `OUT_DIR`.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The decoded picture and the box around its visible pixels.
pub(crate) struct Logo {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
    left: usize,
    top: usize,
    span_x: usize,
    span_y: usize,
}

impl Logo {
    pub(crate) fn write(file: &Path, out: &Path) {
        let logo = Self::read(file);
        let mut code = String::new();
        for (name, cols) in [("LOGO_SMALL", 16), ("LOGO_LARGE", 34)] {
            writeln!(code, "pub(crate) const {name}: &[&[Pixel]] = &[").unwrap();
            for row in logo.scale(cols) {
                code.push_str("    &[");
                for pixel in row {
                    match pixel {
                        Some([red, green, blue, alpha]) => {
                            write!(code, "Some([{red}, {green}, {blue}, {alpha}]), ").unwrap();
                        }
                        None => code.push_str("None, "),
                    }
                }
                code.push_str("],\n");
            }
            code.push_str("];\n");
        }
        fs::write(out, code).unwrap();
    }

    fn read(file: &Path) -> Self {
        println!("cargo:rerun-if-changed={}", file.display());
        let decoder = png::Decoder::new(std::io::BufReader::new(fs::File::open(file).unwrap()));
        let mut reader = decoder.read_info().unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgba).unwrap();
        assert_eq!(
            (info.color_type, info.bit_depth),
            (png::ColorType::Rgba, png::BitDepth::Eight),
            "{}: expected 8-bit RGBA",
            file.display()
        );
        let width = usize::try_from(info.width).unwrap();
        let height = usize::try_from(info.height).unwrap();
        let mut logo = Self {
            rgba,
            width,
            height,
            left: width,
            top: height,
            span_x: 0,
            span_y: 0,
        };
        let (mut right, mut bottom) = (0, 0);
        for y in 0..height {
            for x in 0..width {
                if logo.at(x, y)[3] > 24.0 {
                    logo.left = logo.left.min(x);
                    logo.top = logo.top.min(y);
                    right = right.max(x);
                    bottom = bottom.max(y);
                }
            }
        }
        logo.span_x = right - logo.left + 1;
        logo.span_y = bottom - logo.top + 1;
        logo
    }

    fn at(&self, x: usize, y: usize) -> [f64; 4] {
        let i = (y * self.width + x) * 4;
        [0, 1, 2, 3].map(|c| f64::from(self.rgba[i + c]))
    }

    /// Area-averaged downscale with premultiplied alpha, so the fish's edge
    /// does not pick up the black of its transparent surroundings.
    fn scale(&self, cols: usize) -> Vec<Vec<Option<[u8; 4]>>> {
        let (box_w, box_h) = (Self::float(self.span_x), Self::float(self.span_y));
        let mut rows = Self::whole((Self::float(cols) * box_h) / box_w);
        if rows % 2 == 1 {
            rows += 1;
        }
        let edge = |start: usize, at: usize, span: f64, count: usize| {
            Self::float(start) + (Self::float(at) * span) / Self::float(count)
        };
        (0..rows)
            .map(|oy| {
                let ys = (
                    edge(self.top, oy, box_h, rows),
                    edge(self.top, oy + 1, box_h, rows),
                );
                (0..cols)
                    .map(|ox| {
                        let xs = (
                            edge(self.left, ox, box_w, cols),
                            edge(self.left, ox + 1, box_w, cols),
                        );
                        self.cell(xs, ys)
                    })
                    .collect()
            })
            .collect()
    }

    /// One output pixel: the source covering `xs` by `ys`, weighted by area.
    fn cell(&self, (x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> Option<[u8; 4]> {
        let (mut sum, mut alpha, mut weight) = ([0.0; 3], 0.0, 0.0);
        for y in Self::whole(y0.floor())..Self::whole(y1.ceil()) {
            for x in Self::whole(x0.floor())..Self::whole(x1.ceil()) {
                let (fx, fy) = (Self::float(x), Self::float(y));
                let wx = (fx + 1.0).min(x1) - fx.max(x0);
                let wy = (fy + 1.0).min(y1) - fy.max(y0);
                let area = wx.max(0.0) * wy.max(0.0);
                if area == 0.0 {
                    continue;
                }
                let pixel = self.at(x.min(self.width - 1), y.min(self.height - 1));
                let opacity = pixel[3] / 255.0;
                for (total, channel) in sum.iter_mut().zip(pixel) {
                    *total += channel * opacity * area;
                }
                alpha += opacity * area;
                weight += area;
            }
        }
        (alpha > 0.0).then(|| {
            let [red, green, blue] = sum.map(|total| Self::byte(total / alpha));
            [red, green, blue, Self::byte((255.0 * alpha) / weight)]
        })
    }

    /// A pixel count as a float; the picture is far smaller than `u32::MAX`.
    fn float(count: usize) -> f64 {
        f64::from(u32::try_from(count).unwrap())
    }

    /// A non-negative float rounded to the nearest whole count.
    fn whole(value: f64) -> usize {
        let target = value.round();
        (0..=usize::MAX)
            .find(|&n| Self::float(n) >= target)
            .unwrap()
    }

    /// A channel value rounded into 0..=255, saturating like `as u8`.
    fn byte(value: f64) -> u8 {
        let target = value.round();
        (0..=u8::MAX)
            .find(|&n| f64::from(n) >= target)
            .unwrap_or(u8::MAX)
    }
}
