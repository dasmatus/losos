use super::*;
use crate::fake::FakeLosos;
use crate::model::RebuildState;
use crate::overrides::Overrides;

fn named(name: &str) -> FakeLosos {
    let mut f = FakeLosos::new();
    let text = HostName(name.to_string()).write_into(Overrides::shipped());
    f.config = text.lines().map(str::to_string).collect();
    f
}

fn settle(running: &str, published: &str, f: &mut FakeLosos) -> Option<HostName> {
    let seen = Sighting {
        running: running.to_string(),
        published: Some(published.to_string()),
        refused: None,
    };
    Clash(&seen).settle(f).unwrap()
}

#[test]
fn a_picked_name_that_clashes_is_drawn_again_and_rebuilt() {
    let mut f = named("calm-losos");
    let next = settle("calm-losos", "calm-losos2", &mut f).unwrap();
    assert!(next.is_picked() && next.0 != "calm-losos", "{next:?}");
    assert_eq!(HostName::read_from(&f.read_overrides().unwrap()), next);
    assert!(f
        .state
        .rebuild
        .as_ref()
        .is_some_and(|rb| rb.state == RebuildState::Building && rb.message.contains(&next.0)));
    assert_eq!(f.state.host_name_redrawn_at, Some(f.clock));
}

#[test]
fn a_name_is_drawn_again_at_most_once_a_day() {
    let mut f = named("calm-losos");
    f.state.host_name_redrawn_at = Some(f.clock - 3_600);
    assert_eq!(settle("calm-losos", "calm-losos2", &mut f), None);
    assert!(f.state.rebuild.is_none());
    f.state.host_name_redrawn_at = Some(f.clock - 86_400);
    assert!(settle("calm-losos", "calm-losos2", &mut f).is_some());
}

#[test]
fn a_chosen_stock_or_pending_name_is_kept() {
    let mut chosen = named("calm-losos");
    chosen.state.host_name_chosen = true;
    assert_eq!(settle("calm-losos", "calm-losos2", &mut chosen), None);
    let mut stock = named("losos");
    assert_eq!(settle("losos", "losos2", &mut stock), None);
    let mut typed = named("kitchen");
    assert_eq!(settle("kitchen", "kitchen2", &mut typed), None);
    let mut pending = named("quiet-losos");
    assert_eq!(settle("calm-losos", "calm-losos2", &mut pending), None);
    for f in [chosen, stock, typed, pending] {
        assert!(f.state.rebuild.is_none());
    }
}
