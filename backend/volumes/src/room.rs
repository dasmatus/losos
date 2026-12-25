//! How much new data the boxes have room for once every piece is kept in
//! several copies, each on a box of its own.

use crate::state::About;

/// The free bytes of the boxes that take copies.
pub struct Room(pub Vec<u64>);

impl Room {
    /// The boxes that can hold copies of one volume, picked as a new one
    /// picks them: `me` first, sharing or not, then the roomiest that share
    /// their storage and are paired with every box before them.
    pub fn together<'a>(me: &'a About, others: impl Iterator<Item = &'a About>) -> Self {
        let mut others: Vec<&About> = others.collect();
        others.sort_by_key(|about| (std::cmp::Reverse(about.free), &about.name));
        let mut group = vec![me];
        for about in others {
            if about.shares && group.iter().all(|one| one.paired_with(about)) {
                group.push(about);
            }
        }
        Self(group.into_iter().map(|about| about.free).collect())
    }

    /// The most new data that fits in `copies` copies. One roomy box cannot
    /// make up for the others, since it never holds two copies of a piece:
    /// so the largest boxes are left out in turn, and the tightest counts.
    #[must_use]
    pub fn for_copies(&self, copies: usize) -> u64 {
        if copies == 0 || self.0.len() < copies {
            return 0;
        }
        let mut free = self.0.clone();
        free.sort_unstable_by(|one, two| two.cmp(one));
        let fits = (0..copies).map(|full| {
            let rest: u128 = free[full..].iter().copied().map(u128::from).sum();
            rest / (copies - full) as u128
        });
        let least = fits.min().unwrap_or(0);
        u64::try_from(least).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::Room;
    use crate::state::About;

    fn about(name: &str, peers: &[&str], free: u64) -> About {
        About {
            name: name.into(),
            peers: peers.iter().map(|peer| (*peer).to_string()).collect(),
            shares: true,
            free,
            used: 0,
        }
    }

    #[test]
    fn boxes_not_paired_with_each_other_do_not_add_up() {
        let alpha = about("alpha", &["beta", "gamma"], 50);
        let beta = about("beta", &["alpha"], 90);
        let gamma = about("gamma", &["alpha"], 70);
        assert_eq!(
            Room::together(&alpha, [&gamma, &beta].into_iter()).0,
            [50, 90]
        );

        let beta = about("beta", &["alpha", "gamma"], 90);
        let gamma = about("gamma", &["alpha", "beta"], 70);
        let all = Room::together(&alpha, [&gamma, &beta].into_iter());
        assert_eq!(all.0, [50, 90, 70]);

        let keeps = About {
            shares: false,
            ..gamma
        };
        assert_eq!(
            Room::together(&alpha, [&beta, &keeps].into_iter()).0,
            [50, 90]
        );
        // A volume made on a box that does not share still has a copy there.
        let gamma = Room::together(&keeps, [&alpha, &beta].into_iter());
        assert_eq!(gamma.0, [70, 90, 50]);
    }

    #[test]
    fn copies_never_share_a_box() {
        assert_eq!(Room(vec![100, 100, 100]).for_copies(3), 100);
        assert_eq!(Room(vec![900, 100, 50]).for_copies(3), 50, "the smallest");
        assert_eq!(Room(vec![900, 100, 50]).for_copies(2), 150);
        assert_eq!(Room(vec![100; 4]).for_copies(2), 200);
        assert_eq!(Room(vec![70, 30]).for_copies(1), 100);
    }

    #[test]
    fn too_few_boxes_have_no_room() {
        assert_eq!(Room(vec![100, 100]).for_copies(3), 0);
        assert_eq!(Room(vec![]).for_copies(0), 0);
    }
}
