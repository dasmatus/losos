//! The bodies of the templates render: MDX links the standard library, so
//! this is asked here and not beside them.

use super::*;

#[test]
fn every_template_is_mdx_that_names_its_standard() {
    for t in Template::all() {
        let body = t.entry().body();
        assert!(
            body.starts_with("---\n"),
            "{} has no front matter",
            t.entry().slug()
        );
        assert!(
            body.contains("\nstandard: "),
            "{} names no standard",
            t.entry().slug()
        );
        let page = losos_mdx::Flavour::Mdx
            .render(body, &losos_mdx::Plain)
            .expect("the template reads as MDX");
        assert!(
            page.problems.is_empty(),
            "{}: {:?}",
            t.entry().slug(),
            page.problems
        );
        assert!(
            page.properties.is_some(),
            "{}: {:?}",
            t.entry().slug(),
            page.properties_error
        );
    }
}
