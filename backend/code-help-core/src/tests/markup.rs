use super::Written;

#[test]
fn a_tag_of_an_app_offers_components_and_props() {
    let tag = Written::new("jsx", "const a = <Ba|");
    let snippet = tag.offer("Badge").map(|offer| offer.snippet().clone());
    assert_eq!(snippet.as_deref(), Some("Badge>${1}</Badge>"));
    let props = Written::new("jsx", "const a = <Button variant=\"ghost\" |>a</Button>;");
    assert!(props.has("onClick") && props.has("disabled") && !props.has("variant"));
    let choices = Written::new("jsx", "const a = <Badge tone=\"|\">a</Badge>;");
    assert_eq!(choices.names(), ["ok", "warn", "crit", "accent", "neutral"]);
    let picked = Written::new(
        "jsx",
        "const a = <Badge tone={up ? \"|\" : \"crit\"}>a</Badge>;",
    );
    assert!(picked.has("ok"));
    assert_eq!(
        Written::new("jsx", "const a = <Card>Some te|</Card>;").names(),
        [""; 0]
    );
}

#[test]
fn after_a_tag_the_code_goes_on() {
    let app = "const a = <Card><Text>It's {1}</Text></Card>;\nlosos.|";
    assert!(Written::new("jsx", app).has("user"));
    let app = "const a = <Empty />;\nconst b = 1 < 2;\nlosos.|";
    assert!(Written::new("jsx", app).has("user"));
}

#[test]
fn the_parts_of_an_html_file_get_their_own_help() {
    let html = "<link href=\"|\"><p>é</p>";
    assert_eq!(
        Written::new("html", html).names(),
        ["style.css", "data.json"]
    );
    let html = "<p title=\"é\">é</p><script>losos.|</script>";
    assert!(Written::new("html", html).has("metric"));
    let html = "<style>p { color: var(--a|) }</style>";
    assert!(Written::new("html", html).has("--accent"));
    assert_eq!(Written::new("html", "<p>losos.|</p>").names(), [""; 0]);
}

#[test]
fn a_stylesheet_offers_colours_and_files() {
    let css = Written::new("css", "a { color: var(|); }");
    assert!(css.has("--ink"));
    assert_eq!(
        Written::new("css", "a { background: url(\"|\"); }").names(),
        ["data.json"]
    );
    assert_eq!(Written::new("css", "a { co| }").names(), [""; 0]);
    let hover = Written::new("css", "a { color: var(--ac|cent); }").shape();
    assert_eq!(hover.as_deref(), Some("--accent"));
}
