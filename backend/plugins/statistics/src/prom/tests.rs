use super::*;

#[test]
fn reads_traefiks_lines() {
    let text = r#"
# HELP traefik_router_requests_total How many HTTP requests are processed on a router.
# TYPE traefik_router_requests_total counter
traefik_router_requests_total{code="200",method="GET",protocol="http",router="app-notes@file",service="app-notes@file"} 12
traefik_router_request_duration_seconds_bucket{code="200",le="+Inf",router="app-notes@file"} 12
traefik_open_connections{entrypoint="port-30000",protocol="TCP"} 1
process_start_time_seconds 1.76113e+09
weird{a="quote \" and \\ slash"} 3 1700000000
not a sample
"#;
    let s = parse(text);
    assert_eq!(s.len(), 5, "{s:?}");
    assert_eq!(s[0].name, "traefik_router_requests_total");
    assert_eq!(s[0].label("router"), "app-notes@file");
    assert_eq!(s[0].label("code"), "200");
    assert_eq!(s[0].value.to_bits(), 12.0_f64.to_bits());
    assert_eq!(s[1].label("le"), "+Inf");
    assert_eq!(s[3].name, "process_start_time_seconds");
    assert!(s[3].labels.is_empty());
    assert_eq!(s[3].value.to_bits(), 1.76113e9_f64.to_bits());
    assert_eq!(s[4].label("a"), "quote \" and \\ slash");
    assert_eq!(s[4].value.to_bits(), 3.0_f64.to_bits());
}
