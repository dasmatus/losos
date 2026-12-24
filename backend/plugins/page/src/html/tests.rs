use super::*;

#[test]
fn text_and_attributes_are_escaped() {
    let html: Html = el("a")
        .class("text-ink")
        .attr("href", "/x?a=1&b=\"2\"")
        .text("<b>Tom & 'Jerry'</b>")
        .into();
    assert_eq!(
        html.as_str(),
        "<a class=\"text-ink\" href=\"/x?a=1&amp;b=&quot;2&quot;\">&lt;b&gt;Tom &amp; &#39;Jerry&#39;&lt;/b&gt;</a>"
    );
}

#[test]
fn void_elements_have_no_body() {
    let html: Html = el("input").attr("name", "q").flag("checked", true).into();
    assert_eq!(html.as_str(), "<input name=\"q\" checked>");
}

#[test]
fn classes_join_and_skip_empty() {
    let html: Html = el("p")
        .class("a")
        .class("")
        .class_if(false, "b")
        .class_if(true, "c")
        .into();
    assert_eq!(html.as_str(), "<p class=\"a c\"></p>");
}
