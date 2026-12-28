use super::*;

#[test]
fn every_route_lososd_serves_is_in_the_table_and_nothing_else_is() {
    // http.rs and every route module split out of it under src/http/.
    let mut source = include_str!("../http.rs").to_string();
    let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/http")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                source.push_str(&std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    let mut served = std::collections::BTreeSet::new();
    // `.route("/api/x", web::get()...` across line breaks.
    let flat: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    for piece in flat.split(".route(").skip(1) {
        let Some(rest) = piece.trim_start().strip_prefix('"') else {
            continue;
        };
        let Some((path, after)) = rest.split_once('"') else {
            continue;
        };
        let Some(method) = after
            .trim_start_matches([',', ' '])
            .strip_prefix("web::")
            .and_then(|m| m.split_once('('))
            .map(|(m, _)| m.to_ascii_uppercase())
        else {
            continue;
        };
        served.insert(format!("{method} {path}"));
    }
    // `web::resource("/api/x")...route(web::post()...` for a route with
    // its own limits, up to the next plain `.route("`.
    for piece in flat.split("web::resource(").skip(1) {
        let Some((path, after)) = piece
            .trim_start()
            .strip_prefix('"')
            .and_then(|rest| rest.split_once('"'))
        else {
            continue;
        };
        let own = after.split(".route(\"").next().unwrap_or("");
        for m in own.split(".route(web::").skip(1) {
            if let Some((method, _)) = m.split_once('(') {
                served.insert(format!("{} {path}", method.to_ascii_uppercase()));
            }
        }
    }
    // And every route a shipped plugin's manifest declares. The probe
    // is a test plugin that never ships; its routes are admin only.
    let plugins = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugins");
    for entry in std::fs::read_dir(&plugins).unwrap().flatten() {
        let manifest = entry.path().join("manifest.json");
        if entry.file_name() == "probe" || !manifest.exists() {
            continue;
        }
        let doc: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
        for r in doc["routes"].as_array().into_iter().flatten() {
            served.insert(format!(
                "{} {}",
                r["method"].as_str().unwrap(),
                r["path"].as_str().unwrap()
            ));
        }
    }
    assert!(served.len() > 50, "found only {served:?}");
    let listed: std::collections::BTreeSet<String> = table().routes().keys().cloned().collect();
    let missing: Vec<_> = served.difference(&listed).collect();
    let stale: Vec<_> = listed.difference(&served).collect();
    assert!(missing.is_empty(), "routes with no section: {missing:?}");
    assert!(
        stale.is_empty(),
        "sections.json names routes nobody serves: {stale:?}"
    );
}
