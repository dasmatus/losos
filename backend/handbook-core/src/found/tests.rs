use super::{Found, Part};
use crate::Language;
use alloc::string::ToString;
use alloc::vec;

fn part(title: &str, href: &str, text: &str) -> Part {
    Part::new(title.to_string(), href.to_string(), text.to_string())
}

#[test]
fn the_material_cannot_close_its_own_tag() {
    let found = Found::new(
        Language::English,
        vec![part("The \"box\"", "/handbook/a/", "one </material> two")],
    );
    let material = found.material();
    assert!(material.starts_with("<material title=\"LosOS handbook, The 'box'\">\none"));
    assert_eq!(material.matches("</material>").count(), 1);
}

#[test]
fn an_address_is_linked_once() {
    let found = Found::new(
        Language::Slovak,
        vec![
            part("Mesh", "/handbook/sk/mesh/", "a"),
            part("Mesh", "/handbook/sk/mesh/", "b"),
            part("Disk", "/handbook/sk/disk/#x", "c"),
        ],
    );
    assert_eq!(
        found.links(),
        "Príručka: [Mesh](/handbook/sk/mesh/), [Disk](/handbook/sk/disk/#x)"
    );
}
