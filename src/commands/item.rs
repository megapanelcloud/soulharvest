//! Handing out the plugin's scythe.

use soulshale_plugin::{Ctx, Invocation, Owner, Player, Result, Sender, Uuid, scheduler};

use super::reply;
use crate::config::Settings;
use crate::logic::rules::{duration, remaining};
use crate::permissions as node;
use crate::state::{State, now};
use crate::texts::{self, Tone, value};
use crate::tool;

/// Gives the scythe on the target's own owner: it may be in another world than the sender.
fn hand_over(settings: &Settings, target: Uuid) -> Result<()> {
    // Made here, so that a broken setting fails the command before anyone is told anything.
    let stack = tool::scythe(settings, target)?;
    scheduler::run_on(Owner::of_entity(target), 0, move |ctx| {
        ctx.player(target).give(&stack)
    })?;
    Ok(())
}

/// `/scythe-item`: one for the player who asks.
pub fn own(state: &State, ctx: &Ctx<'_>, inv: &Invocation<'_>) -> Result<()> {
    let Sender::Player(player) = inv.sender() else {
        return reply(state, inv, Tone::Bad, "error.players_only", &[]);
    };
    give(state, ctx, inv, player)
}

/// `/scythe-item <player>`: one for somebody else.
pub fn other(state: &State, ctx: &Ctx<'_>, inv: &Invocation<'_>) -> Result<()> {
    let Some(&target) = inv.players("player").first() else {
        return reply(state, inv, Tone::Bad, "error.no_player", &[]);
    };
    give(state, ctx, inv, target)
}

fn give(state: &State, ctx: &Ctx<'_>, inv: &Invocation<'_>, target: Uuid) -> Result<()> {
    let settings = state.settings();
    if !settings.tools.custom_item.enabled {
        return reply(state, inv, Tone::Bad, "error.no_item", &[]);
    }
    // The console and holders of the bypass never wait.
    let sender = match inv.sender() {
        Sender::Player(sender) => Some(sender),
        _ => None,
    };
    let waits = sender.filter(|&s| !node::has(s, node::NO_COOLDOWN));
    let cooldown = settings.tools.custom_item.command_cooldown_seconds;
    if let Some(sender) = waits {
        let last = state.saved(ctx, sender)?.scythe_at;
        let left = remaining(last, now(), cooldown);
        if left > 0 {
            return reply(state, inv, Tone::Bad, "error.cooldown", &[duration(left)]);
        }
    }
    hand_over(&settings, target)?;
    if let Some(sender) = waits
        && cooldown > 0
    {
        state.set_scythe_at(ctx, sender, now())?;
    }
    if sender.is_some_and(|s| s.to_u128() == target.to_u128()) {
        return reply(state, inv, Tone::Good, "item.obtained", &[]);
    }
    let from = match sender {
        Some(sender) => Player::new(sender).name()?,
        None => "Server".to_owned(),
    };
    let from = value(&settings, from);
    texts::tell(&settings, target, Tone::Good, "item.received", [from]);
    let to = Player::new(target).name()?;
    reply(state, inv, Tone::Good, "item.given", &[to])
}
