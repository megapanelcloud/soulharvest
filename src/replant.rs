//! Plants a crop again a few ticks after its break. The seed is only taken then, from what the
//! break dropped or else from the inventory, so a server that stops in between loses none.

use std::sync::Arc;

use soulshale_plugin::{
    BlockPos, BlockState, Ctx, ErrorCode, ItemStack, Key, Owner, Result, Uuid, WorldHandle, abi,
    scheduler,
};

use crate::config::Settings;
use crate::feedback::{self, Moment};
use crate::logic::pending::Plan;
use crate::state::{State, lock};
use crate::table::Young;
use crate::{texts, tool};

pub fn later(
    state: &Arc<State>,
    world: WorldHandle,
    pos: BlockPos,
    plan: u64,
    delay: u64,
) -> Result<()> {
    let state = Arc::clone(state);
    scheduler::run_on(Owner::World(world), delay, move |ctx| {
        run(&state, ctx, world, pos, plan)
    })?;
    Ok(())
}

fn run(state: &State, ctx: &Ctx<'_>, world: WorldHandle, pos: BlockPos, plan: u64) -> Result<()> {
    let Some(plan) = lock(&state.plans).take(plan) else {
        return Ok(());
    };
    let settings = state.settings();
    if plant(state, ctx, &settings, world, pos, &plan)? {
        feedback::play(ctx, &settings, world, pos, plan.crop, Moment::Replant);
    }
    Ok(())
}

/// Whether the crop is planted now.
fn plant(
    state: &State,
    ctx: &Ctx<'_>,
    settings: &Settings,
    world: WorldHandle,
    pos: BlockPos,
    plan: &Plan<Young>,
) -> Result<bool> {
    let table = state.table();
    let level = ctx.world(world);
    let young = plan.crop;
    let (below, support) = young.support(pos);
    // Somebody may have built or poured something here by now, or trampled the farmland. A
    // chunk that was unloaded in the meantime is left alone as well, before a seed is taken.
    let (Some(at), Some(holder)) = (loaded(level.block(pos))?, loaded(level.block(below))?) else {
        return Ok(false);
    };
    if !table.is_air(at) || !table.holds(support, holder) {
        return Ok(false);
    }
    let player = Uuid::from_u128(plan.player);
    let mode = ctx.player(player).game_mode().ok();
    let creative = mode == Some(i64::from(abi::game_mode::CREATIVE));
    let here = ctx
        .entity(player)
        .location()
        .is_ok_and(|l| l.world.index == world.index && l.world.generation == world.generation);
    let wears = settings.tools.durability.replant_uses_durability;
    if wears {
        if !here {
            return Ok(false);
        }
        let needs = settings.auto_replant.require_tool;
        if let Err(unfit) = tool::check(ctx, settings, player, needs, wears)? {
            if state.may_hint(player) {
                texts::hint(settings, player, unfit.message());
            }
            return Ok(false);
        }
    }
    let pays = settings.auto_replant.require_seeds && !creative;
    let Some(seed) = table.seed(young.crop) else {
        return Ok(false);
    };
    let drops = plan.drops.as_deref().unwrap_or_default();
    if pays && !(take_dropped(ctx, drops, seed)? || (here && take_seed(ctx, player, seed)?)) {
        if here && state.may_hint(player) {
            texts::hint(settings, player, "seeds.none");
        }
        return Ok(false);
    }
    let planted = level.set_block(pos, young.state);
    if !matches!(planted, Ok(true)) {
        if pays {
            give_back(ctx, world, pos, young)?;
        }
        return planted;
    }
    if wears {
        tool::wear(ctx, world, player, creative)?;
    }
    Ok(true)
}

/// The block state that was read, or `None` where the chunk is not loaded.
fn loaded(read: Result<BlockState>) -> Result<Option<BlockState>> {
    match read {
        Ok(state) => Ok(Some(state)),
        Err(e) if e.code() == ErrorCode::NotLoaded => Ok(None),
        Err(e) => Err(e),
    }
}

/// Takes one plain seed from the items the break dropped, as far as they still lie there.
fn take_dropped(ctx: &Ctx<'_>, drops: &[u128], seed: Key) -> Result<bool> {
    let plain = ItemStack::new(seed, 1)?;
    for &id in drops {
        let item = ctx.entity(Uuid::from_u128(id));
        // An item that was picked up, collected or merged away is gone.
        let Ok(stack) = item.slot("contents") else {
            continue;
        };
        if stack.is_empty() || !stack.same(&plain)? {
            continue;
        }
        let left = stack.count()?.saturating_sub(1);
        if left == 0 {
            item.remove()?;
        } else {
            stack.set_count(left)?;
            item.set_slot("contents", &stack)?;
        }
        return Ok(true);
    }
    Ok(false)
}

/// Takes one plain seed from the inventory or the off hand.
fn take_seed(ctx: &Ctx<'_>, player: Uuid, seed: Key) -> Result<bool> {
    let entity = ctx.entity(player);
    let plain = ItemStack::new(seed, 1)?;
    let slots = (0..36)
        .map(|n| format!("container.{n}"))
        .chain(["weapon.offhand".to_owned()]);
    for slot in slots {
        let stack = entity.slot(&slot)?;
        if !stack.is_empty() && stack.same(&plain)? {
            stack.set_count(stack.count()?.saturating_sub(1))?;
            entity.set_slot(&slot, &stack)?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Drops a seed that was taken for a crop the server did not set.
fn give_back(ctx: &Ctx<'_>, world: WorldHandle, pos: BlockPos, young: Young) -> Result<()> {
    let nbt = format!(
        "{{Item:{{id:\"{}\",count:1}},PickupDelay:10s}}",
        young.crop.seed()
    );
    let item = Key::of("minecraft:item")?;
    ctx.world(world)
        .spawn(item, feedback::center(pos), 0.0, 0.0, &nbt)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unloaded_chunk_is_no_error() {
        let read = |code: ErrorCode| loaded(Err(code.into()));
        assert!(matches!(read(ErrorCode::NotLoaded), Ok(None)));
        assert!(read(ErrorCode::WrongOwner).is_err());
        assert!(matches!(loaded(Ok(BlockState(1))), Ok(Some(BlockState(1)))));
    }
}
