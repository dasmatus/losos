use super::*;

mod cursors;

/// Two rooms joined the way a box joins another's document: `down`
/// is a peer of `up` with `access`, and `up` is a peer of `down` with
/// write access (the copy takes whatever the owner sends).
pub(crate) struct Link {
    up_peer: PeerId,
    down_peer: PeerId,
    up_rx: mpsc::Receiver<Vec<u8>>,
    down_rx: mpsc::Receiver<Vec<u8>>,
}

pub(crate) fn link(up: &Room, down: &Room, access: Access) -> Link {
    let (up_peer, up_rx) = up.join(access);
    let (down_peer, down_rx) = down.join(Access::Write);
    Link {
        up_peer,
        down_peer,
        up_rx,
        down_rx,
    }
}

/// Carry messages both ways until nothing is left in flight.
pub(crate) fn pump(links: &mut [(&Room, &Room, &mut Link)]) {
    loop {
        let mut moved = false;
        for (up, down, l) in links.iter_mut() {
            while let Ok(m) = l.up_rx.try_recv() {
                // What `up` sends to its peer arrives at `down`.
                let _ = down.receive(l.down_peer, &m);
                moved = true;
            }
            while let Ok(m) = l.down_rx.try_recv() {
                let _ = up.receive(l.up_peer, &m);
                moved = true;
            }
        }
        if !moved {
            return;
        }
    }
}

fn type_at_end(room: &Room, s: &str) {
    let t = room.text();
    room.replace_text(&format!("{t}{s}"));
}

#[test]
fn three_editors_on_two_boxes_converge() {
    let a = Room::from_text("# Notes\n");
    let b = Room::new();
    let alice = Room::new();
    let bob = Room::new();
    let mut ab = link(&a, &b, Access::Write);
    let mut a_alice = link(&a, &alice, Access::Write);
    let mut b_bob = link(&b, &bob, Access::Write);
    pump(&mut [
        (&a, &b, &mut ab),
        (&a, &alice, &mut a_alice),
        (&b, &bob, &mut b_bob),
    ]);
    assert_eq!(bob.text(), "# Notes\n");

    type_at_end(&alice, "from alice\n");
    type_at_end(&bob, "from bob\n");
    pump(&mut [
        (&a, &b, &mut ab),
        (&a, &alice, &mut a_alice),
        (&b, &bob, &mut b_bob),
    ]);
    for r in [&a, &b, &alice, &bob] {
        assert_eq!(r.text(), a.text());
    }
    assert!(a.text().contains("from alice\n") && a.text().contains("from bob\n"));
}

#[test]
fn edits_made_apart_merge_when_the_boxes_meet_again() {
    let a = Room::from_text("one\ntwo\nthree\n");
    let b = Room::new();
    let mut ab = link(&a, &b, Access::Write);
    pump(&mut [(&a, &b, &mut ab)]);
    // The link goes down.
    a.leave(ab.up_peer);
    b.leave(ab.down_peer);
    drop(ab);
    a.replace_text("ONE\ntwo\nthree\n");
    b.replace_text("one\ntwo\nTHREE\n");
    // Both kept their copy and come back with what they did.
    let state = b.encode_state();
    let b = Room::from_state(&state).expect("saved state loads");
    let mut ab = link(&a, &b, Access::Write);
    pump(&mut [(&a, &b, &mut ab)]);
    assert_eq!(a.text(), "ONE\ntwo\nTHREE\n");
    assert_eq!(b.text(), a.text());
}

#[test]
fn a_read_only_box_cannot_change_the_owners_text() {
    let a = Room::from_text("hands off\n");
    let b = Room::new();
    let mut ab = link(&a, &b, Access::Read);
    pump(&mut [(&a, &b, &mut ab)]);
    assert_eq!(b.text(), "hands off\n");
    b.replace_text("vandalised\n");
    pump(&mut [(&a, &b, &mut ab)]);
    assert_eq!(a.text(), "hands off\n");
    // And it still gets the owner's edits.
    a.replace_text("hands off\nstill\n");
    pump(&mut [(&a, &b, &mut ab)]);
    assert!(b.text().contains("still"));
}
