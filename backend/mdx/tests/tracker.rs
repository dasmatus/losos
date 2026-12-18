//! `<Issue>` and `<Board>` with no script: a link to LosOS Repos, the props
//! kept as `data-*` for a page that draws them live, nothing fetched.

use losos_mdx::{render, Flavour, Plain, Rendered};

/// The page a test writes, rendered as MDX.
struct Page;

impl Page {
    fn mdx(source: &str) -> Rendered {
        render(source, Flavour::Mdx, &Plain).unwrap()
    }
}

#[test]
fn an_issue_is_a_link_to_its_page() {
    let r = Page::mdx("See <Issue id=\"los-12\" /> today.\n");
    assert_eq!(
        r.html,
        "<p>See <a href=\"/repos/issues/LOS-12\" data-issue=\"LOS-12\" class=\"mdx-issue\" rel=\"noopener noreferrer\">Issue LOS-12</a> today.</p>"
    );
    assert!(r.problems.is_empty(), "{:?}", r.problems);
}

#[test]
fn an_issue_on_its_own_line_is_a_paragraph() {
    let r = Page::mdx("<Issue id=\"LOS-3\" />\n");
    assert!(
        r.html.starts_with("<p><a href=\"/repos/issues/LOS-3\""),
        "{}",
        r.html
    );
    assert!(r.html.ends_with("</a></p>"), "{}", r.html);
}

#[test]
fn a_key_that_is_not_one_is_a_problem_and_text() {
    for id in ["LOS", "L-1", "LOS-0", "LOS-x", "../../x-1", "LOS-1\"><b>"] {
        let r = Page::mdx(&format!("<Issue id=\"{}\" />\n", id.replace('"', "&quot;")));
        assert!(!r.html.contains("<a"), "{id}: {}", r.html);
        assert!(!r.html.contains("<b>"), "{id}: {}", r.html);
        assert_eq!(r.problems.len(), 1, "{id}");
    }
}

#[test]
fn a_board_links_to_its_filtered_list() {
    let r = Page::mdx(
        "<Board project=\"LOS\" state=\"open\" assignee=\"me\" label=\"bug\" layout=\"board\" />\n",
    );
    assert!(
        r.html.contains(
            "href=\"/repos/issues/p/LOS?category=active&amp;assignee=me&amp;label=bug&amp;layout=board\""
        ),
        "{}",
        r.html
    );
    assert!(r.html.contains("data-project=\"LOS\""), "{}", r.html);
    assert!(r.html.contains("data-state=\"open\""), "{}", r.html);
    assert!(r.html.contains(">Issues LOS</a>"), "{}", r.html);
    assert!(r.html.starts_with("<div"), "{}", r.html);
    assert!(r.problems.is_empty(), "{:?}", r.problems);
}

#[test]
fn a_board_of_many_projects_or_none_lists_all() {
    let r = Page::mdx(
        "<Board project=\"LOS,web\" state=\"closed\" q=\"a b&amp;c\" title=\"Done\" />\n",
    );
    assert!(
        r.html.contains(
            "href=\"/repos/issues/all?project=LOS,WEB&amp;category=done,canceled&amp;q=a%20b%26c\""
        ),
        "{}",
        r.html
    );
    assert!(r.html.contains(">Done</a>"), "{}", r.html);
    let r = Page::mdx("<Board />\n");
    assert!(r.html.contains("href=\"/repos/issues/all\""), "{}", r.html);
    assert!(r.html.contains(">Issues</a>"), "{}", r.html);
}

#[test]
fn a_board_refuses_what_it_does_not_take() {
    let r = Page::mdx("<Board layout=\"grid\" limit=\"0\" onClick=\"x\" />\n");
    assert_eq!(r.problems.len(), 3, "{:?}", r.problems);
    assert!(!r.html.contains("onclick"), "{}", r.html);
}

#[test]
fn hostile_props_stay_text() {
    let r = Page::mdx(
        "<Board title=\"&lt;script&gt;alert(1)&lt;/script&gt;\" q=\"javascript:alert(1)\" label='\"><img src=x onerror=alert(1)>' />\n",
    );
    assert!(!r.html.contains("<script"), "{}", r.html);
    assert!(!r.html.contains("<img"), "{}", r.html);
    assert!(r.html.contains("href=\"/repos/issues/all?"), "{}", r.html);
    assert!(r.html.contains("q=javascript%3Aalert%281%29"), "{}", r.html);
    assert!(r.html.contains("&lt;script&gt;"), "{}", r.html);
}
