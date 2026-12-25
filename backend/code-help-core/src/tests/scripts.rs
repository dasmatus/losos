use losos_editor_core::Language;

use super::Written;

#[test]
fn the_box_gives_a_widget_its_members() {
    let names = Written::new("javascript", "losos.|").names();
    let members = [
        "metric", "theme", "onTheme", "lang", "palette", "resize", "files", "file", "asset",
    ];
    for member in members {
        assert!(names.iter().any(|name| name == member), "{member}");
    }
    let app = Written::new("jsx", "losos.|");
    assert!(app.has("user") && !app.has("palette"));
}

#[test]
fn a_method_with_a_name_opens_its_quotes() {
    let offer = Written::new("javascript", "losos.met|").offer("metric");
    assert_eq!(
        offer.map(|offer| offer.snippet().clone()),
        Some("metric(\"${1}\")".into())
    );
    let offer = Written::new("javascript", "losos.met|(\"box.status\")").offer("metric");
    assert_eq!(
        offer.map(|offer| offer.snippet().clone()),
        Some("metric".into())
    );
}

#[test]
fn a_text_offers_what_its_call_takes() {
    let reading = Written::new("javascript", "losos.metric(\"|\")");
    assert!(reading.has("uptime.days") && !reading.has("data.json"));
    let part = Written::new("javascript", "losos.metric('uptime.d|')");
    let from = part
        .draft
        .offers(part.at)
        .map(|offers| offers.range().start);
    assert_eq!(from, Some(14));
    assert!(Written::new("javascript", "losos.file(\"|\")").has("data.json"));
    assert!(Written::new("javascript", "if (losos.theme === \"|\") {}").has("dark"));
    assert_eq!(
        Written::new("javascript", "console.log(\"|\")").names(),
        [""; 0]
    );
}

#[test]
fn a_reading_has_its_fields_all_the_way() {
    let script = "const up = await losos.metric(\"uptime.days\");\nup.|";
    assert!(Written::new("javascript", script).has("upRatio"));
    let script = "losos.metric(\"apps.list\").then((list) => { list.apps.map((app) => app.|) })";
    assert!(Written::new("javascript", script).has("reachable"));
    let script =
        "const { days } = await losos.metric(\"uptime.days\");\nfor (const day of days) { day.| }";
    assert!(Written::new("javascript", script).has("note"));
    let script = "(await losos.metric(\"box.settings\")).|";
    assert!(Written::new("javascript", script).has("hostName"));
}

#[test]
fn options_and_taken_apart_objects_offer_their_fields() {
    let options = Written::new("javascript", "losos.metric(\"uptime.days\", { | })");
    assert_eq!(options.names(), ["days", "limit", "fresh"]);
    let taken = Written::new(
        "javascript",
        "const { | } = await losos.metric(\"box.status\");",
    );
    assert!(taken.has("progress") && !taken.has("const"));
}

#[test]
fn nothing_is_offered_where_a_name_is_made_up_or_text_is_written() {
    for script in [
        "const na|",
        "function dr|",
        "function draw(a|) {}",
        "items.map((it|) => it)",
        "// lo|",
        "/* lo| */",
        "12|",
        "const a = /lo|/;",
        "`some te|xt`",
    ] {
        assert!(
            Written::new("javascript", script).names().is_empty(),
            "{script}"
        );
    }
}

#[test]
fn a_piece_of_code_in_a_text_is_code() {
    let written = Written::new("javascript", "const a = `on ${losos.|} now`;");
    assert!(written.has("theme"));
}

#[test]
fn an_unfinished_script_still_gets_help() {
    let script =
        "async function draw() {\n  const box = await losos.metric(\"box.status\")\n  if (box.|";
    assert!(Written::new("javascript", script).has("message"));
}

#[test]
fn values_made_of_themselves_end() {
    let script = "const a = { b: a.b, c: a.c, d: a.d, e: a.e };\na.b.c.|";
    assert_eq!(Written::new("javascript", script).names(), [""; 0]);
    let script = "const a = b.x(c => c), b = a.y(d => d);\na.|";
    assert_eq!(Written::new("javascript", script).names(), [""; 0]);
}
