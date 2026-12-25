//! Breaks of ripe crops, by right click or by hand.

use std::sync::Arc;

use soulshale_plugin::event::{Event, PlayerBlockEvent};
use soulshale_plugin::services::{self, Action};
use soulshale_plugin::{BlockState, Ctx, Result, World, abi};

use crate::config::Settings;
use crate::feedback::{self, Moment};
use crate::permissions as node;
use crate::state::{State, lock, spot};
use crate::table::Young;
use crate::{replant, texts, tool};

/// Refuses the break of a right-click harvest when what the click saw no longer holds: the
/// crop is not ripe any more, the player changed worlds or put the tool away.
pub fn guard(state: &Arc<State>, ctx: &Ctx<'_>, e: &mut PlayerBlockEvent<'_>) -> Result<()> {
    let player = e.player();
    let at = spot(e.world(), e.pos());
    let Some(claimed) = lock(&state.clicks).of(player.to_u128(), at) else {
        return Ok(());
    };
    let ripe = state.table().ripe(BlockState(e.state())).is_some();
    let settings = state.settings();
    let fit = tool::check(
        ctx,
        &settings,
        player,
        settings.right_click_harvest.require_tool,
        settings.tools.durability.harvest_uses_durability,
    )?;
    if claimed != at || !ripe || fit.is_err() {
        e.cancel();
        lock(&state.clicks).release(claimed);
    }
    Ok(())
}

pub fn broken(state: &Arc<State>, ctx: &Ctx<'_>, e: &mut PlayerBlockEvent<'_>) -> Result<()> {
    let player = e.player();
    let at = spot(e.world(), e.pos());
    let clicked = {
        let mut clicks = lock(&state.clicks);
        let claimed = clicks.of(player.to_u128(), at);
        if let Some(claimed) = claimed {
            clicks.release(claimed);
        }
        claimed.is_some()
    };
    let Some(young) = state.table().ripe(BlockState(e.state())) else {
        return Ok(());
    };
    let settings = state.settings();
    let creative = ctx.player(player).game_mode()? == i64::from(abi::game_mode::CREATIVE);
    if clicked {
        feedback::play(ctx, &settings, e.world(), e.pos(), young, Moment::Harvest);
        if settings.tools.durability.harvest_uses_durability {
            tool::wear(ctx, e.world(), player, creative)?;
        }
    }
    if !may_replant(state, ctx, &settings, young, e)? {
        return Ok(());
    }
    let plan = lock(&state.plans).add(at, player.to_u128(), young);
    replant::later(
        state,
        e.world(),
        e.pos(),
        plan,
        settings.auto_replant.delay_ticks,
    )
}

fn may_replant(
    state: &State,
    ctx: &Ctx<'_>,
    settings: &Settings,
    young: Young,
    e: &PlayerBlockEvent<'_>,
) -> Result<bool> {
    let player = e.player();
    if !settings.auto_replant.enabled
        || !node::may_use(player, node::REPLANT)
        || state.saved(ctx, player)?.off
        || ctx.entity(player).sneaking()?
        || state.table().seed(young.crop).is_none()
    {
        return Ok(false);
    }
    let needs = settings.auto_replant.require_tool;
    let wears = settings.tools.durability.replant_uses_durability;
    if let Err(unfit) = tool::check(ctx, settings, player, needs, wears)? {
        if state.may_hint(player) {
            texts::hint(settings, player, unfit.message());
        }
        return Ok(false);
    }
    services::may(Some(player), Action::Place, World(e.world()), e.pos())
}
