use core::cell::Cell;

use losos_people_core::random::{NoRandom, Random};

use super::{Asks, Purpose};
use crate::counted::Counted;

/// Different bytes at each draw, for more draws than `Counted` has.
#[derive(Default)]
struct Draws(Cell<u64>);

impl Random for Draws {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        self.0.set(self.0.get() + 1);
        for (byte, drawn) in bytes.iter_mut().zip(self.0.get().to_le_bytes()) {
            *byte = drawn;
        }
        Ok(())
    }
}

#[test]
fn an_ask_is_taken_once_and_in_time() {
    let random = Counted::default();
    let mut asks = Asks::default();
    let token = asks
        .begin(Purpose::SignIn, "attic".into(), 100, &random)
        .unwrap();
    let link = Purpose::Link("eva".into());
    let late = asks
        .begin(link.clone(), "attic".into(), 100, &random)
        .unwrap();
    assert_ne!(token, late);
    assert_eq!(
        asks.take(&token, 101),
        Some((Purpose::SignIn, "attic".into()))
    );
    assert_eq!(asks.take(&token, 101), None);
    assert_eq!(asks.take(&late, 700), None);
}

#[test]
fn many_asks_push_out_the_oldest() {
    let random = Draws::default();
    let mut asks = Asks::default();
    let first = asks
        .begin(Purpose::SignIn, "attic".into(), 1, &random)
        .unwrap();
    for _ in 0..256 {
        asks.begin(Purpose::SignIn, "attic".into(), 2, &random)
            .unwrap();
    }
    assert_eq!(asks.take(&first, 3), None);
}
