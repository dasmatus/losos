//! The fake's side of the store's catalogues: a shelf is read on the spot
//! from recorded bodies, and an address with none did not answer.

use super::FakeLosos;
use crate::store::{OnBox, Shelf, Shown, Wire};

/// The recorded bodies as a wire, noting every address asked for.
pub(super) struct RecordedWire<'a>(&'a mut FakeLosos);

impl RecordedWire<'_> {
    /// Read `shelf` now, as a finished read of the box's would show it.
    pub(super) fn read(fake: &mut FakeLosos, shelf: &Shelf) -> Shown {
        let items = shelf
            .read(&mut RecordedWire(fake), &OnBox::skill_rules())
            .ok();
        Shown {
            failed: items.is_none(),
            items,
            ..Shown::default()
        }
    }
}

impl Wire for RecordedWire<'_> {
    fn get(&mut self, url: &str, _max_bytes: usize, _timeout_secs: u32) -> Result<String, String> {
        self.0.store_fetches.push(url.to_string());
        self.0
            .store_responses
            .get(url)
            .cloned()
            .ok_or_else(|| "the store catalogue did not answer".to_string())
    }
}
