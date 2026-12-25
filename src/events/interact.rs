//! A right click on a ripe crop: the player breaks it, as if by hand, so that protection
//! plugins, adventure mode, drops and Fortune work as for any break.

use std::sync::Arc;

use soulshale_plugin::event::{Event, InteractEvent};
use soulshale_plugin::services::{self, Action};
use soulshale_plugin::{
    BlockPos, BlockState, Ctx, Owner, Result, Uuid, World, WorldHandle, abi, scheduler,
};

use crate::config::Settings;
use crate::logic::pending::Spot;
use crate::permissions as node;
use crate::state::{State, lock, spot};
use crate::{texts, tool};

/// Ticks a claimed crop waits for its break, which runs at the player's next tick.
const CLAIM_TICKS: u64 = 5;

pub fn on_interact(state: &Arc<State>, ctx: &Ctx<'_>, e: &mut InteractEvent<'_>) -> Result<()> {
    use abi::events::{click_part, interact};
    if e.action() != interact::USE_ON_BLOCK || e.refused() & u64::from(click_part::BLOCK) != 0 {
        return Ok(());
    }
    if state.table().ripe(BlockState(e.state())).is_none() {
        return Ok(());
    }
    let at = spot(e.world(), e.pos());
    // While a harvest runs, further clicks do nothing: no second break, no block placed
    // where the crop was.
    if lock(&state.clicks).owner(at).is_some() {
        state.click_taken(e.player());
        e.cancel();
        return Ok(());
    }
    let player = e.player();
    let settings = state.settings();
    if e.hand() != abi::hand::MAIN || !may_harvest(state, ctx, &settings, player, e)? {
        return Ok(());
    }
    state.click_taken(player);
    let Some(ticket) = lock(&state.clicks).claim(at, player.to_u128()) else {
        e.cancel();
        return Ok(());
    };
    e.cancel();
    break_later(state, e.world(), at, ticket, player, e.pos())
}

/// After a click that was a harvest the client still asks to use the item in the air, which
/// would throw the pearl or pour the bucket in that hand. That use is refused.
pub fn swallow_use(state: &State, e: &mut InteractEvent<'_>) {
    if e.action() == abi::events::interact::USE_ITEM && state.took_click(e.player()) {
        e.cancel();
    }
}

/// Lets the player break the crop. Not from within the click, where the server refuses that,
/// but from a task of the world right after it.
fn break_later(
    state: &Arc<State>,
    world: WorldHandle,
    at: Spot,
    ticket: u64,
    player: Uuid,
    pos: BlockPos,
) -> Result<()> {
    scheduler::run_on(Owner::World(world), 0, move |ctx| {
        let broke = soulshale_plugin::Action::break_block().pos(pos);
        ctx.entity(player).act(&broke).map(drop)
    })?;
    let state = Arc::clone(state);
    scheduler::run_on(Owner::World(world), CLAIM_TICKS, move |_| {
        lock(&state.clicks).expire(at, ticket);
        Ok(())
    })?;
    Ok(())
}

fn may_harvest(
    state: &State,
    ctx: &Ctx<'_>,
    settings: &Settings,
    player: Uuid,
    e: &InteractEvent<'_>,
) -> Result<bool> {
    use abi::game_mode;
    if !settings.right_click_harvest.enabled
        || !node::may_use(player, node::HARVEST)
        || state.saved(ctx, player)?.off
    {
        return Ok(false);
    }
    let mode = ctx.player(player).game_mode()?;
    if mode == i64::from(game_mode::SPECTATOR) || mode == i64::from(game_mode::ADVENTURE) {
        return Ok(false);
    }
    let wears = settings.tools.durability.harvest_uses_durability;
    let needs = settings.right_click_harvest.require_tool;
    if let Err(unfit) = tool::check(ctx, settings, player, needs, wears)? {
        if state.may_hint(player) {
            texts::hint(settings, player, unfit.message());
        }
        return Ok(false);
    }
    services::may(Some(player), Action::Break, World(e.world()), e.pos())
}
