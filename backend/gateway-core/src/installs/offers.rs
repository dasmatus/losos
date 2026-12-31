//! The boxes that answered, and for how long an answer stands.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use losos_states::State;
use serde_json::{json, Value};

use super::{Image, Offer};

/// For how many seconds an answer stands.
enum Stands {
    /// Two rounds of DISCOVER may get lost.
    Ready = 15 * 60,
    /// A box that builds the image itself needs a while.
    Preparing = 3 * 60 * 60,
}

/// Each box's last answer. Kept in memory alone: after a restart the next
/// DISCOVER brings them back.
#[derive(Debug, Default)]
pub struct Offers(BTreeMap<String, (Offer, u64)>);

impl Offers {
    /// Take the answer of the box `name`.
    ///
    /// # Errors
    /// With the sentence for the box, when its image cannot go into a boot
    /// script.
    pub fn take(&mut self, name: &str, offer: Offer, now: u64) -> Result<(), &'static str> {
        if offer
            .image()
            .as_ref()
            .is_some_and(|image| !image.is_plain())
        {
            return Err("this edge cannot boot a PC from that image");
        }
        self.0.insert(name.into(), (offer, now));
        Ok(())
    }

    fn standing(&self, now: u64) -> impl Iterator<Item = (&String, &Offer)> {
        self.0.iter().filter_map(move |(name, (offer, at))| {
            let stands = match offer.image() {
                Some(_) => Stands::Ready,
                None => Stands::Preparing,
            };
            (now.saturating_sub(*at) <= stands as u64).then_some((name, offer))
        })
    }

    /// Whether any box answered lately.
    #[must_use]
    pub fn any(&self, now: u64) -> bool {
        self.standing(now).next().is_some()
    }

    /// A box with an image ready.
    #[must_use]
    pub fn first(&self, now: u64) -> Option<&str> {
        let ready = |(_, offer): &(&String, &Offer)| offer.image().is_some();
        self.standing(now)
            .find(ready)
            .map(|(name, _)| name.as_str())
    }

    /// What the box `name` offers, once its image is ready.
    #[must_use]
    pub fn ready(&self, name: &str, now: u64) -> Option<(&Image, &Offer)> {
        let (_, offer) = self.standing(now).find(|(of, _)| *of == name)?;
        offer.image().as_ref().map(|image| (image, offer))
    }

    /// Whether the box `name` answered lately, ready or not.
    #[must_use]
    pub fn has(&self, name: &str, now: u64) -> bool {
        self.standing(now).any(|(of, _)| of == name)
    }

    /// The answers as the page lists them.
    #[must_use]
    pub fn rows(&self, now: u64) -> Vec<Value> {
        let row = |(name, offer): (&String, &Offer)| {
            let state = match offer.image() {
                Some(_) => State::Ready,
                None => State::Preparing,
            };
            json!({ "name": name, "state": state.as_str() })
        };
        self.standing(now).map(row).collect()
    }
}
