use super::*;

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
