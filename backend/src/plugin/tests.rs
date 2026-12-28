use losos_plugin_host::Manifest;

#[test]
fn statistics_loads_on_a_box_without_traefik() {
    // Traefik's URL is set only where apps.nix runs; a box without it
    // must still start lososd, and the plugin then says there is
    // nothing to count.
    let json = include_bytes!("../../plugins/statistics/manifest.json");
    let none = |_: &str| None;
    let m = Manifest::parse(json, "statistics", &none).unwrap();
    assert_eq!(m.http, [] as [std::string::String; 0]);
    assert_eq!(m.config["traefik"], "");
    let set = |v: &str| (v == "LOSOS_TRAEFIK_URL").then(|| "http://127.0.0.1:8089".to_string());
    let m = Manifest::parse(json, "statistics", &set).unwrap();
    assert_eq!(m.http, ["http://127.0.0.1:8089"]);
    assert_eq!(m.config["traefik"], "http://127.0.0.1:8089");
}
