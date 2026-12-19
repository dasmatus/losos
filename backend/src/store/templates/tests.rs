//! The catalogue: unique slugs, ids that read back, and bodies that render.

use super::*;

#[test]
fn every_template_has_a_unique_slug_and_reads_back_from_its_id() {
    let mut slugs: Vec<&str> = Template::all().iter().map(|t| t.entry().slug).collect();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), Template::all().len());
    for t in Template::all() {
        assert_eq!(Template::from_id(&t.item().id), Some(t));
    }
    assert_eq!(Template::from_id("template:losos:nope"), None);
}

#[test]
fn every_template_is_mdx_that_names_its_standard() {
    for t in Template::all() {
        let body = t.entry().body;
        assert!(
            body.starts_with("---\n"),
            "{} has no front matter",
            t.entry().slug
        );
        assert!(
            body.contains("\nstandard: "),
            "{} names no standard",
            t.entry().slug
        );
        let page = losos_mdx::Flavour::Mdx
            .render(body, &losos_mdx::Plain)
            .expect("the template reads as MDX");
        assert!(
            page.problems.is_empty(),
            "{}: {:?}",
            t.entry().slug,
            page.problems
        );
        assert!(
            page.properties.is_some(),
            "{}: {:?}",
            t.entry().slug,
            page.properties_error
        );
    }
}
