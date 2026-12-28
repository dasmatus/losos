use super::*;

#[test]
fn the_app_is_named_after_the_web_views_own() {
    let on = |system, engine, controls| Agent::on(system, engine, controls).unwrap();
    let named = |side| format!(" LosOSApp/{} ({side})", env!("CARGO_PKG_VERSION"));
    let linux = on("linux", "2.46.0", Controls::Page);
    assert!(linux.starts_with("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/"));
    assert!(linux.ends_with(&named("page")));
    assert!(on("macos", "", Controls::System).ends_with(&named("system")));
    let windows = on("windows", "143.0.3650.75", Controls::Page);
    assert!(windows.contains("Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0"));
    assert_eq!(Agent::on("android", "", Controls::None), None);
}
