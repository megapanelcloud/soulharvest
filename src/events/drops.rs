//! Follows the items a crop that will be planted again dropped: its seed is taken from them
//! when it is planted. The drops themselves are left alone, so plugins that collect or move
//! them see all of them.

use soulshale_plugin::BlockState;
use soulshale_plugin::event::{BlockDropEvent, MergeEvent};

use crate::state::{State, lock, spot};

pub fn remember(state: &State, e: &BlockDropEvent<'_>) {
    if state.table().ripe(BlockState(e.state())).is_none() {
        return;
    }
    let items = e.entities().iter().map(|id| id.to_u128()).collect();
    lock(&state.plans).dropped(spot(e.world(), e.pos()), e.player().to_u128(), items);
}

/// One item stack goes into another: what was in the first may now lie in the second.
pub fn follow(state: &State, e: &MergeEvent<'_>) {
    lock(&state.plans).merged(e.entity().to_u128(), e.target().to_u128());
}
