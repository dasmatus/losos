use super::sync::tests::cmd_config_sync;
use super::*;
use crate::fake::FakeLosos;
use site::Doc;
mod grow_inert;
mod market_orders;
#[cfg(test)]
mod site;
#[cfg(test)]
mod unfinished_disk;
#[cfg(test)]
mod update_channel;
#[cfg(test)]
mod update_sync;

mod addresses;
mod ai_models;
mod clusters;
mod disks;
mod domains;
mod edge_document;
mod escrow;
mod joining;
mod local;
mod machines;
mod managed;
mod managed_lock;
mod mesh_config;
mod modes;
mod options;
mod orders;
mod refusals;
mod settings;
mod sharing;
mod sharing_locally;
mod sync;

// ── Pausing sharing while no edge answers (crate::edge::OutageClock::step) ──

/// A box sharing through an edge it has seen, with the rebuild that
/// turned sharing on finished.
fn sharing_fake() -> FakeLosos {
    let mut fake = FakeLosos::new();
    fake.state_mut().set_claimed(true);
    cmd_change(&mut fake, Mode::Mesh).unwrap();
    fake.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);
    fake.set_spawned(false);
    fake
}

fn sharing_line(fake: &FakeLosos) -> bool {
    let s = Overrides::new(&fake.config().join("\n")).settings();
    s.sharing_my_storage().on()
}

// ── The market ──────────────────────────────────────────────────────

fn market_fake() -> FakeLosos {
    let mut f = FakeLosos::new();
    f.market_routes_mut().insert(
        "GET /market/listings".to_string(),
        (200, r#"[{"id":"lst_1","kind":"storage"}]"#.to_string()),
    );
    f.market_routes_mut().insert(
        "POST /market/account".to_string(),
        (200, r#"{"seller_ready":false}"#.to_string()),
    );
    f
}

fn following() -> FakeLosos {
    let mut f = FakeLosos::new();
    f.set_upstream(Some(crate::config_repo::Upstream::new(
        "https://github.com/dasmatus/losos.git".into(),
        "main".into(),
    )));
    f
}
