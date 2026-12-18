//! Figure ids: one an author wrote is never given out again, and a
//! heading keeps clear of a figure's.

use losos_mdx::{render, Flavour, Plain};

fn html(source: &str) -> (String, Vec<String>) {
    let r = render(source, Flavour::Mdx, &Plain).expect("reads");
    let problems = r.problems.into_iter().map(|p| p.message).collect();
    (r.html, problems)
}

#[test]
fn a_made_up_id_never_takes_one_an_author_wrote() {
    let (out, problems) = html(
        "<Figure src=\"a.png\" caption=\"A\" id=\"figure-2\" />\n\n<Figure src=\"b.png\" caption=\"B\" />\n\n\
         See <Ref to=\"figure-2\" />.\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(out.matches("id=\"figure-2\"").count(), 1, "{out}");
    assert!(out.contains("id=\"figure-2-2\""), "{out}");
    assert!(
        out.contains("<a href=\"#figure-2\" data-kind=\"figure\""),
        "{out}"
    );
    assert!(
        out.contains("class=\"mdx-ref\" rel=\"noopener noreferrer\">Figure 1</a>"),
        "{out}"
    );
}

#[test]
fn a_heading_keeps_clear_of_a_figures_id() {
    let (out, _) = html("# Figure 1\n\n<Figure src=\"a.png\" caption=\"A\" />\n");
    assert_eq!(out.matches("id=\"figure-1\"").count(), 1, "{out}");
}
