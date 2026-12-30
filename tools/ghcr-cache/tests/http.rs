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
    let totals = proxy.stats().await;
    assert!(
        totals.contains(r#""narinfo_miss":1,"narinfo_error":1"#),
        "{totals}"
    );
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
    let page = proxy.get("/stats").await.text().await.expect("a page");
    assert!(page.contains("LosOS GHCR cache"));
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
