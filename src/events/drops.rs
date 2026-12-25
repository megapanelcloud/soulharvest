//! Keeps one seed back from the drops of a crop that will be planted again.

use std::sync::Arc;

use soulshale_plugin::event::BlockDropEvent;
use soulshale_plugin::{Ctx, ItemStack, Key, Result, abi};

use crate::state::{State, lock, spot};

pub fn keep_seed(state: &Arc<State>, ctx: &Ctx<'_>, e: &mut BlockDropEvent<'_>) -> Result<()> {
    let player = e.player();
    let at = spot(e.world(), e.pos());
    let Some((plan, young)) = lock(&state.plans).unpaid(at, player.to_u128()) else {
        return Ok(());
    };
    if !state.settings().auto_replant.require_seeds
        || ctx.player(player).game_mode()? == i64::from(abi::game_mode::CREATIVE)
    {
        return Ok(());
    }
    let Some(seed) = state.table().seed(young.crop) else {
        return Ok(());
    };
    if let Some(rest) = without_one(e, seed)? {
        let handles: Vec<abi::ItemStack> = rest.iter().map(ItemStack::handle).collect();
        e.set_drops(&handles);
        lock(&state.plans).pay(plan);
    }
    Ok(())
}

/// The drops less one plain seed; `None` when there is none among them.
fn without_one(e: &BlockDropEvent<'_>, seed: Key) -> Result<Option<Vec<ItemStack>>> {
    let plain = ItemStack::new(seed, 1)?;
    let mut rest = Vec::new();
    let mut taken = false;
    for drop in e.drops() {
        let stack = drop.to_owned()?;
        if !taken && !stack.is_empty() && stack.same(&plain)? {
            taken = true;
            let left = stack.count()?.saturating_sub(1);
            if left == 0 {
                continue;
            }
            stack.set_count(left)?;
        }
        rest.push(stack);
    }
    Ok(taken.then_some(rest))
}
