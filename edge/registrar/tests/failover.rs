//! Edge failover (`losos_registrar::failover`): a busy or late home's
//! passthrough names go to a paired, calm standby that holds its
//! certificate, and come back after five calm minutes.

use std::time::{Duration, Instant};

use losos_registrar::failover::{Failover, Hive};
use losos_registrar::TenantView;

fn view(id: &str, port: u16, tls: &[&str]) -> TenantView {
    TenantView::build()
        .id(id.into())
        .hostname(format!("{id}.edge.test"))
        .tunnel_port(port)
        .token(String::new())
        .llm_port(None)
        .tls(Some(tls.iter().map(|n| (*n).to_string()).collect()))
        .serve_port(None)
        .rented(Vec::new())
        .done()
}

fn hive(key: &str, standby: bool, peers: &[&str]) -> Hive {
    Hive::build()
        .key(key.into())
        .standby(standby)
        .peers(peers.iter().map(|p| (*p).to_string()).collect())
        .done()
}

fn boxes() -> Vec<TenantView> {
    vec![
        view("home", 7001, &["home.edge.test"]),
        view("spare", 7002, &["spare.edge.test", "home.edge.test"]),
    ]
}

async fn paired(f: &Failover, home_load: u32, at: Instant) {
    f.record("home", Some(home_load), Some(hive("H", false, &["S"])), at)
        .await;
    f.record("spare", Some(10), Some(hive("S", true, &["H"])), at)
        .await;
}

#[tokio::test]
async fn a_box_busy_for_a_minute_moves_to_its_standby() {
    let f = Failover::default();
    let t0 = Instant::now();
    paired(&f, 300, t0).await;
    let mut live = boxes();
    f.apply(&mut live, t0 + Duration::from_secs(30)).await;
    assert_eq!(live[0].serve_port(), None, "not busy long enough yet");
    assert_eq!(f.candidates("home").await, vec!["S".to_string()]);
    paired(&f, 300, t0 + Duration::from_secs(61)).await;
    f.apply(&mut live, t0 + Duration::from_secs(61)).await;
    assert_eq!(live[0].serve_port(), Some(7002));
    assert_eq!(live[1].serve_port(), None);
}

#[tokio::test]
async fn it_comes_back_only_after_five_calm_minutes() {
    let f = Failover::default();
    let t0 = Instant::now();
    paired(&f, 300, t0).await;
    let mut live = boxes();
    let at = |s| t0 + Duration::from_secs(s);
    paired(&f, 300, at(61)).await;
    f.apply(&mut live, at(61)).await;
    assert_eq!(live[0].serve_port(), Some(7002));
    paired(&f, 20, at(70)).await;
    paired(&f, 20, at(200)).await;
    f.apply(&mut live, at(200)).await;
    assert_eq!(live[0].serve_port(), Some(7002), "calm for 130 s only");
    paired(&f, 20, at(371)).await;
    f.apply(&mut live, at(371)).await;
    assert_eq!(live[0].serve_port(), None);
    assert_eq!(f.candidates("home").await, [] as [std::string::String; 0]);
}

#[tokio::test]
async fn a_late_home_moves_too() {
    let f = Failover::default();
    let t0 = Instant::now();
    paired(&f, 10, t0).await;
    let later = t0 + Duration::from_secs(90);
    f.record("spare", Some(10), Some(hive("S", true, &["H"])), later)
        .await;
    let mut live = boxes();
    f.apply(&mut live, later).await;
    assert_eq!(live[0].serve_port(), Some(7002));
}

#[tokio::test]
async fn no_standby_without_both_pairings_sharing_or_the_certificate() {
    let t0 = Instant::now();
    let busy = t0 + Duration::from_secs(61);
    let cases: [(Option<Hive>, &[&str]); 3] = [
        (Some(hive("S", true, &[])), &["home.edge.test"]),
        (Some(hive("S", false, &["H"])), &["home.edge.test"]),
        (Some(hive("S", true, &["H"])), &["spare.edge.test"]),
    ];
    for (spare, names) in cases {
        let f = Failover::default();
        for at in [t0, busy] {
            f.record("home", Some(300), Some(hive("H", false, &["S"])), at)
                .await;
            f.record("spare", Some(10), spare.clone(), at).await;
        }
        let mut live = vec![
            view("home", 7001, &["home.edge.test"]),
            view("spare", 7002, names),
        ];
        f.apply(&mut live, busy).await;
        assert_eq!(live[0].serve_port(), None);
    }
}

#[tokio::test]
async fn a_busy_standby_takes_no_one() {
    let f = Failover::default();
    let t0 = Instant::now();
    for at in [t0, t0 + Duration::from_secs(61)] {
        f.record("home", Some(300), Some(hive("H", false, &["S"])), at)
            .await;
        f.record("spare", Some(300), Some(hive("S", true, &["H"])), at)
            .await;
    }
    let mut live = boxes();
    f.apply(&mut live, t0 + Duration::from_secs(61)).await;
    assert_eq!(live[0].serve_port(), None);
}
