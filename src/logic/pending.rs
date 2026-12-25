//! What is under way: right-click harvests whose break the server has not run yet, and crops
//! that wait to be planted again. One harvest per block at a time keeps several clicks from
//! breaking the young crop, and each plan is taken exactly once.

use std::collections::HashMap;

/// A block of a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spot {
    pub world: u64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Spot {
    fn same_place(self, other: Spot) -> bool {
        (self.x, self.y, self.z) == (other.x, other.y, other.z)
    }
}

/// Right-click harvests that wait for their break.
#[derive(Debug, Default)]
pub struct Clicks {
    next: u64,
    by_spot: HashMap<Spot, (u128, u64)>,
}

impl Clicks {
    /// Claims a block for a player's harvest; `None` while somebody's harvest runs there.
    pub fn claim(&mut self, spot: Spot, player: u128) -> Option<u64> {
        if self.by_spot.contains_key(&spot) {
            return None;
        }
        self.next += 1;
        self.by_spot.insert(spot, (player, self.next));
        Some(self.next)
    }

    /// Whose harvest runs at a block.
    pub fn owner(&self, spot: Spot) -> Option<u128> {
        self.by_spot.get(&spot).map(|&(player, _)| player)
    }

    /// The claimed spot of a player's break at these coordinates, in any world: the server
    /// runs a queued break in the world the player is in by then.
    pub fn of(&self, player: u128, at: Spot) -> Option<Spot> {
        if self.by_spot.is_empty() {
            return None;
        }
        self.by_spot
            .iter()
            .find(|(spot, (p, _))| *p == player && spot.same_place(at))
            .map(|(spot, _)| *spot)
    }

    pub fn release(&mut self, spot: Spot) {
        self.by_spot.remove(&spot);
    }

    /// Releases a claim whose break never came, unless a newer one took the block.
    pub fn expire(&mut self, spot: Spot, ticket: u64) {
        if self.by_spot.get(&spot).is_some_and(|&(_, t)| t == ticket) {
            self.by_spot.remove(&spot);
        }
    }
}

/// A crop to plant again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan<T> {
    pub spot: Spot,
    pub player: u128,
    pub crop: T,
    /// Whether one seed was kept back from the drops.
    pub paid: bool,
}

/// The crops that wait.
#[derive(Debug)]
pub struct Plans<T> {
    next: u64,
    waiting: HashMap<u64, Plan<T>>,
}

impl<T> Default for Plans<T> {
    fn default() -> Self {
        Plans {
            next: 0,
            waiting: HashMap::new(),
        }
    }
}

impl<T: Copy> Plans<T> {
    pub fn add(&mut self, spot: Spot, player: u128, crop: T) -> u64 {
        self.next += 1;
        let plan = Plan {
            spot,
            player,
            crop,
            paid: false,
        };
        self.waiting.insert(self.next, plan);
        self.next
    }

    /// The newest unpaid plan for these drops.
    pub fn unpaid(&self, spot: Spot, player: u128) -> Option<(u64, T)> {
        self.waiting
            .iter()
            .filter(|(_, p)| !p.paid && p.spot == spot && p.player == player)
            .max_by_key(|(id, _)| **id)
            .map(|(id, p)| (*id, p.crop))
    }

    pub fn pay(&mut self, id: u64) {
        if let Some(plan) = self.waiting.get_mut(&id) {
            plan.paid = true;
        }
    }

    /// Takes a plan out: whoever gets it plants or gives the seed back.
    pub fn take(&mut self, id: u64) -> Option<Plan<T>> {
        self.waiting.remove(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPOT: Spot = Spot {
        world: 1,
        x: 2,
        y: 3,
        z: 4,
    };

    #[test]
    fn one_harvest_per_block() {
        let mut clicks = Clicks::default();
        let ticket = clicks.claim(SPOT, 7).unwrap();
        assert_eq!(clicks.claim(SPOT, 7), None);
        assert_eq!(clicks.claim(SPOT, 8), None);
        assert_eq!(clicks.owner(SPOT), Some(7));
        clicks.release(SPOT);
        let newer = clicks.claim(SPOT, 8).unwrap();
        clicks.expire(SPOT, ticket);
        assert_eq!(clicks.owner(SPOT), Some(8));
        clicks.expire(SPOT, newer);
        assert_eq!(clicks.owner(SPOT), None);
    }

    #[test]
    fn a_break_in_another_world_is_still_found() {
        let mut clicks = Clicks::default();
        clicks.claim(SPOT, 7).unwrap();
        let elsewhere = Spot { world: 2, ..SPOT };
        assert_eq!(clicks.of(7, elsewhere), Some(SPOT));
        assert_eq!(clicks.of(8, SPOT), None);
        assert_eq!(clicks.of(7, Spot { x: 9, ..SPOT }), None);
    }

    #[test]
    fn a_plan_is_paid_and_taken_once() {
        let mut plans = Plans::default();
        let id = plans.add(SPOT, 7, 'w');
        assert_eq!(plans.unpaid(SPOT, 8), None);
        assert_eq!(plans.unpaid(SPOT, 7), Some((id, 'w')));
        plans.pay(id);
        assert_eq!(plans.unpaid(SPOT, 7), None);
        assert!(plans.take(id).unwrap().paid);
        assert_eq!(plans.take(id), None);
    }
}
