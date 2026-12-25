use super::*;

fn listed(name: &str, display: &str) -> crate::people::Listed {
    crate::people::Listed::build()
        .name(name.into())
        .display_name(display.into())
        .email(format!("{name}@example.org"))
        .groups(vec![])
        .disabled(false)
        .done()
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
    let set = |doc: Value| profiles.set_details("eva", &Details::parse(&doc).unwrap(), || Ok(true));
    set(json!({"pronouns": " she/her ", "accent": "rose"})).unwrap();
    let p = set(json!({"about": "Keeps the photos in order.", "pronouns": null})).unwrap();
    assert_eq!(*p.pronouns(), "she/her");
    assert_eq!(p.accent(), Some(Accent::Rose));
    assert_eq!(*p.about(), "Keeps the photos in order.");
    // null goes back to the colour of the name.
    assert_eq!(set(json!({"accent": null})).unwrap().accent(), None);
    assert_eq!(*profiles.get("eva").unwrap().pronouns(), "she/her");
}

#[test]
fn details_that_do_not_fit_are_never_written() {
    let (_d, profiles) = store();
    let long = "x".repeat(Limit::About.size() + 1);
    let said = profiles
        .set_details("eva", &Details::default().with_about(Some(long)), || {
            Ok(true)
        })
        .unwrap_err();
    assert!(said.downcast_ref::<BadDetails>().is_some());
    let said = profiles
        .set_details(
            "eva",
            &Details::default().with_pronouns(Some("she\nher".into())),
            || Ok(true),
        )
        .unwrap_err();
    assert_eq!(said.to_string(), "pronouns are one line of text");
    // Nothing was written by either.
    assert_eq!(profiles.get("eva").unwrap(), Profile::default());
}

#[test]
fn a_replaced_or_removed_picture_never_gets_its_url_back() {
    let (dir, profiles) = store();
    let png = encode(
        &DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 40, Rgb([1, 2, 3]))),
        ImageFormat::Png,
    );
    let first = profiles.put_image("eva", Kind::Picture, &png).unwrap();
    let v1 = first.picture().clone().unwrap().version();
    let banner = profiles.put_image("eva", Kind::Banner, &png).unwrap();
    let v2 = banner.banner().clone().unwrap().version();
    assert!(v2 > v1);
    profiles.remove_image("eva", Kind::Picture).unwrap();
    assert!(profiles
        .read_image("eva", Kind::Picture, v1)
        .unwrap()
        .is_none());
    let again = profiles.put_image("eva", Kind::Picture, &png).unwrap();
    let v3 = again.picture().as_ref().unwrap().version();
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
        .picture()
        .as_ref()
        .unwrap()
        .version();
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
    let old = old.picture().clone().unwrap().version();
    profiles.forget("eva").unwrap();
    // Restarted between the two, as a box is every night.
    let profiles = Profiles::new(dir.path().join("profiles"));
    let new = profiles.put_image("eva", Kind::Picture, &png).unwrap();
    let new = new.picture().clone().unwrap().version();
    assert!(new > old, "the new eva got v={new} after v={old}");
    assert!(profiles
        .read_image("eva", Kind::Picture, old)
        .unwrap()
        .is_none());
}
