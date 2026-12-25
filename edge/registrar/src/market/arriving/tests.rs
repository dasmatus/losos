use super::*;

fn waiting(id: &str) -> Upload {
    Upload::build()
        .id(id.to_string())
        .owner("buyer-box".to_string())
        .name("mine".to_string())
        .ticket(Some("cd".repeat(32)))
        .token("ab".repeat(32))
        .created_at(0)
        .size(None)
        .virtual_size(None)
        .efi(true)
        .done()
}

fn keep(state: &mut MarketState, upload: &Upload) {
    state.uploads.insert(upload.id().clone(), upload.clone());
}

#[test]
fn an_upload_goes_once_its_ticket_lapses_and_a_stored_one_stays() {
    let arriving = Arriving::default();
    let mut state = MarketState::default();
    keep(&mut state, &waiting("upl_1"));
    let mut stored = waiting("upl_2");
    stored.set_size(Some(1));
    keep(&mut state, &stored);
    assert_eq!(arriving.sweep(&mut state, 10), Vec::<String>::new());
    let lapsed = crate::vms::UPLOAD_TICKET_SECS;
    assert_eq!(arriving.sweep(&mut state, lapsed), ["upl_1"]);
    assert_eq!(
        arriving.sweep(&mut state, u64::MAX / 2),
        Vec::<String>::new()
    );
    assert!(state.uploads.contains_key("upl_2"));
}

#[test]
fn an_upload_still_arriving_outlives_its_ticket() {
    let arriving = Arriving::default();
    let mut state = MarketState::default();
    let upload = waiting("upl_1");
    keep(&mut state, &upload);
    let lapsed = crate::vms::UPLOAD_TICKET_SECS;
    let first = arriving.receive(&upload);
    // A second request with the same ticket is refused and goes away.
    drop(arriving.receive(&upload));
    assert_eq!(arriving.sweep(&mut state, lapsed), Vec::<String>::new());
    drop(first);
    assert_eq!(arriving.sweep(&mut state, lapsed), ["upl_1"]);
}
