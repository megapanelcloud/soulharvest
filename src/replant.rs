//! Plants a crop again a few ticks after its break. Every plan ends here exactly once: the crop
//! is planted, or the seed that was kept back from the drops is dropped after all.

use std::sync::Arc;

use soulshale_plugin::{
    BlockPos, Ctx, ItemStack, Key, Owner, Result, Uuid, WorldHandle, abi, scheduler,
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
    let planted = plant(state, ctx, &settings, world, pos, plan);
    match planted {
        Ok(true) => feedback::play(ctx, &settings, world, pos, plan.crop, Moment::Replant),
        _ if plan.paid => give_back(state, ctx, world, pos, plan.crop)?,
        _ => {}
    }
    planted.map(drop)
}

/// Whether the crop is planted now.
fn plant(
    state: &State,
    ctx: &Ctx<'_>,
    settings: &Settings,
    world: WorldHandle,
    pos: BlockPos,
    plan: Plan<Young>,
) -> Result<bool> {
    let table = state.table();
    let level = ctx.world(world);
    let young = plan.crop;
    let (below, support) = young.support(pos);
    // Somebody may have built or poured something here by now, or trampled the farmland.
    if !table.is_air(level.block(pos)?) || !table.holds(support, level.block(below)?) {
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
    let pays = settings.auto_replant.require_seeds && !plan.paid && !creative;
    let Some(seed) = table.seed(young.crop) else {
        return Ok(false);
    };
    if pays && !(here && take_seed(ctx, player, seed)?) {
        if here && state.may_hint(player) {
            texts::hint(settings, player, "seeds.none");
        }
        return Ok(false);
    }
    if !level.set_block(pos, young.state)? {
        if pays {
            ctx.player(player).give(&ItemStack::new(seed, 1)?)?;
        }
        return Ok(false);
    }
    if wears {
        tool::wear(ctx, world, player, creative)?;
    }
    Ok(true)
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

/// Drops the seed that was kept back at the place it came from.
fn give_back(
    state: &State,
    ctx: &Ctx<'_>,
    world: WorldHandle,
    pos: BlockPos,
    young: Young,
) -> Result<()> {
    if state.table().seed(young.crop).is_none() {
        return Ok(());
    }
    let nbt = format!(
        "{{Item:{{id:\"{}\",count:1}},PickupDelay:10s}}",
        young.crop.seed()
    );
    let item = Key::of("minecraft:item")?;
    ctx.world(world)
        .spawn(item, feedback::center(pos), 0.0, 0.0, &nbt)?;
    Ok(())
}
