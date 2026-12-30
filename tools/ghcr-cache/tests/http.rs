//! End to end: a stub registry, the real client, the real server.

mod stub;

use std::net::TcpListener;

use stub::{Proxy, Stub};

#[actix_web::test]
async fn a_published_path_is_found_and_streamed() {
    let proxy = Proxy::over_stub("0");
    let answer = proxy.get(&Stub::narinfo_path()).await;
    assert_eq!(answer.status(), 200);
    let narinfo = answer.text().await.expect("a narinfo");
    let url = format!("URL: nar/{}/{}\n", Stub::hash(), Stub::nar_name());
    assert!(narinfo.contains(&url), "{narinfo}");

    let answer = proxy.get(&Stub::nar_path()).await;
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.bytes().await.expect("a NAR"), Stub::nar());

    let answer = proxy.head(&Stub::nar_path()).await;
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["content-length"], "16");
    let totals = proxy.stats().await;
    assert!(
        totals.contains(r#""narinfo_hit":1,"narinfo_miss":0"#),
        "{totals}"
    );
}

#[actix_web::test]
async fn the_hosted_proxy_sends_downloads_to_the_registrys_storage() {
    let proxy = Proxy::over_stub("1");
    let answer = proxy.get(&Stub::nar_path()).await;
    assert_eq!(answer.status(), 302);
    assert_eq!(answer.headers()["cache-control"], "no-store");
    let address = answer.headers()["location"].to_str().expect("an address");
    assert!(address.ends_with("/storage/nar"), "{address}");
}

#[actix_web::test]
async fn only_an_unpublished_path_is_a_miss() {
    let proxy = Proxy::over_stub("0");
    let absent = format!("/{}.narinfo", "d".repeat(32));
    assert_eq!(proxy.get(&absent).await.status(), 404);
    let broken = format!("/{}.narinfo", Stub::broken());
    assert_eq!(proxy.get(&broken).await.status(), 503);
    let counted = r#""narinfo_miss":1,"narinfo_error":1,"narinfo_upstream":0"#;
    proxy.stats_with(counted).await;
}

#[actix_web::test]
async fn a_path_cache_nixos_org_has_is_no_miss() {
    let proxy = Proxy::over_stub("0");
    let elsewhere = format!("/{}.narinfo", Stub::upstream());
    for _time in 0..3 {
        assert_eq!(proxy.get(&elsewhere).await.status(), 404);
    }
    let counted = r#""narinfo_miss":0,"narinfo_error":0,"narinfo_upstream":3"#;
    proxy.stats_with(counted).await;
}

#[actix_web::test]
async fn a_nar_under_another_name_is_not_served() {
    let proxy = Proxy::over_stub("0");
    let other = format!("/nar/{}/{}.nar.zst", Stub::hash(), "d".repeat(52));
    assert_eq!(proxy.get(&other).await.status(), 404);
}

#[actix_web::test]
async fn a_registry_that_never_answers_is_a_503_and_blocks_nothing() {
    let silent = TcpListener::bind("127.0.0.1:0").expect("bind the silent registry");
    let address = silent.local_addr().expect("its address");
    let proxy = Proxy::over(&format!("http://{address}"), "1");
    let narinfo = Stub::narinfo_path();
    let (stuck, info) = tokio::join!(proxy.get(&narinfo), proxy.get("/nix-cache-info"));
    assert_eq!(stuck.status(), 503);
    assert_eq!(info.status(), 200);
}

#[actix_web::test]
async fn the_other_addresses_answer() {
    let proxy = Proxy::over_stub("0");
    let info = proxy.get("/nix-cache-info").await;
    assert_eq!(info.headers()["server"], "LosOS-GHCR-Cache/2");
    assert!(info.text().await.expect("text").contains("Priority: 45"));
    assert_eq!(proxy.get("/").await.headers()["location"], "/stats");
    assert_eq!(proxy.get("/nope").await.status(), 404);
}

#[actix_web::test]
async fn clients_asking_for_one_path_share_one_lookup() {
    let proxy = Proxy::over_stub("1");
    let path = Stub::nar_path();
    let ask = || proxy.get(&path);
    let answers = tokio::join!(ask(), ask(), ask(), ask());
    for answer in [answers.0, answers.1, answers.2, answers.3] {
        assert_eq!(answer.status(), 302);
    }
    let totals = proxy.stats().await;
    assert!(totals.contains(r#""nar_hit":4"#), "{totals}");
    // One for the artifact and one for the NAR's address.
    assert!(totals.contains(r#""pull_ok":2"#), "{totals}");
}

#[actix_web::test]
async fn the_page_comes_from_its_folder_and_from_nowhere_else() {
    let proxy = Proxy::over_stub("0");
    let page = proxy.get("/stats").await;
    assert_eq!(page.headers()["cache-control"], "no-cache");
    assert_eq!(page.text().await.expect("text"), "the page");
    let script = proxy.get("/stats/assets/page-1.js").await;
    assert_eq!(
        script.headers()["content-type"],
        "text/javascript; charset=utf-8"
    );
    let keep = script.headers()["cache-control"].to_str().expect("text");
    assert!(keep.contains("immutable"), "{keep}");
    assert_eq!(script.text().await.expect("text"), "plain");
    for outside in [
        "/stats/assets/page-1.js.gz",
        "/stats/../x",
        "/stats/%2e%2e/x",
    ] {
        assert_eq!(proxy.get(outside).await.status(), 404, "{outside}");
    }
}

#[actix_web::test]
async fn the_last_hour_shows_lookups_and_not_health_checks() {
    let proxy = Proxy::over_stub("0");
    proxy.get("/nix-cache-info").await;
    proxy.get(&Stub::narinfo_path()).await;
    proxy.get(&format!("/{}.narinfo", Stub::broken())).await;
    let totals = proxy.stats().await;
    assert!(totals.contains(r#""minutes":[[2,1]]"#), "{totals}");
}
