use super::*;

#[test]
fn packages_over_the_compressed_limit_are_rejected() {
    // The size check runs before the ZIP is opened, so the bytes need not
    // be a package. Deflate compresses a run of one byte to a few KiB,
    // which is what made this fixture pass the limit it means to cross.
    let bytes = vec![b'x'; ImportLimits::package() + 1];
    assert!(matches!(
        prepare_office_import("Huge.docx", &bytes),
        Err(ImportError::PackageTooLarge)
    ));
}

/// Pseudo-random bytes a simple xorshift produces, so deflate cannot shrink
/// them and a large honest picture stays large on disk.
fn xorshift_bytes(len: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.extend_from_slice(&state.to_le_bytes());
    }
    out.truncate(len);
    out
}

/// A minimal one-slide pptx: presentation, relationships and one slide.
fn one_slide_deck() -> Vec<(String, Vec<u8>)> {
    vec![
        (
            "ppt/presentation.xml".to_string(),
            b"<p:presentation><p:sldIdLst><p:sldId r:id=\"rId1\"/></p:sldIdLst></p:presentation>"
                .to_vec(),
        ),
        (
            "ppt/_rels/presentation.xml.rels".to_string(),
            b"<Relationship Id=\"rId1\" Target=\"slides/slide1.xml\"/>".to_vec(),
        ),
        ("ppt/slides/slide1.xml".to_string(), b"<p:sld/>".to_vec()),
    ]
}

#[test]
fn a_large_but_honest_deck_is_accepted() {
    let media_len = 4 * 1024 * 1024;
    let mut entries: Vec<(String, Vec<u8>)> = one_slide_deck();
    for n in 1..=3 {
        entries.push((format!("ppt/media/image{n}.png"), xorshift_bytes(media_len)));
    }
    let borrowed: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let package = package(&borrowed);
    // Uncompressed total is well past the old 8 MiB limit.
    assert!(entries.iter().map(|(_, b)| b.len()).sum::<usize>() > 8 * 1024 * 1024);
    let prepared = prepare_office_import("Deck.pptx", &package).unwrap();
    assert_eq!(*prepared.target(), "slides");
    assert!(
        prepared
            .html()
            .contains("data-losos-media=\"ppt/media/image3.png\""),
        "{}",
        prepared.html()
    );
}

#[test]
fn a_zip_bomb_part_is_refused() {
    let mut slide = b"<p:sld>".to_vec();
    slide.extend(std::iter::repeat_n(b' ', 20 * 1024 * 1024));
    slide.extend_from_slice(b"</p:sld>");
    let mut entries = one_slide_deck();
    // Replace the slide with a highly compressible 20 MiB part.
    entries.retain(|(name, _)| name != "ppt/slides/slide1.xml");
    entries.push(("ppt/slides/slide1.xml".to_string(), slide));
    let borrowed: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    assert!(matches!(
        prepare_office_import("Bomb.pptx", &package(&borrowed)),
        Err(ImportError::PartTooLarge(_) | ImportError::SuspiciousRatio(_))
    ));
}

#[test]
fn a_compressible_media_bomb_is_refused() {
    let mut entries = one_slide_deck();
    entries.push(("ppt/media/a.png".to_string(), vec![0u8; 8 * 1024 * 1024]));
    let borrowed: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    assert!(matches!(
        prepare_office_import("Bomb.pptx", &package(&borrowed)),
        Err(ImportError::SuspiciousRatio(_))
    ));
}

#[test]
fn too_many_entries_are_refused() {
    let names: Vec<String> = (0..=ImportLimits::entries())
        .map(|i| format!("entry{i}.txt"))
        .collect();
    let borrowed: Vec<(&str, &[u8])> = names
        .iter()
        .map(|name| (name.as_str(), b"x".as_slice()))
        .collect();
    assert!(matches!(
        prepare_office_import("Many.docx", &package(&borrowed)),
        Err(ImportError::TooManyEntries)
    ));
}

#[test]
fn traversal_media_names_are_not_selected() {
    let html = prepared(
        "Trip.docx",
        &[
            ("word/document.xml", b"<w:document/>"),
            ("word/media/../evil.png", b"evil"),
            ("word/media/safe.png", b"safe"),
        ],
    );
    assert!(!html.contains("evil.png"), "{html}");
    assert!(html.contains("word/media/safe.png"), "{html}");
}
